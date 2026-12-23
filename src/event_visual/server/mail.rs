//! Quét hộp thư MDaemon qua POP3 (thủ công, do admin bấm nút).
//!
//! - Chỉ tải mail có tiêu đề chứa tiền tố đã cấu hình (mặc định `[beo.np.vvk]`, lưu ở tab Cài đặt → E. Cài đặt server).
//! - Chỉ lấy file PDF đính kèm có tên chứa "WP.VVK" hoặc "W.VVK" (bỏ khoảng trắng, không phân biệt hoa thường).
//! - Không bao giờ gửi lệnh DELE, nên mail vẫn còn trên server.
//! - POP3 không có cờ "đã đọc": ta nhớ UIDL các mail đã kiểm tra trong bảng `processed_mails`,
//!   lần sau chỉ xét mail mới. Với mail lạ chỉ lấy tiêu đề (TOP) trước, tiêu đề khớp mới tải đủ (RETR).

use super::{events, internal};
use crate::event_visual::api::ScanReport;
use chrono::{Duration, NaiveDate, Utc};
use leptos::prelude::ServerFnError;
use mail_parser::MimeHeaders;
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::OnceLock;
use std::time::Duration as StdDuration;

#[derive(Clone, Copy, PartialEq)]
enum Tls {
    /// TLS ngay từ đầu (cổng 995).
    Ssl,
    /// Nâng cấp bằng lệnh STLS (cổng 110).
    StartTls,
    /// Không mã hóa (chỉ nên dùng trong mạng nội bộ).
    None,
}

pub(crate) struct Config {
    host: String,
    port: u16,
    tls: Tls,
    user: String,
    password: String,
    subject_prefix: String,
    accept_invalid_certs: bool,
    initial_days: i64,
}

/// Đọc cấu hình mail từ database . Chưa cấu hình ⇒ lỗi nhắc mở tab Cài đặt.
async fn config() -> Result<Config, ServerFnError> {
    let loaded = super::mail_settings::load(&super::main_pool()).await.map_err(internal)?;
    let Some((c, password)) = loaded else {
        return Err(ServerFnError::new("Chưa cấu hình mail — mở tab Cài đặt → E. Cài đặt server."));
    };
    Ok(to_config(c, password))
}

pub(crate) fn to_config(c: super::mail_settings::MailConfig, password: String) -> Config {
    Config {
        host: c.host,
        port: c.port,
        tls: match c.tls.as_str() {
            "starttls" => Tls::StartTls,
            "none" => Tls::None,
            _ => Tls::Ssl,
        },
        user: c.user,
        password,
        subject_prefix: c.subject_prefix,
        accept_invalid_certs: c.accept_invalid_certs,
        initial_days: c.initial_days,
    }
}

/// Địa chỉ nội bộ / đặc biệt mà máy chủ không được phép kết nối tới (chống SSRF: Admin nhập host/cổng tùy ý).
pub(crate) fn is_internal_ip(ip: std::net::IpAddr) -> bool {
    use std::net::IpAddr;
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            v.is_loopback()
                || v.is_private()
                || v.is_link_local() // 169.254.0.0/16 (gồm máy chủ metadata đám mây)
                || v.is_unspecified()
                || v.is_broadcast()
                || v.is_multicast()
                || v.is_documentation()
                || o[0] == 0
                || (o[0] == 100 && (64..=127).contains(&o[1])) // CGNAT 100.64.0.0/10
                || (o[0] == 198 && (o[1] & 0xfe) == 18) // benchmarking 198.18.0.0/15
                || o[0] >= 240 // reserved 240.0.0.0/4
        }
        IpAddr::V6(v) => {
            if let Some(m) = v.to_ipv4_mapped() {
                return is_internal_ip(IpAddr::V4(m));
            }
            let seg = v.segments();
            let embedded = |hi: u16, lo: u16| IpAddr::V4(std::net::Ipv4Addr::new((hi >> 8) as u8, hi as u8, (lo >> 8) as u8, lo as u8));
            // IPv4-compatible ::a.b.c.d (/96, deprecated, no legitimate use): block the whole range
            if seg[..6].iter().all(|x| *x == 0) {
                return true;
            }
            // NAT64 64:ff9b::/96 (RFC 6052): judge the IPv4 address in the last 32 bits; 64:ff9b:1::/48 (local-use NAT64) is blocked
            if seg[0] == 0x64 && seg[1] == 0xff9b {
                return seg[2] == 1 || (seg[2..6].iter().all(|x| *x == 0) && is_internal_ip(embedded(seg[6], seg[7])));
            }
            // 6to4 2002::/16: the IPv4 address sits in bits 16..48
            if seg[0] == 0x2002 && is_internal_ip(embedded(seg[1], seg[2])) {
                return true;
            }
            v.is_loopback()
                || v.is_unspecified()
                || v.is_multicast()
                || (seg[0] & 0xfe00) == 0xfc00 // fc00::/7 unique local
                || (seg[0] & 0xffc0) == 0xfe80 // fe80::/10 link local
        }
    }
}

// ------------------------------------------------------------ POP3 tối giản

/// Maximum length of one status/command-reply line (RFC 1939 allows 512 bytes; a hostile server must not make us buffer more).
const MAX_STATUS_LINE: u64 = 4096;

/// Readable text for an I/O error (the OS text for a timeout is "Resource temporarily unavailable (os error 35)").
pub(crate) fn io_message(e: &std::io::Error) -> String {
    use std::io::ErrorKind;
    match e.kind() {
        ErrorKind::WouldBlock | ErrorKind::TimedOut => "Hết thời gian chờ (máy chủ mail không trả lời)".to_string(),
        _ => e.to_string(),
    }
}

trait Stream: Read + Write {}

fn handshake<S: Read + Write + 'static>(
    tls: &native_tls::TlsConnector,
    host: &str,
    s: S,
) -> Result<Box<dyn Stream>, String> {
    match tls.connect(host, s) {
        Ok(t) => Ok(Box::new(t)),
        Err(native_tls::HandshakeError::Failure(e)) => Err(format!("bắt tay TLS thất bại: {e}")),
        Err(native_tls::HandshakeError::WouldBlock(_)) => Err("bắt tay TLS bị chặn".into()),
    }
}
impl<T: Read + Write> Stream for T {}

struct Pop3 {
    r: BufReader<Box<dyn Stream>>,
}

const MAX_MAIL_BYTES: usize = 40 * 1024 * 1024;

impl Pop3 {
    fn connect(cfg: &Config) -> Result<Self, String> {
        Self::connect_with(cfg, 20, 60)
    }

    /// `connect_secs`: chờ kết nối TCP; `io_secs`: chờ mỗi lần đọc/ghi.
    fn connect_with(cfg: &Config, connect_secs: u64, io_secs: u64) -> Result<Self, String> {
        let fail = |e: String| format!("Không kết nối được mail server ({}:{}): {e}", cfg.host, cfg.port);
        let addrs: Vec<std::net::SocketAddr> = (cfg.host.as_str(), cfg.port)
            .to_socket_addrs()
            .map_err(|_| fail("không phân giải được địa chỉ".into()))?
            .collect();
        // Bản debug (test) cho phép 127.0.0.1 để dùng máy POP3 giả; bản release chặn địa chỉ nội bộ.
        let addr = addrs
            .iter()
            .copied()
            .find(|a| cfg!(debug_assertions) || !is_internal_ip(a.ip()))
            .ok_or_else(|| {
                if addrs.is_empty() {
                    fail("không phân giải được địa chỉ".into())
                } else {
                    fail("địa chỉ máy chủ không được phép (mạng nội bộ)".into())
                }
            })?;
        let tcp = TcpStream::connect_timeout(&addr, StdDuration::from_secs(connect_secs))
            .map_err(|e| fail(io_message(&e)))?;
        tcp.set_read_timeout(Some(StdDuration::from_secs(io_secs))).ok();
        tcp.set_write_timeout(Some(StdDuration::from_secs(io_secs))).ok();

        let tls = native_tls::TlsConnector::builder()
            .danger_accept_invalid_certs(cfg.accept_invalid_certs)
            .danger_accept_invalid_hostnames(cfg.accept_invalid_certs)
            .build()
            .map_err(|e| format!("Lỗi TLS: {e}"))?;

        let stream: Box<dyn Stream> = if cfg.tls == Tls::Ssl {
            handshake(&tls, &cfg.host, tcp).map_err(|e| fail(e))?
        } else {
            Box::new(tcp)
        };
        let mut p = Pop3 {
            r: BufReader::new(stream),
        };
        p.status().map_err(|e| fail(e))?; // lời chào của server

        if cfg.tls == Tls::StartTls {
            p.cmd("STLS").map_err(|e| format!("Server không hỗ trợ STLS: {e}"))?;
            let inner = p.r.into_inner();
            let upgraded = handshake(&tls, &cfg.host, inner).map_err(|e| fail(e))?;
            p = Pop3 {
                r: BufReader::new(upgraded),
            };
        }
        p.cmd(&format!("USER {}", cfg.user))
            .map_err(|e| format!("Đăng nhập mail thất bại: {e}"))?;
        p.cmd(&format!("PASS {}", cfg.password))
            .map_err(|e| format!("Đăng nhập mail thất bại (server trả lời: {e}). Kiểm tra Tên đăng nhập, Mật khẩu ở tab Cài đặt → E. Cài đặt server và quyền POP3 của tài khoản."))?;
        Ok(p)
    }

    /// Đọc dòng trạng thái; trả phần sau "+OK".
    fn status(&mut self) -> Result<String, String> {
        let mut line = String::new();
        let n = (&mut self.r).take(MAX_STATUS_LINE).read_line(&mut line).map_err(|e| io_message(&e))?;
        if n == 0 {
            return Err("kết nối bị ngắt".into());
        }
        if n as u64 >= MAX_STATUS_LINE && !line.ends_with('\n') {
            return Err("máy chủ trả lời dòng quá dài".into());
        }
        let line = line.trim_end();
        match line.strip_prefix("+OK") {
            Some(rest) => Ok(rest.trim().to_string()),
            None => Err(line.trim_start_matches("-ERR").trim().to_string()),
        }
    }

    fn cmd(&mut self, c: &str) -> Result<String, String> {
        let w = self.r.get_mut();
        w.write_all(c.as_bytes()).map_err(|e| io_message(&e))?;
        w.write_all(b"\r\n").map_err(|e| io_message(&e))?;
        w.flush().map_err(|e| io_message(&e))?;
        self.status()
    }

    /// Đọc phần thân nhiều dòng đến dòng ".", bỏ byte-stuffing.
    fn multiline(&mut self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        loop {
            let mut line = Vec::new();
            let n = self.r.read_until(b'\n', &mut line).map_err(|e| io_message(&e))?;
            if n == 0 {
                return Err("kết nối bị ngắt giữa chừng".into());
            }
            if line == b".\r\n" || line == b".\n" {
                break;
            }
            if line.starts_with(b"..") {
                line.remove(0);
            }
            out.extend_from_slice(&line);
            if out.len() > MAX_MAIL_BYTES {
                return Err("mail quá lớn".into());
            }
        }
        Ok(out)
    }

    fn uidl(&mut self) -> Result<Vec<(u32, String)>, String> {
        self.cmd("UIDL").map_err(|e| format!("UIDL: {e}"))?;
        let body = self.multiline()?;
        Ok(String::from_utf8_lossy(&body)
            .lines()
            .filter_map(|l| {
                let (n, id) = l.trim().split_once(' ')?;
                Some((n.parse().ok()?, id.trim().to_string()))
            })
            .collect())
    }

    fn top_headers(&mut self, n: u32) -> Result<Vec<u8>, String> {
        self.cmd(&format!("TOP {n} 0"))?;
        self.multiline()
    }

    fn retr(&mut self, n: u32) -> Result<Vec<u8>, String> {
        self.cmd(&format!("RETR {n}"))?;
        self.multiline()
    }

    fn quit(mut self) {
        let _ = self.cmd("QUIT");
    }
}

/// Kiểm tra kết nối: đăng nhập + `STAT` (không tải, không xóa mail). Trả "N thư" nếu được.
pub(crate) fn check_blocking(cfg: &Config) -> Result<String, String> {
    let mut pop = Pop3::connect_with(cfg, 10, 15)?;
    let res = pop.cmd("STAT");
    pop.quit();
    let reply = res.map_err(|e| format!("Máy chủ mail trả lời lỗi khi kiểm tra: {e}"))?;
    let n = reply.split_whitespace().next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
    Ok(format!("{n} thư"))
}

/// Chạy Kiểm tra kết nối cho cấu hình đang lưu và ghi kết quả. Trả (thành công, thông điệp).
pub async fn check_connection() -> (bool, String) {
    let pool = super::main_pool();
    let loaded = match super::mail_settings::load_stamped(&pool).await {
        Ok(v) => v,
        Err(e) => {
            tracing::error!("kiểm tra mail: {e}");
            return (false, "Lỗi hệ thống, vui lòng thử lại.".into());
        }
    };
    let Some((c, password, config_at)) = loaded else {
        return (false, "Chưa cấu hình mail.".into());
    };
    let secret = password.clone();
    let cfg = to_config(c, password);
    let task = tokio::task::spawn_blocking(move || check_blocking(&cfg));
    let outcome = match tokio::time::timeout(StdDuration::from_secs(25), task).await {
        Ok(Ok(r)) => r,
        Ok(Err(_)) => Err("Lỗi hệ thống, vui lòng thử lại.".to_string()),
        Err(_) => Err("Hết thời gian chờ (quá 25 giây), máy chủ mail không phản hồi.".to_string()),
    };
    let (ok, mut message) = match outcome {
        Ok(n) => (true, format!("Kết nối được ({n} trong hộp thư)")),
        Err(e) => (false, e),
    };
    // Không để mật khẩu lọt vào thông báo (máy chủ lạ có thể lặp lại chuỗi đã nhận).
    if !secret.is_empty() {
        message = message.replace(&secret, "***");
    }
    let message: String = message.chars().take(300).collect();
    super::mail_settings::record_check(&pool, ok, &message, config_at).await;
    (ok, message)
}

// ------------------------------------------------------------ lọc mail / PDF

/// Tên file PDF của phiếu BEO: chứa "WP.VVK" hoặc "W.VVK".
pub fn is_beo_filename(name: &str) -> bool {
    let n: String = name
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();
    n.ends_with(".pdf") && (n.contains("wp.vvk") || n.contains("w.vvk"))
}

fn squeeze(name: &str) -> String {
    name.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase()
}

/// Tên file PDF của bản vẽ layout sân khấu: chứa "layout" (không phân biệt hoa thường, bỏ khoảng trắng).
pub fn is_layout_filename(name: &str) -> bool {
    let n = squeeze(name);
    n.ends_with(".pdf") && n.contains("layout")
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PdfKind {
    Layout,
    Beo,
}

/// Phân loại một file đính kèm. Layout xét TRƯỚC, nên file tên "Layout ... BEO ... .pdf" là layout.
/// Phiếu BEO: tên chứa "beo", hoặc theo quy tắc cũ (WP.VVK / W.VVK). File khác bị bỏ qua.
pub fn classify(name: &str) -> Option<PdfKind> {
    if is_layout_filename(name) {
        return Some(PdfKind::Layout);
    }
    let n = squeeze(name);
    (n.ends_with(".pdf") && (n.contains("beo") || is_beo_filename(name))).then_some(PdfKind::Beo)
}

fn subject_matches(subject: &str, prefix: &str) -> bool {
    subject.to_lowercase().contains(&prefix.to_lowercase())
}

struct FoundMail {
    subject: String,
    /// Phiếu BEO.
    pdfs: Vec<(String, Vec<u8>)>,
    /// Bản vẽ layout trong cùng mail (chỉ dùng khi phiếu lệch).
    layouts: Vec<(String, Vec<u8>)>,
}

struct Fetched {
    mails: Vec<FoundMail>,
    /// UIDL đã kiểm tra xong, sẽ được ghi nhớ để lần sau bỏ qua.
    checked: Vec<String>,
    notes: Vec<String>,
}

fn fetch_blocking(
    cfg: &Config,
    known: HashSet<String>,
    forced_since: Option<NaiveDate>,
    only_new: bool,
) -> Result<Fetched, String> {
    let mut pop = Pop3::connect(cfg)?;
    // Luôn QUIT (kể cả khi lỗi) để server nhả khóa hộp thư.
    let res = read_mailbox(&mut pop, cfg, known, forced_since, only_new);
    pop.quit();
    res
}

fn read_mailbox(
    pop: &mut Pop3,
    cfg: &Config,
    known: HashSet<String>,
    forced_since: Option<NaiveDate>,
    // true: vẫn giới hạn theo ngày nhưng bỏ qua mail đã xử lý (nút làm mới).
    only_new: bool,
) -> Result<Fetched, String> {
    let list = pop.uidl()?;
    // Chưa có mốc nào: chỉ xét mail trong N ngày gần đây.
    let floor = forced_since.or_else(|| {
        known
            .is_empty()
            .then(|| Utc::now().date_naive() - Duration::days(cfg.initial_days))
    });

    let mut out = Fetched {
        mails: Vec::new(),
        checked: Vec::new(),
        notes: Vec::new(),
    };
    for (n, uidl) in list {
        if (forced_since.is_none() || only_new) && known.contains(&uidl) {
            continue;
        }
        let head_raw = match pop.top_headers(n) {
            Ok(h) => h,
            Err(e) => {
                out.notes.push(format!("Mail #{n}: không đọc được tiêu đề: {e}"));
                continue;
            }
        };
        let parser = mail_parser::MessageParser::default();
        let Some(head) = parser.parse(&head_raw) else {
            out.checked.push(uidl);
            continue;
        };
        let subject = head.subject().unwrap_or("").to_string();
        if !subject_matches(&subject, &cfg.subject_prefix) {
            out.checked.push(uidl);
            continue;
        }
        if let (Some(floor), Some(d)) = (floor, head.date()) {
            let sent = NaiveDate::from_ymd_opt(d.year as i32, d.month as u32, d.day as u32);
            if sent.map(|s| s < floor).unwrap_or(false) {
                // Làm mới 3 ngày không được đánh dấu mail cũ là đã xử lý, để quét đầy đủ sau vẫn thấy.
                if !only_new {
                    out.checked.push(uidl);
                }
                continue;
            }
        }
        let raw = match pop.retr(n) {
            Ok(r) => r,
            Err(e) => {
                out.notes.push(format!("Mail \"{subject}\": không tải được: {e}"));
                continue; // không ghi nhớ, lần sau thử lại
            }
        };
        let Some(msg) = parser.parse(&raw) else {
            out.notes.push(format!("Mail \"{subject}\": không đọc được cấu trúc mail."));
            out.checked.push(uidl);
            continue;
        };
        let mut pdfs = Vec::new();
        let mut layouts = Vec::new();
        for part in msg.attachments() {
            let name = part.attachment_name().unwrap_or("").to_string();
            match classify(&name) {
                Some(PdfKind::Beo) => pdfs.push((name, part.contents().to_vec())),
                Some(PdfKind::Layout) => layouts.push((name, part.contents().to_vec())),
                None => {}
            }
        }
        out.checked.push(uidl);
        out.mails.push(FoundMail { subject, pdfs, layouts });
    }
    Ok(out)
}

/// Gắn layout của mail vào phiếu LỆCH duy nhất của mail đó. Chỉ lưu layout khi phiếu lệch; mail có nhiều phiếu lệch thì
/// không đoán, chỉ báo "không rõ layout của phiếu nào".
async fn attach_layout(
    pool: &sqlx::PgPool,
    mail: &FoundMail,
    skewed: &[beo_parser::Beo],
    report: &mut ScanReport,
) -> Result<(), ServerFnError> {
    if mail.layouts.is_empty() || skewed.is_empty() {
        return Ok(());
    }
    if skewed.len() > 1 {
        report.messages.push(format!(
            "Mail \"{}\": có {} phiếu lệch và {} file layout, không rõ layout của phiếu nào nên chưa gắn.",
            mail.subject,
            skewed.len(),
            mail.layouts.len()
        ));
        return Ok(());
    }
    let beo = &skewed[0];
    let (name, bytes) = &mail.layouts[0];
    if mail.layouts.len() > 1 {
        report.messages.push(format!("Mail \"{}\": có {} file layout, lấy file đầu tiên: {name}.", mail.subject, mail.layouts.len()));
    }
    let owned = bytes.clone();
    let read = tokio::task::spawn_blocking(move || beo_parser::drawing::read_layout(&owned)).await.map_err(internal)?;
    let read = match read {
        Ok(r) => Some(r),
        Err(e) => {
            report.messages.push(format!("{name}: không đọc được số đo ({e}); vẫn lưu file để xem."));
            None
        }
    };
    // Tiệc đã quá thời gian lưu file: chỉ lưu số đo đọc được, không lưu file.
    let file: &[u8] = if super::don_file::qua_cu(beo.event_date, events::today_vn()) { &[] } else { bytes };
    match events::store_layout(pool, beo, name, file, read.as_ref()).await {
        Ok(true) => {
            if let Some(r) = &read {
                if r.stage.is_none() {
                    report.messages.push(format!("{name}: không thấy sân khấu trong bản vẽ; vẫn lưu file để xem."));
                }
            }
        }
        Ok(false) => report.messages.push(format!("{name}: không tìm thấy phiếu để gắn layout.")),
        Err(e) => {
            tracing::error!("lưu layout: {e}");
            report.messages.push(format!("{name}: lỗi khi lưu layout vào cơ sở dữ liệu."));
        }
    }
    Ok(())
}

fn scan_lock() -> &'static tokio::sync::Mutex<()> {
    static L: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    L.get_or_init(|| tokio::sync::Mutex::new(()))
}

/// Quét mail từ ngày `since` (YYYY-MM-DD, rỗng = chỉ mail mới).
/// `recent_days`: thay `since` bằng "N ngày gần đây" và chỉ lấy mail chưa xử lý.
pub async fn scan(since: String, recent_days: Option<i64>) -> Result<ScanReport, ServerFnError> {
    let Ok(_guard) = scan_lock().try_lock() else {
        return Err(ServerFnError::new("Đang có một lần quét khác chạy, vui lòng đợi."));
    };
    let cfg = config().await?;
    // kept until the scan ends: a move of the group "tiec" waits for it, and refuses the scan while moving
    let writer = super::writer()?;
    let pool = writer.pool.clone();

    let only_new = recent_days.is_some();
    let since = since.trim();
    let forced: Option<NaiveDate> = if let Some(n) = recent_days {
        Some(Utc::now().date_naive() - Duration::days(n))
    } else if since.is_empty() {
        None
    } else {
        Some(
            NaiveDate::parse_from_str(since, "%Y-%m-%d")
                .map_err(|_| ServerFnError::new("Ngày không hợp lệ."))?,
        )
    };

    let known: HashSet<String> = sqlx::query_scalar::<_, String>("SELECT uidl FROM processed_mails")
        .fetch_all(&pool)
        .await
        .map_err(internal)?
        .into_iter()
        .collect();

    let fetched = tokio::task::spawn_blocking(move || fetch_blocking(&cfg, known, forced, only_new))
        .await
        .map_err(internal)?
        .map_err(|e| {
            tracing::error!("quét mail: {e}");
            ServerFnError::new(e)
        })?;

    let mut report = ScanReport {
        mails_found: fetched.mails.len() as i32,
        messages: fetched.notes.clone(),
        ..Default::default()
    };

    for mail in &fetched.mails {
        if mail.pdfs.is_empty() {
            report.messages.push(format!(
                "Mail \"{}\": không có PDF phiếu BEO nào (tên phải chứa BEO, WP.VVK hoặc W.VVK).",
                mail.subject
            ));
        }
        // Phiếu lệch vừa lưu được trong mail này (để gắn layout).
        let mut skewed: Vec<beo_parser::Beo> = Vec::new();
        for (name, bytes) in &mail.pdfs {
            report.pdfs_read += 1;
            let owned = bytes.clone();
            let parsed = tokio::task::spawn_blocking(move || beo_parser::parse_beo_pdf(&owned))
                .await
                .map_err(internal)?;
            let beo = match parsed {
                Ok(b) => b,
                Err(e) => {
                    report.messages.push(format!("{name}: {e}"));
                    continue;
                }
            };
            for w in &beo.warnings {
                report.messages.push(format!("{name}: {w}"));
            }
            let is_skewed = events::is_skewed(&beo);
            // Tiệc đã quá thời gian lưu file: chỉ lưu thông tin phiếu.
            let file = (!super::don_file::qua_cu(beo.event_date, events::today_vn())).then_some(bytes.as_slice());
            match events::upsert(&pool, &beo, file).await {
                Ok(events::UpsertResult::Inserted) => {
                    report.inserted += 1;
                    if is_skewed {
                        skewed.push(beo.clone());
                    }
                }
                Ok(events::UpsertResult::Updated) => {
                    report.updated += 1;
                    if is_skewed {
                        skewed.push(beo.clone());
                    }
                }
                Ok(events::UpsertResult::SkippedOlder) => {
                    report.skipped_older += 1;
                    report.messages.push(format!(
                        "{name}: bỏ qua vì đã lưu phiếu có LẦN cao hơn ({}).",
                        beo.contract_no.clone().unwrap_or_default()
                    ));
                }
                Err(e) => {
                    tracing::error!("lưu sự kiện: {e}");
                    report.messages.push(format!("{name}: lỗi khi lưu vào cơ sở dữ liệu."));
                }
            }
        }
        attach_layout(&pool, mail, &skewed, &mut report).await?;
    }

    // Ghi nhớ các mail đã kiểm tra để lần sau chỉ xét mail mới.
    if !fetched.checked.is_empty() {
        sqlx::query(
            "INSERT INTO processed_mails (uidl) SELECT * FROM UNNEST($1::text[]) \
             ON CONFLICT (uidl) DO NOTHING",
        )
        .bind(&fetched.checked)
        .execute(&pool)
        .await
        .map_err(internal)?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_filter() {
        assert!(is_beo_filename("WP. VVK - BEO 03 - DŨ PHONG & KIM NGỌC - 29.11.2026 - FELIX 1 - 18H - NP.pdf"));
        assert!(is_beo_filename("W.VVK - BEO 01.PDF"));
        assert!(!is_beo_filename("Agenda.pdf"));
        assert!(!is_beo_filename("Layout WP.VVK.docx"));
    }

    #[test]
    fn classify_puts_layout_first_and_accepts_beo_or_old_rule() {
        assert_eq!(classify("Layout.pdf"), Some(PdfKind::Layout));
        assert_eq!(classify("LAY OUT sân khấu.PDF"), Some(PdfKind::Layout));
        assert_eq!(classify("WP.VVK Layout BEO 03.pdf"), Some(PdfKind::Layout));
        assert_eq!(classify("BEO 03 - Dũ Phong.pdf"), Some(PdfKind::Beo));
        assert_eq!(classify("B E O 03.pdf"), Some(PdfKind::Beo));
        assert_eq!(classify("WP. VVK - 03.pdf"), Some(PdfKind::Beo));
        assert_eq!(classify("Agenda.pdf"), None);
        assert_eq!(classify("Layout.docx"), None);
        assert_eq!(classify("BEO 03.xlsx"), None);
    }

    #[test]
    fn subject_filter() {
        assert!(subject_matches("[BEO.NP.VVK] Phiếu đặt tiệc lần 3", "[beo.np.vvk]"));
        assert!(!subject_matches("Re: báo giá", "[beo.np.vvk]"));
    }
}

#[cfg(test)]
mod pop3_tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    const MATCH_MAIL: &str = "From: a@x\r\nSubject: [beo.np.vvk] Phieu dat tiec lan 3\r\nDate: Sat, 28 Nov 2026 17:14:35 +0700\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"B\"\r\n\r\n--B\r\nContent-Type: text/plain\r\n\r\nxin chao\r\n..dong bat dau bang cham\r\n--B\r\nContent-Type: application/pdf; name=\"WP. VVK - BEO 03.pdf\"\r\nContent-Disposition: attachment; filename=\"WP. VVK - BEO 03.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\naGVsbG8=\r\n--B\r\nContent-Type: application/pdf; name=\"Agenda.pdf\"\r\nContent-Disposition: attachment; filename=\"Agenda.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\nd29ybGQ=\r\n--B--\r\n";
    const OTHER_MAIL: &str = "From: b@x\r\nSubject: Re: bao gia\r\nDate: Sat, 28 Nov 2026 10:00:00 +0700\r\n\r\nnoi dung\r\n";

    /// Server POP3 giả: ghi lại các lệnh nhận được.
    fn fake_server(log: Arc<Mutex<Vec<String>>>) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            s.write_all(b"+OK fake POP3 ready\r\n").unwrap();
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap() == 0 {
                    break;
                }
                let line = line.trim().to_string();
                log.lock().unwrap().push(line.clone());
                let up = line.to_uppercase();
                let stuff = |m: &str| m.replace("\r\n.", "\r\n..");
                if up.starts_with("USER") || up.starts_with("PASS") {
                    s.write_all(b"+OK\r\n").unwrap();
                } else if up == "UIDL" {
                    s.write_all(b"+OK\r\n1 uid-other\r\n2 uid-match\r\n.\r\n").unwrap();
                } else if up == "TOP 1 0" {
                    let h = OTHER_MAIL.split("\r\n\r\n").next().unwrap();
                    s.write_all(format!("+OK\r\n{h}\r\n\r\n.\r\n").as_bytes()).unwrap();
                } else if up == "TOP 2 0" {
                    let h = MATCH_MAIL.split("\r\n\r\n").next().unwrap();
                    s.write_all(format!("+OK\r\n{h}\r\n\r\n.\r\n").as_bytes()).unwrap();
                } else if up == "RETR 2" {
                    s.write_all(format!("+OK\r\n{}.\r\n", stuff(MATCH_MAIL)).as_bytes()).unwrap();
                } else if up == "QUIT" {
                    s.write_all(b"+OK bye\r\n").unwrap();
                    break;
                } else {
                    s.write_all(b"-ERR unknown\r\n").unwrap();
                }
            }
        });
        port
    }

    fn cfg(port: u16) -> Config {
        Config {
            host: "127.0.0.1".into(),
            port,
            tls: Tls::None,
            user: "u".into(),
            password: "p".into(),
            subject_prefix: "[beo.np.vvk]".into(),
            accept_invalid_certs: false,
            initial_days: 36500,
        }
    }

    #[test]
    fn fetches_only_matching_mail_and_pdf() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let port = fake_server(log.clone());
        let got = fetch_blocking(&cfg(port), HashSet::new(), None, false).unwrap();
        assert_eq!(got.mails.len(), 1);
        assert_eq!(got.mails[0].pdfs.len(), 1, "chỉ lấy PDF WP.VVK, bỏ Agenda.pdf");
        assert_eq!(got.mails[0].pdfs[0].1, b"hello");
        assert_eq!(got.checked.len(), 2);
        let cmds = log.lock().unwrap().clone();
        assert!(!cmds.iter().any(|c| c == "RETR 1"), "mail không liên quan không được tải đủ");
        assert!(!cmds.iter().any(|c| c.to_uppercase().starts_with("DELE")));
    }

    #[test]
    fn skips_known_mail() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let port = fake_server(log.clone());
        let known: HashSet<String> = ["uid-other".to_string(), "uid-match".to_string()].into();
        let got = fetch_blocking(&cfg(port), known, None, false).unwrap();
        assert!(got.mails.is_empty());
        let cmds = log.lock().unwrap().clone();
        assert!(!cmds.iter().any(|c| c.to_uppercase().starts_with("TOP") || c.to_uppercase().starts_with("RETR")));
    }
}

/// Công cụ dev: tải các PDF BEO từ mail về samples/mail/ để kiểm thử parser.
/// Chạy: cargo test -p event-visual --features ssr download_samples -- --ignored --nocapture
#[cfg(test)]
mod dev_tools {
    use super::*;

    #[test]
    #[ignore]
    fn download_samples() {
        let _ = dotenvy::dotenv();
        // Mail settings come from the database (tab Cài đặt): needs DATABASE_URL of a database that has them saved.
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let (c, password) = rt
            .block_on(async {
                let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
                let pool = sqlx::PgPool::connect(&url).await.expect("connect");
                crate::event_visual::server::mail_settings::load(&pool).await.expect("read settings")
            })
            .expect("mail settings are not saved in this database");
        let cfg = to_config(c, password);
        let since = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();
        let got = fetch_blocking(&cfg, HashSet::new(), Some(since), false).unwrap();
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join("samples/mail");
        std::fs::create_dir_all(&dir).unwrap();
        let mut i = 0;
        for m in got.mails {
            for (_, bytes) in m.pdfs {
                i += 1;
                std::fs::write(dir.join(format!("{i:02}.pdf")), bytes).unwrap();
            }
        }
        println!("đã lưu {i} PDF vào samples/mail");
    }
}
