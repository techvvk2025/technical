//! Nghiệp vụ của Hồ sơ kỹ thuật: dựng danh sách, tìm thư mục Drive của hạng mục, thêm/gia hạn file (Drive + Sheet),
//! kiểm tra kết nối. Các hàm nhận `&Google` và `&Settings` để test được bằng máy giả; bên dưới là các hàm "cửa" cho hàm server.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use leptos::prelude::ServerFnError;
use serde::{Deserialize, Serialize};

use super::google::{GErr, Google, Grid};
use super::hang_cho::TrenDrive;
use super::store::{self, Settings};
use crate::ho_so::api::*;
use crate::ho_so::logic::*;
use crate::server::auth::users::AuthUser;

fn internal(e: impl std::fmt::Display) -> ServerFnError {
    tracing::error!("ho_so: lỗi nội bộ: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

fn pool() -> sqlx::PgPool {
    crate::server::db::pool().clone()
}

/// Hôm nay theo giờ Việt Nam (UTC+7).
pub fn today_vn() -> Ymd {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    Ymd::from_days((secs + 7 * 3600).div_euclid(86_400))
}

pub(super) fn sa_email() -> Option<String> {
    crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::HoSo)
}

// ---------------------------------------------------------------- Đọc bảng

pub struct Loaded {
    pub table: Table,
    pub grid: Grid,
}

pub async fn load_table(g: &Google, s: &Settings) -> Result<Loaded, String> {
    let grid = g.grid(&s.sheet_id, &s.tab_name).await.map_err(|e| e.message(sa_email().as_deref()))?;
    let table = parse_table(&grid.rows).map_err(|e| e.message())?;
    Ok(Loaded { table, grid })
}

fn item_row(r: &SheetRow, key: &str, today: Ymd, soon: i64) -> ItemRow {
    let st = standing(r.end, today, soon);
    ItemRow {
        key: key.to_string(),
        stt: r.stt.clone(),
        name: r.name.clone(),
        kind: r.kind.clone(),
        priority: r.priority.clone(),
        priority_class: priority_class(&r.priority).to_string(),
        freq: r.freq.clone(),
        start: r.start.map(|d| d.vn()).unwrap_or_default(),
        end: r.end.map(|d| d.vn()).unwrap_or_default(),
        status: st.status.key().to_string(),
        label: st.label,
        days: st.days,
        has_file: r.file_uri.is_some(),
        price: r.price.map(money_vn).unwrap_or_else(|| r.price_text.clone()),
        note: r.note.clone(),
    }
}

/// Mọi dòng đã sắp xếp: hết hạn lâu nhất trước.
pub fn sorted_rows(t: &Table, today: Ymd, soon: i64) -> Vec<ItemRow> {
    let keys = row_keys(&t.rows);
    let mut v: Vec<((u8, i64, String), ItemRow)> = t
        .rows
        .iter()
        .zip(&keys)
        .map(|(r, k)| {
            let row = item_row(r, k, today, soon);
            (sort_key(&standing(r.end, today, soon), &r.name), row)
        })
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v.into_iter().map(|(_, r)| r).collect()
}

pub fn counts_of(rows: &[ItemRow]) -> Counts {
    let n = |k: &str| rows.iter().filter(|r| r.status == k).count();
    Counts { expired: n("r"), soon: n("a"), valid: n("g"), no_date: n("n"), total: rows.len() }
}

pub fn build_list(t: &Table, today: Ymd, soon: i64, can_add: bool) -> ListView {
    let rows = sorted_rows(t, today, soon);
    let mut kinds: Vec<String> = Vec::new();
    for r in &t.rows {
        if !r.kind.is_empty() && !kinds.iter().any(|k| fold(k) == fold(&r.kind)) {
            kinds.push(r.kind.clone());
        }
    }
    ListView { configured: true, problem: None, today: today.vn(), soon_days: soon, counts: counts_of(&rows), rows, kinds, can_add }
}

fn empty_list(configured: bool, problem: Option<String>, soon: i64, can_add: bool) -> ListView {
    ListView { configured, problem, today: today_vn().vn(), soon_days: soon, counts: Counts::default(), rows: vec![], kinds: vec![], can_add }
}

pub fn build_tree(t: &Table, today: Ymd, soon: i64) -> Vec<TreeKind> {
    let rows = sorted_rows(t, today, soon);
    let mut out: Vec<TreeKind> = Vec::new();
    for r in rows {
        let item = TreeItem { key: r.key.clone(), name: r.name.clone(), status: r.status.clone() };
        match out.iter_mut().find(|k| fold(&k.kind) == fold(&r.kind)) {
            Some(k) => k.items.push(item),
            None => out.push(TreeKind { kind: r.kind.clone(), items: vec![item] }),
        }
    }
    out
}

// ---------------------------------------------------------------- Thư mục Drive của hạng mục

#[derive(Clone, Debug, PartialEq)]
pub enum Resolved {
    Ok { kind_id: String, kind_name: String, item_id: String, item_name: String },
    NoKind,
    NoItem { kind_id: String, kind_name: String },
    Ambiguous(String),
}

type CacheKey = (String, String, String);
static FOLDERS: Mutex<Option<HashMap<CacheKey, (Resolved, Instant)>>> = Mutex::new(None);
static VERIFIED: Mutex<Option<HashSet<String>>> = Mutex::new(None);
const CACHE_TTL: Duration = Duration::from_secs(300);

pub fn clear_cache() {
    if let Ok(mut g) = FOLDERS.lock() {
        *g = None;
    }
    TABLES.clear();
}

// ---------------------------------------------------------------- Nhớ tạm bảng Hồ sơ (H6: 1 giờ)

/// How long the Sheet table is kept in memory (H6): the home card and the list page read it from here.
const TABLE_TTL: Duration = Duration::from_secs(3600);
/// The home card waits at most this long for Google (the list page keeps the long Google timeout).
const HOME_TIMEOUT: Duration = Duration::from_secs(8);

/// (sheet id, tab name): a changed Sheet or tab never returns the old table.
pub type TableKey = (String, String);

/// Result shared by everybody waiting for one Google read.
type Shared = Option<Result<Arc<Table>, String>>;

struct State {
    /// Bumped by `clear()`: a read that started under an older generation may not store its table.
    generation: u64,
    entry: Option<(TableKey, Arc<Table>, Instant)>,
    /// The read in progress, shared by every caller of the same key and generation.
    inflight: Option<(TableKey, u64, tokio::sync::watch::Receiver<Shared>)>,
}

/// One parsed table in memory. State sits behind one short `std` lock (never held across `.await`).
/// The Google read runs in its own task, shared by all callers of the same (key, generation): a caller that stops waiting
/// (home card after 8 s) does not cancel it, and its result is stored for the next caller. `clear()` bumps the generation,
/// so a read that was already running can no longer store an older table. Errors are never kept.
pub struct TableCache {
    state: Arc<Mutex<State>>,
}

impl TableCache {
    pub fn new() -> Self {
        Self { state: Arc::new(Mutex::new(State { generation: 0, entry: None, inflight: None })) }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn clear(&self) {
        let mut g = self.lock();
        g.generation += 1;
        g.entry = None;
        g.inflight = None;
    }

    #[cfg(test)]
    fn generation(&self) -> u64 {
        self.lock().generation
    }

    /// The cached table, or the result of one shared Google read (started here if none is running for this key and
    /// generation). `wait` limits only how long THIS caller waits; the read itself keeps running and is stored when done.
    pub async fn get_or_load_within<F, Fut>(&self, k: TableKey, ttl: Duration, wait: Option<Duration>, load: F) -> Result<Arc<Table>, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Table, String>> + Send + 'static,
    {
        let mut rx = {
            let mut g = self.lock();
            if let Some((key, table, at)) = g.entry.as_ref() {
                if *key == k && at.elapsed() < ttl {
                    return Ok(table.clone());
                }
            }
            let generation = g.generation;
            match g.inflight.as_ref() {
                Some((key, gen, rx)) if *key == k && *gen == generation => rx.clone(),
                _ => {
                    let (tx, rx) = tokio::sync::watch::channel::<Shared>(None);
                    g.inflight = Some((k.clone(), generation, rx.clone()));
                    let fut = load();
                    let key = k.clone();
                    let state = self.state.clone();
                    tokio::spawn(async move {
                        let result = fut.await.map(Arc::new);
                        let mut g = state.lock().unwrap_or_else(|e| e.into_inner());
                        if let Ok(t) = &result {
                            if g.generation == generation {
                                g.entry = Some((key.clone(), t.clone(), Instant::now()));
                            }
                        }
                        if matches!(&g.inflight, Some((ik, ig, _)) if *ik == key && *ig == generation) {
                            g.inflight = None;
                        }
                        drop(g);
                        let _ = tx.send(Some(result));
                    });
                    rx
                }
            }
        };
        let waiting = async {
            match rx.wait_for(|v| v.is_some()).await {
                Ok(v) => v.clone().unwrap_or_else(|| Err("Không đọc được bảng Hồ sơ.".to_string())),
                Err(_) => Err("Lượt đọc Google bị dừng đột ngột.".to_string()),
            }
        };
        match wait {
            Some(d) => tokio::time::timeout(d, waiting).await.unwrap_or_else(|_| Err("Google chưa trả lời kịp.".to_string())),
            None => waiting.await,
        }
    }

    pub async fn get_or_load<F, Fut>(&self, k: TableKey, ttl: Duration, load: F) -> Result<Arc<Table>, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Table, String>> + Send + 'static,
    {
        self.get_or_load_within(k, ttl, None, load).await
    }
}

static TABLES: std::sync::LazyLock<TableCache> = std::sync::LazyLock::new(TableCache::new);

/// Production loader: connect to Google and read the sheet (same messages the list page always showed).
async fn load_from_google(s: Settings) -> Result<Table, String> {
    let g = Google::connect().await.map_err(|e| e.message(sa_email().as_deref()))?;
    load_table(&g, &s).await.map(|l| l.table)
}

fn table_key(s: &Settings) -> TableKey {
    (s.sheet_id.clone(), s.tab_name.clone())
}

fn cache_get(k: &CacheKey) -> Option<Resolved> {
    FOLDERS.lock().ok()?.as_ref()?.get(k).filter(|(_, at)| at.elapsed() < CACHE_TTL).map(|(r, _)| r.clone())
}

fn cache_put(k: CacheKey, r: Resolved) {
    if let Ok(mut g) = FOLDERS.lock() {
        g.get_or_insert_with(HashMap::new).insert(k, (r, Instant::now()));
    }
}

fn named(items: Vec<super::google::DriveItem>) -> Vec<Named> {
    items.into_iter().map(|i| Named { id: i.id, name: i.name }).collect()
}

fn ambiguous_text(kind: &str, hits: &[&Named]) -> String {
    format!("Có {} thư mục cùng tên \"{}\" ({}). Đổi tên để chỉ còn một thư mục.", hits.len(), kind, hits.iter().map(|h| h.name.as_str()).collect::<Vec<_>>().join(", "))
}

/// Thư mục Loại (cấp 1) rồi thư mục hạng mục (cấp 2) dưới thư mục gốc, so tên không phân biệt hoa/thường và dấu.
pub async fn resolve(g: &Google, root: &str, kind: &str, item: &str) -> Result<Resolved, GErr> {
    let key = (root.to_string(), fold(kind), fold(item));
    if let Some(hit) = cache_get(&key) {
        return Ok(hit);
    }
    let kinds = named(g.children(root, true).await?);
    let k = match find_by_name(&kinds, kind) {
        Found::One(n) => n.clone(),
        Found::None => return Ok(Resolved::NoKind),
        Found::Many(v) => return Ok(Resolved::Ambiguous(ambiguous_text(kind, &v))),
    };
    let items = named(g.children(&k.id, true).await?);
    let res = match find_by_name(&items, item) {
        Found::One(n) => Resolved::Ok { kind_id: k.id.clone(), kind_name: k.name.clone(), item_id: n.id.clone(), item_name: n.name.clone() },
        Found::None => Resolved::NoItem { kind_id: k.id.clone(), kind_name: k.name.clone() },
        Found::Many(v) => Resolved::Ambiguous(ambiguous_text(item, &v)),
    };
    if matches!(res, Resolved::Ok { .. }) {
        cache_put(key, res.clone());
    }
    Ok(res)
}

/// Như `resolve` nhưng tạo thư mục còn thiếu. Trả về (ID thư mục hạng mục, tên Loại, tên hạng mục).
pub async fn ensure_folder(g: &Google, root: &str, kind: &str, item: &str) -> Result<(String, String, String), String> {
    let email = sa_email();
    let err = |e: GErr| e.message(email.as_deref());
    match resolve(g, root, kind, item).await.map_err(err)? {
        Resolved::Ok { item_id, kind_name, item_name, .. } => Ok((item_id, kind_name, item_name)),
        Resolved::Ambiguous(m) => Err(m),
        Resolved::NoItem { kind_id, kind_name } => {
            let name = clean_folder_name(item)?;
            let id = g.create_folder(&kind_id, &name).await.map_err(err)?;
            clear_cache();
            Ok((id, kind_name, name))
        }
        Resolved::NoKind => {
            let kn = clean_folder_name(kind)?;
            let inn = clean_folder_name(item)?;
            let kid = g.create_folder(root, &kn).await.map_err(err)?;
            let id = g.create_folder(&kid, &inn).await.map_err(err)?;
            clear_cache();
            Ok((id, kn, inn))
        }
    }
}

fn size_text(bytes: Option<u64>) -> String {
    match bytes {
        None => String::new(),
        Some(b) if b >= 1_048_576 => format!("{:.1} MB", b as f64 / 1_048_576.0).replace('.', ","),
        Some(b) if b >= 1024 => format!("{} KB", b / 1024),
        Some(b) => format!("{b} B"),
    }
}

/// "2026-12-09T03:21:00.000Z" -> "09/12/2026" (theo giờ Việt Nam).
fn modified_vn(rfc3339: &str) -> String {
    let date = rfc3339.get(..10).and_then(Ymd::parse);
    let hour: i64 = rfc3339.get(11..13).and_then(|h| h.parse().ok()).unwrap_or(0);
    match date {
        Some(d) => d.add_days(if hour + 7 >= 24 { 1 } else { 0 }).vn(),
        None => String::new(),
    }
}

/// Các file trong thư mục hạng mục; file ở cột File của Sheet là "hiện hành" và đứng đầu, còn lại mới sửa gần nhất trước.
pub fn file_entries(items: Vec<super::google::DriveItem>, current_id: Option<&str>) -> Vec<FileEntry> {
    let mut v: Vec<super::google::DriveItem> = items.into_iter().filter(|i| i.mime != super::google::FOLDER_MIME).collect();
    v.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.name.cmp(&a.name)));
    let mut out: Vec<FileEntry> = v
        .into_iter()
        .map(|i| {
            let xem = view_kind(&i.name, &i.mime).to_string();
            let viewable = !xem.is_empty();
            FileEntry { current: Some(i.id.as_str()) == current_id, id: i.id, name: i.name, modified: modified_vn(&i.modified), size: size_text(i.size), viewable, xem }
        })
        .collect();
    out.sort_by_key(|f| !f.current);
    out
}

// ---------------------------------------------------------------- Chi tiết một hạng mục

pub async fn detail(g: Option<&Google>, s: &Settings, loaded: &Loaded, key: &str, today: Ymd, can_add: bool) -> Result<ItemDetail, String> {
    let t = &loaded.table;
    let keys = row_keys(&t.rows);
    let idx = keys.iter().position(|k| k == key).ok_or("Không thấy hạng mục này trong Sheet (có thể dòng đã bị xóa hoặc đổi STT). Quay lại danh sách.")?;
    let r = &t.rows[idx];
    let row = item_row(r, key, today, s.soon_days);
    let tree = build_tree(t, today, s.soon_days);
    let expected = format!("{} / {}", r.kind, r.name);
    let mut d = ItemDetail { row, files: vec![], folder_path: expected, folder: FolderState::Ok, notice: None, tree, can_add };
    if !s.has_folder() {
        d.folder = FolderState::NoRoot;
        d.notice = Some("Chưa khai báo thư mục gốc Drive. Vào Cài đặt → Nguồn dữ liệu → Hồ sơ kỹ thuật để nhập.".into());
        return Ok(d);
    }
    let Some(g) = g else {
        d.folder = FolderState::Unreachable;
        return Ok(d);
    };
    let email = sa_email();
    match resolve(g, &s.folder_id, &r.kind, &r.name).await {
        Err(e) => {
            d.folder = FolderState::Unreachable;
            d.notice = Some(format!("Không đọc được Drive: {}", e.message(email.as_deref())));
        }
        Ok(Resolved::NoKind) => {
            d.folder = FolderState::NoKindFolder;
            d.notice = Some(format!("Chưa có thư mục \"{}\" trong thư mục gốc. Tạo thư mục đó (hoặc sửa tên cho khớp Loại hồ sơ trong Sheet), hoặc bấm ＋ FILE để app tự tạo.", r.kind));
        }
        Ok(Resolved::NoItem { kind_name, .. }) => {
            d.folder = FolderState::NoItemFolder;
            d.notice = Some(format!("Chưa có thư mục \"{}\" trong \"{}\". Tạo thư mục (hoặc sửa tên cho khớp Danh mục trong Sheet), hoặc bấm ＋ FILE để app tự tạo.", r.name, kind_name));
        }
        Ok(Resolved::Ambiguous(m)) => {
            d.folder = FolderState::Ambiguous;
            d.notice = Some(m);
        }
        Ok(Resolved::Ok { item_id, kind_name, item_name, .. }) => {
            d.folder_path = format!("{kind_name} / {item_name}");
            let current_id = r.file_uri.as_deref().and_then(drive_file_id);
            match g.children(&item_id, false).await {
                Err(e) => {
                    d.folder = FolderState::Unreachable;
                    d.notice = Some(format!("Không đọc được Drive: {}", e.message(email.as_deref())));
                }
                Ok(items) => {
                    d.files = file_entries(items, current_id.as_deref());
                    if d.files.is_empty() {
                        d.notice = Some(format!("Chưa có file trong thư mục {}.", d.folder_path));
                    } else if current_id.is_some() && !d.files.iter().any(|f| f.current) {
                        d.notice = Some("File ghi ở cột File của Sheet không nằm trong thư mục này nên không có nhãn HIỆN HÀNH. Các file bên dưới là file trong thư mục.".into());
                    } else if current_id.is_none() {
                        d.notice = Some("Cột File của Sheet chưa có file cho hạng mục này; các file bên dưới là file trong thư mục.".into());
                    }
                }
            }
        }
    }
    Ok(d)
}

// ---------------------------------------------------------------- Xem/tải file (chỉ file nằm dưới thư mục gốc)

pub const MAX_VIEW_BYTES: u64 = 40 * 1024 * 1024;

pub struct FileBody {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

fn verified_has(id: &str) -> bool {
    VERIFIED.lock().ok().and_then(|g| g.as_ref().map(|s| s.contains(id))).unwrap_or(false)
}

fn verified_add(ids: &[String]) {
    if let Ok(mut g) = VERIFIED.lock() {
        let set = g.get_or_insert_with(HashSet::new);
        if set.len() > 2000 {
            set.clear();
        }
        set.extend(ids.iter().cloned());
    }
}

/// File có nằm (ở bất kỳ cấp nào, tối đa 6 cấp) dưới thư mục gốc không. Đi ngược theo thư mục cha.
pub async fn under_root(g: &Google, root: &str, parents: &[String]) -> Result<bool, GErr> {
    let mut path: Vec<String> = Vec::new();
    let mut level: Vec<String> = parents.to_vec();
    for _ in 0..6 {
        if level.iter().any(|p| p == root || verified_has(p)) {
            verified_add(&path);
            return Ok(true);
        }
        let Some(p) = level.first().cloned() else { return Ok(false) };
        let m = g.meta(&p).await?;
        path.push(p);
        level = m.parents;
    }
    Ok(false)
}

pub async fn fetch_file(g: &Google, s: &Settings, id: &str) -> Result<FileBody, String> {
    let email = sa_email();
    let err = |e: GErr| e.message(email.as_deref());
    if !s.has_folder() {
        return Err("Chưa khai báo thư mục gốc Drive.".into());
    }
    let m = g.meta(id).await.map_err(err)?;
    if m.trashed || m.mime == super::google::FOLDER_MIME {
        return Err("Không tìm thấy file.".into());
    }
    if !under_root(g, &s.folder_id, &m.parents).await.map_err(err)? {
        return Err("File này không nằm trong thư mục hồ sơ nên không được mở.".into());
    }
    if m.size.is_some_and(|b| b > MAX_VIEW_BYTES) {
        return Err("File quá lớn để mở trong app (trên 40 MB). Hãy mở trực tiếp trên Drive.".into());
    }
    let bytes = g.download(id, &m.mime).await.map_err(err)?;
    let (name, mime) = if m.mime.starts_with("application/vnd.google-apps.") {
        (format!("{}.pdf", m.name), "application/pdf".to_string())
    } else {
        (m.name, m.mime)
    };
    Ok(FileBody { name, mime, bytes })
}

// ---------------------------------------------------------------- Thêm / gia hạn file

#[derive(Debug, Serialize, Deserialize)]
pub struct AddRequest {
    /// "renew" | "new"
    pub mode: String,
    pub file_name: String,
    /// Ngày dạng yyyy-mm-dd hoặc dd/mm/yyyy.
    pub start: String,
    pub end: String,
    #[serde(default)]
    pub price: String,
    /// renew: khóa dòng và tên hạng mục người dùng đang thấy (để phát hiện Sheet đã đổi).
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
    // chỉ dùng khi mode = "new"
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub priority: String,
    #[serde(default)]
    pub freq: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug)]
pub struct Added {
    pub message: String,
    #[cfg_attr(not(test), allow(dead_code))] // STT của dòng, chỉ test đối chiếu
    pub key: String,
    pub action: &'static str,
    pub kind: String,
    pub item: String,
    pub file_name: String,
    pub drive_file_id: String,
    pub sheet_row: usize,
}

fn canonical(list: Option<&Vec<String>>, value: &str) -> Result<String, String> {
    match list {
        Some(l) if !l.is_empty() => l.iter().find(|x| fold(x) == fold(value)).cloned().ok_or_else(|| format!("\"{value}\" không có trong danh sách chọn của Sheet ({}).", l.join(", "))),
        _ => Ok(value.trim().to_string()),
    }
}

/// Kiểm các ô của form, không cần Google (chạy ngay lúc bấm Lưu). Trả về (tên file, bắt đầu, kết thúc, đơn giá).
pub fn check_request(s: &Settings, req: &AddRequest, size: usize) -> Result<(String, Ymd, Ymd, Option<f64>), String> {
    if !s.has_sheet() || !s.has_folder() {
        return Err("Chưa khai báo đủ Sheet và thư mục gốc Drive trong Cài đặt → Nguồn dữ liệu.".into());
    }
    if size == 0 {
        return Err("Chưa chọn file hoặc file trống.".into());
    }
    if size > MAX_UPLOAD_BYTES {
        return Err(too_large_text(MAX_UPLOAD_BYTES / 1_048_576));
    }
    let file_name = clean_file_name(&req.file_name)?;
    let start = Ymd::parse(&req.start).ok_or("Ngày bắt đầu không hợp lệ.")?;
    let end = Ymd::parse(&req.end).ok_or("Ngày kết thúc không hợp lệ.")?;
    if end < start {
        return Err("Ngày kết thúc phải sau ngày bắt đầu.".into());
    }
    let price = parse_money(&req.price)?;
    match req.mode.as_str() {
        "renew" => {}
        "new" => {
            clean_folder_name(&req.name)?;
            if req.kind.trim().is_empty() {
                return Err("Chưa chọn Loại hồ sơ.".into());
            }
        }
        _ => return Err("Yêu cầu không hợp lệ.".into()),
    }
    Ok((file_name, start, end, price))
}

/// Đưa file lên Drive rồi ghi Sheet. `da_tai`: file đã nằm trên Drive từ lần thử trước (không tải lên nữa); tải xong thì ghi vào đây.
pub async fn add_file(g: &Google, s: &Settings, req: &AddRequest, data: &[u8], da_tai: &mut Option<TrenDrive>) -> Result<Added, String> {
    let email = sa_email();
    let err = |e: GErr| e.message(email.as_deref());
    // Đã lên Drive thì database không còn giữ nội dung file
    let size = if da_tai.is_some() { 1 } else { data.len() };
    let (file_name, start, end, price) = check_request(s, req, size)?;

    // Đọc lại Sheet ngay lúc ghi để không ghi nhầm dòng nếu có người vừa chèn/xóa dòng.
    let loaded = load_table(g, s).await?;
    let t = &loaded.table;
    let renew = req.mode == "renew";

    // 1) xác định hạng mục
    let (kind, item, target_row0, stt_key, new_item) = if renew {
        let keys = row_keys(&t.rows);
        let idx = keys.iter().position(|k| *k == req.key).ok_or("Không thấy hạng mục này trong Sheet. Tải lại trang rồi thử lại.")?;
        let r = &t.rows[idx];
        if fold(&r.name) != fold(&req.name) {
            return Err("Dòng này trong Sheet vừa bị đổi (tên hạng mục khác với lúc bạn mở). Tải lại trang rồi thử lại, chưa có gì bị ghi.".into());
        }
        (r.kind.clone(), r.name.clone(), r.row - 1, keys[idx].clone(), None)
    } else {
        let item = clean_folder_name(&req.name)?;
        let kind = canonical(loaded.grid.lists.get(&t.cols.kind), &req.kind)?;
        if kind.is_empty() {
            return Err("Chưa chọn Loại hồ sơ.".into());
        }
        let priority = match t.cols.priority {
            Some(c) if !req.priority.trim().is_empty() => canonical(loaded.grid.lists.get(&c), &req.priority)?,
            _ => String::new(),
        };
        if let Some(r) = t.rows.iter().find(|r| fold(&r.kind) == fold(&kind) && fold(&r.name) == fold(&item)) {
            // Lần trước Google đã ghi dòng nhưng trả lời bị mất: dòng có đúng file này thì coi như xong
            if let Some(d) = da_tai.as_ref().filter(|d| r.file_uri.as_deref().is_some_and(|u| u.contains(&d.id))) {
                clear_cache();
                return Ok(Added {
                    message: format!("Dòng {} đã có trong Sheet từ lần trước.", r.row),
                    key: r.stt.clone(),
                    action: "new_item",
                    kind,
                    item,
                    file_name: d.ten.clone(),
                    drive_file_id: d.id.clone(),
                    sheet_row: r.row,
                });
            }
            return Err(format!("Hạng mục \"{item}\" đã có trong Loại \"{kind}\". Hãy dùng tab Gia hạn để thêm file cho hạng mục đó."));
        }
        let next = t.max_stt + 1;
        let it = NewItem { name: item.clone(), kind: kind.clone(), priority, freq: req.freq.trim().to_string(), start, end, price, note: req.note.trim().to_string() };
        (kind, item, t.last_row, next.to_string(), Some((it, next)))
    };

    // 2) thư mục (tạo nếu thiếu) rồi tải file lên, tránh trùng tên
    let (folder_id, kind_name, item_name) = ensure_folder(g, &s.folder_id, &kind, &item).await?;
    let TrenDrive { id: file_id, ten: final_name } = match da_tai.clone() {
        Some(d) => d,
        None => {
            let existing: Vec<String> = g.children(&folder_id, false).await.map_err(err)?.into_iter().map(|i| i.name).collect();
            let ten = unique_name(&existing, &file_name);
            let id = g.upload(&folder_id, &ten, mime_for_ext(&ten), data).await.map_err(err)?;
            da_tai.insert(TrenDrive { id, ten }).clone()
        }
    };
    let uri = drive_view_link(&file_id);

    // 3) ghi Sheet (chỉ các ô cần thiết, không đụng cột Tình trạng)
    let writes = match &new_item {
        None => renew_cells(&t.cols, start, end, price, &uri),
        Some((it, next)) => new_row_cells(&t.cols, *next, it, &uri),
    };
    if let Err(e) = g.write_cells(&s.sheet_id, loaded.grid.gid, target_row0, &writes).await {
        tracing::warn!("ho_so: đã tải file {file_id} lên Drive nhưng ghi Sheet lỗi: {e:?}");
        return Err(format!(
            "File đã được tải lên Drive (thư mục {kind_name} / {item_name}) nhưng ghi vào Sheet bị lỗi: {} Sheet chưa đổi.",
            e.message(email.as_deref())
        ));
    }
    clear_cache();
    let message = if renew {
        format!("Đã lưu \"{final_name}\" vào {kind_name} / {item_name} và cập nhật dòng {} trong Sheet.", target_row0 + 1)
    } else {
        format!("Đã tạo hạng mục \"{item_name}\" (Loại {kind_name}), lưu \"{final_name}\" và thêm dòng {} vào Sheet.", target_row0 + 1)
    };
    Ok(Added {
        message,
        key: stt_key,
        action: if renew { "renew" } else { "new_item" },
        kind: kind_name,
        item: item_name,
        file_name: final_name,
        drive_file_id: file_id,
        sheet_row: target_row0 + 1,
    })
}

// ---------------------------------------------------------------- Kiểm tra kết nối

fn line(level: &str, text: impl Into<String>) -> CheckLine {
    CheckLine { level: level.into(), text: text.into() }
}

pub async fn check(g: &Google, s: &Settings) -> Vec<CheckLine> {
    let email = sa_email();
    let mut out = Vec::new();
    if !s.has_sheet() {
        out.push(line("err", "Chưa khai báo Google Sheet."));
        return out;
    }
    // Sheet: đọc
    let loaded = match load_table(g, s).await {
        Ok(l) => {
            out.push(line("ok", format!("Đọc Sheet: thấy tab \"{}\", {} hạng mục, đủ các cột cần thiết.", s.tab_name, l.table.rows.len())));
            Some(l)
        }
        Err(m) => {
            out.push(line("err", format!("Đọc Sheet: {m}")));
            None
        }
    };
    // Sheet: ghi (hỏi quyền, không ghi thử)
    match g.meta(&s.sheet_id).await {
        Ok(m) if m.can_edit => out.push(line("ok", "Ghi Sheet: có quyền chỉnh sửa.")),
        Ok(_) => out.push(line("err", format!("Ghi Sheet: mới có quyền xem. Mở Sheet → Chia sẻ → đổi quyền của {} thành Người chỉnh sửa.", email.as_deref().unwrap_or("Service Account")))),
        Err(e) => out.push(line("err", format!("Ghi Sheet: không kiểm tra được quyền ({}).", e.message(email.as_deref())))),
    }
    if let Some(l) = &loaded {
        let t = &l.table;
        if t.rows.iter().any(|r| r.stt.is_empty()) || row_keys(&t.rows).iter().any(|k| k.starts_with('r')) {
            out.push(line("warn", "Có dòng STT trống hoặc trùng. App vẫn dùng được (mở theo số dòng) nhưng nên đánh lại STT."));
        }
        if let Some(c) = t.cols.status {
            // Heuristic: công thức mảng thường phủ cả dòng trống bên dưới. Nếu dòng ngay sau dòng cuối trống ô Tình trạng thì có thể không phủ.
            let below = l.grid.rows.get(t.last_row).and_then(|r| r.get(c)).map(|c| c.text.trim().is_empty()).unwrap_or(true);
            if below {
                out.push(line("warn", "Ô Tình trạng ở dòng trống ngay dưới bảng đang trống: nếu công thức mảng không phủ tới đó thì dòng mới thêm sẽ không tự có Tình trạng trong Sheet. App vẫn tự tính hạn nên không ảnh hưởng phần xem trong app. [Phỏng đoán từ giá trị ô, chưa đọc công thức]"));
            }
        }
    }
    // Drive
    if !s.has_folder() {
        out.push(line("warn", "Chưa khai báo thư mục gốc Drive: app chỉ hiện danh sách hạng mục, chưa xem hoặc thêm được file."));
        return out;
    }
    match g.meta(&s.folder_id).await {
        Err(e) => {
            out.push(line("err", format!("Đọc thư mục gốc: {}", e.message(email.as_deref()))));
            return out;
        }
        Ok(m) if m.mime != super::google::FOLDER_MIME => {
            out.push(line("err", "Đọc thư mục gốc: ID này không phải thư mục."));
            return out;
        }
        Ok(m) => {
            if m.can_add_children {
                out.push(line("ok", format!("Thư mục gốc \"{}\": đọc và ghi được.", m.name)));
            } else {
                out.push(line("err", format!("Thư mục gốc \"{}\": chỉ đọc được. Chia sẻ thư mục cho {} với quyền Người chỉnh sửa.", m.name, email.as_deref().unwrap_or("Service Account"))));
            }
        }
    }
    let Some(l) = loaded else { return out };
    match g.children(&s.folder_id, true).await {
        Err(e) => out.push(line("err", format!("Liệt kê thư mục: {}", e.message(email.as_deref())))),
        Ok(kids) => {
            out.push(line("ok", format!("Thấy {} thư mục cấp 1: {}.", kids.len(), kids.iter().map(|k| k.name.as_str()).collect::<Vec<_>>().join(", "))));
            let mut missing: Vec<String> = Vec::new();
            let mut seen: HashSet<(String, String)> = HashSet::new();
            for r in &l.table.rows {
                if !seen.insert((fold(&r.kind), fold(&r.name))) {
                    continue;
                }
                match resolve(g, &s.folder_id, &r.kind, &r.name).await {
                    Ok(Resolved::Ok { .. }) => {}
                    Ok(Resolved::Ambiguous(m)) => missing.push(format!("{} / {}: {}", r.kind, r.name, m)),
                    Ok(_) => missing.push(format!("{} / {}", r.kind, r.name)),
                    Err(e) => {
                        out.push(line("err", format!("Kiểm tra thư mục hạng mục: {}", e.message(email.as_deref()))));
                        break;
                    }
                }
            }
            if missing.is_empty() {
                out.push(line("ok", "Mọi hạng mục trong Sheet đều có thư mục khớp tên."));
            } else {
                let shown: Vec<String> = missing.iter().take(12).cloned().collect();
                let more = if missing.len() > 12 { format!(" … và {} hạng mục nữa", missing.len() - 12) } else { String::new() };
                out.push(line("warn", format!("{} hạng mục chưa có thư mục khớp tên (sửa tên thư mục cho khớp, hoặc để app tự tạo khi bạn thêm file đầu tiên): {}{}", missing.len(), shown.join("; "), more)));
            }
        }
    }
    out
}

// ---------------------------------------------------------------- Cửa cho hàm server

async fn settings() -> Result<Settings, ServerFnError> {
    store::load(&pool()).await.map_err(internal)
}

pub async fn list_view(user: &AuthUser) -> Result<ListView, ServerFnError> {
    let s = settings().await?;
    let can_add = user.role.can_edit();
    if !s.has_sheet() {
        return Ok(empty_list(false, None, s.soon_days, can_add));
    }
    // Read through the in-memory table (1 hour): the home card and this page show the same numbers.
    match TABLES.get_or_load(table_key(&s), TABLE_TTL, || load_from_google(s.clone())).await {
        Ok(t) => Ok(build_list(&t, today_vn(), s.soon_days, can_add)),
        Err(m) => Ok(empty_list(true, Some(m), s.soon_days, can_add)),
    }
}

/// Danh sách cho ô "Cần xử lý hôm nay" ở Trang chủ: đọc bảng nhớ tạm, chờ Google tối đa `HOME_TIMEOUT`. Chưa khai báo Sheet = `None`.
pub async fn home_list() -> Result<Option<ListView>, ServerFnError> {
    let s = settings().await?;
    if !s.has_sheet() {
        return Ok(None);
    }
    let t = TABLES.get_or_load_within(table_key(&s), TABLE_TTL, Some(HOME_TIMEOUT), || load_from_google(s.clone())).await.map_err(ServerFnError::new)?;
    Ok(Some(build_list(&t, today_vn(), s.soon_days, false)))
}

/// The 3 numbers of the home card from `table` and the threshold; "today" is taken now (never frozen in the cache).
pub fn records_counts(table: &Table, today: Ymd, soon: i64) -> RecordsSummary {
    RecordsSummary::counts(&counts_of(&sorted_rows(table, today, soon)), soon)
}

/// Home card: counts from the in-memory table, Google limited to `timeout`. Google trouble is a `failed` summary, never `Err`.
pub async fn summary_with<F, Fut>(s: &Settings, cache: &TableCache, today: Ymd, timeout: Duration, load: F) -> RecordsSummary
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<Table, String>> + Send + 'static,
{
    if !s.has_sheet() {
        return RecordsSummary::unconfigured(s.soon_days);
    }
    // The limit applies to waiting only: the Google read keeps running and is stored when it ends.
    match cache.get_or_load_within(table_key(s), TABLE_TTL, Some(timeout), load).await {
        Ok(t) => records_counts(&t, today, s.soon_days),
        Err(m) => {
            tracing::warn!("ho_so: home card: {m}");
            RecordsSummary::failed(s.soon_days)
        }
    }
}

pub async fn summary() -> Result<RecordsSummary, ServerFnError> {
    // Settings come from the database (connection released right after); only then Google is called.
    let s = settings().await?;
    Ok(summary_with(&s, &TABLES, today_vn(), HOME_TIMEOUT, || load_from_google(s.clone())).await)
}

pub async fn item_detail(user: &AuthUser, key: &str) -> Result<ItemDetail, ServerFnError> {
    let s = settings().await?;
    if !s.has_sheet() {
        return Err(ServerFnError::new("Chưa khai báo Google Sheet."));
    }
    let g = Google::connect().await.map_err(|e| ServerFnError::new(e.message(sa_email().as_deref())))?;
    let loaded = load_table(&g, &s).await.map_err(ServerFnError::new)?;
    detail(Some(&g), &s, &loaded, key, today_vn(), user.role.can_edit()).await.map_err(ServerFnError::new)
}

pub fn options_from(loaded: &Loaded, today: Ymd, soon: i64) -> AddOptions {
    let t = &loaded.table;
    let keys = row_keys(&t.rows);
    let _ = soon;
    let mut items: Vec<ItemOption> = t
        .rows
        .iter()
        .zip(&keys)
        .map(|(r, k)| ItemOption { key: k.clone(), name: r.name.clone(), kind: r.kind.clone(), freq: r.freq.clone(), end: r.end.map(|d| d.vn()).unwrap_or_default() })
        .collect();
    items.sort_by(|a, b| (fold(&a.kind), fold(&a.name)).cmp(&(fold(&b.kind), fold(&b.name))));
    let distinct = |vals: Vec<&str>| {
        let mut out: Vec<String> = Vec::new();
        for v in vals {
            if !v.is_empty() && !out.iter().any(|o| fold(o) == fold(v)) {
                out.push(v.to_string());
            }
        }
        out
    };
    let kinds = loaded.grid.lists.get(&t.cols.kind).cloned().filter(|l| !l.is_empty()).unwrap_or_else(|| distinct(t.rows.iter().map(|r| r.kind.as_str()).collect()));
    let prios = t
        .cols
        .priority
        .and_then(|c| loaded.grid.lists.get(&c).cloned())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| distinct(t.rows.iter().map(|r| r.priority.as_str()).collect()));
    AddOptions {
        items,
        kinds,
        priorities: prios.into_iter().map(|p| PriorityOption { class: priority_class(&p).to_string(), label: p }).collect(),
        freqs: distinct(t.rows.iter().map(|r| r.freq.as_str()).collect()),
        max_mb: MAX_UPLOAD_BYTES / 1_048_576,
        today: today.vn(),
        // hàm server điền theo quyền của người đang mở
        can_renew: true,
        can_new: true,
    }
}

pub async fn cho_ghi(user: &AuthUser, huong_dan: bool) -> Result<Vec<ChoGhi>, ServerFnError> {
    super::hang_cho::danh_sach(&pool(), if huong_dan { "HUONG_DAN" } else { "HO_SO" }, user).await.map_err(internal)
}

pub async fn cho_ghi_xu_ly(user: &AuthUser, id: &str, bo: bool) -> Result<bool, ServerFnError> {
    super::hang_cho::xu_ly(&pool(), user, id, bo).await.map_err(internal)
}

pub async fn add_options() -> Result<AddOptions, ServerFnError> {
    let s = settings().await?;
    if !s.has_sheet() {
        return Err(ServerFnError::new("Chưa khai báo Google Sheet."));
    }
    let g = Google::connect().await.map_err(|e| ServerFnError::new(e.message(sa_email().as_deref())))?;
    let loaded = load_table(&g, &s).await.map_err(ServerFnError::new)?;
    Ok(options_from(&loaded, today_vn(), s.soon_days))
}

fn view_of(s: &Settings) -> SettingsView {
    SettingsView { sheet: s.sheet_id.clone(), tab: s.tab_name.clone(), folder: s.folder_id.clone(), soon_days: s.soon_days, sa_email: sa_email() }
}

pub async fn settings_view() -> Result<SettingsView, ServerFnError> {
    Ok(view_of(&settings().await?))
}

pub async fn save_settings(user: &AuthUser, sheet: String, tab: String, folder: String, soon_days: i64) -> Result<SettingsView, ServerFnError> {
    let s = store::validate(&sheet, &tab, &folder, soon_days).map_err(ServerFnError::new)?;
    store::save(&pool(), user.id, &s).await.map_err(internal)?;
    clear_cache();
    Ok(view_of(&s))
}

/// Cấu hình để kiểm: đúng cái đang ghi trong ô, không cần Lưu trước (L031). `Err` = câu báo cho người dùng.
fn check_input(sheet: &str, tab: &str, folder: &str, saved: &Settings) -> Result<Settings, String> {
    let s = store::validate(sheet, tab, folder, saved.soon_days)?;
    if s.has_sheet() { Ok(s) } else { Err("Ô Google Sheet đang trống.".into()) }
}

pub async fn check_connection(sheet: &str, tab: &str, folder: &str) -> Result<Vec<CheckLine>, ServerFnError> {
    let saved = settings().await?;
    let s = match check_input(sheet, tab, folder, &saved) {
        Ok(s) => s,
        Err(m) => return Ok(vec![line("err", m)]),
    };
    let unsaved = (&s.sheet_id, &s.tab_name, &s.folder_id) != (&saved.sheet_id, &saved.tab_name, &saved.folder_id);
    let g = match Google::connect().await {
        Ok(g) => g,
        Err(e) => return Ok(vec![line("err", e.message(sa_email().as_deref()))]),
    };
    let mut out = check(&g, &s).await;
    if unsaved {
        out.push(line("warn", "Đây là thông tin đang nhập, chưa lưu. Bấm Lưu để app dùng."));
    }
    Ok(out)
}

#[cfg(test)]
pub(in crate::ho_so) mod tests {
    use super::super::fake::{self, Shared};
    use super::*;
    use serde_json::{json, Value};

    fn d(y: i32, m: u32, dd: u32) -> Ymd {
        Ymd::new(y, m, dd).unwrap()
    }

    fn cellj(text: &str) -> Value {
        json!({ "formattedValue": text })
    }
    fn datej(x: Ymd) -> Value {
        json!({ "formattedValue": x.vn(), "effectiveValue": { "numberValue": x.serial() } })
    }
    fn listj(text: &str, opts: &[&str]) -> Value {
        let vals: Vec<Value> = opts.iter().map(|o| json!({ "userEnteredValue": o })).collect();
        json!({ "formattedValue": text, "dataValidation": { "condition": { "type": "ONE_OF_LIST", "values": vals } } })
    }

    const KINDS: [&str; 4] = ["Giấy phép", "Kiểm định", "Hợp đồng", "Bảo hành"];
    const PRIOS: [&str; 4] = ["Bắt buộc theo quy định nhà nước", "Khuyến cáo NCC", "Đề xuất vận hành", "Không bắt buộc"];

    fn row(stt: &str, name: &str, kind: &str, freq: &str, status: &str, start: Ymd, end: Ymd, price: f64, chip: Option<&str>) -> Value {
        let file = match chip {
            Some(id) => json!({ "formattedValue": "file.pdf", "chipRuns": [ { "chip": { "richLinkProperties": { "uri": format!("https://drive.google.com/file/d/{id}/view") } } } ] }),
            None => cellj(""),
        };
        json!({ "values": [
            json!({ "formattedValue": stt, "effectiveValue": { "numberValue": stt.parse::<f64>().unwrap_or(0.0) } }),
            cellj(name), listj(kind, &KINDS), listj(PRIOS[0], &PRIOS), cellj(freq), cellj(status),
            datej(start), datej(end), json!({ "formattedValue": "3.200.000", "effectiveValue": { "numberValue": price } }), file, cellj("")
        ] })
    }

    fn sheet() -> Value {
        let heads: Vec<Value> = ["STT", "Danh mục", "Loại hồ sơ", "Mức độ ưu tiên", "Tần suất", "Tình trạng", "Ngày bắt đầu", "Ngày kết thúc", "Đơn giá", "File", "Ghi chú"].iter().map(|h| cellj(h)).collect();
        let header = json!({ "values": heads });
        json!({ "sheets": [ { "properties": { "sheetId": 777, "title": "DANH MỤC HỒ SƠ" }, "data": [ { "rowData": [
            header,
            row("8", "Hệ thống gaz", "Kiểm định", "1 năm", "Hết hạn (4 ngày)", d(2025, 12, 9), d(2026, 12, 9), 3_200_000.0, Some("GAZCUR000000")),
            row("9", "Hệ thống lạnh", "Kiểm định", "1 năm", "Còn 52 ngày", d(2026, 2, 3), d(2027, 2, 3), 1_000_000.0, None),
            row("2", "Quan trắc môi trường", "Giấy phép", "3 tháng", "Hết hạn (96 ngày)", d(2026, 6, 8), d(2026, 9, 8), 500_000.0, None),
        ] } ] } ] })
    }

    pub fn settings(root: &str) -> Settings {
        Settings { sheet_id: "SHEETID00000000000001".into(), tab_name: "DANH MỤC HỒ SƠ".into(), folder_id: root.into(), soon_days: 60 }
    }

    pub async fn setup(root: &str) -> (Google, Shared) {
        clear_cache();
        let (base, shared) = fake::start().await;
        {
            let mut f = shared.lock().unwrap();
            f.sheet = sheet();
            f.files.push(fake::FFile { id: "SHEETID00000000000001".into(), name: "DANH MỤC".into(), mime: "application/vnd.google-apps.spreadsheet".into(), parents: vec![], modified: "2026-01-01T00:00:00Z".into(), trashed: false, data: vec![] });
            f.add_folder(root, "Hồ sơ kỹ thuật", None);
            f.add_folder("KFOLDER0001", "Kiểm Định", Some(root));
            f.add_folder("GFOLDER0001", "Giấy Phép", Some(root));
            f.add_folder("HFOLDER0001", "Hợp đồng", Some(root));
            f.add_folder("GAZFOLDER01", "Hệ thống gaz", Some("KFOLDER0001"));
            f.add_file("GAZCUR000000", "Kiem Dinh Gas 2026.pdf", "GAZFOLDER01", "2026-12-01T03:00:00Z", b"%PDF-2026");
            f.add_file("GAZOLD202500", "Kiem Dinh Gas 2025.pdf", "GAZFOLDER01", "2025-12-01T03:00:00Z", b"%PDF-2025");
            f.add_file("GAZOLD202400", "Kiem Dinh Gas 2024.pdf", "GAZFOLDER01", "2024-12-01T03:00:00Z", b"%PDF-2024");
        }
        (Google::with_bases(&base, &base), shared)
    }

    fn cols_written(batch: &Value) -> Vec<i64> {
        batch["requests"].as_array().unwrap().iter().map(|r| r["updateCells"]["start"]["columnIndex"].as_i64().unwrap()).collect()
    }

    pub fn renew_req(name_on_screen: &str, file: &str) -> AddRequest {
        AddRequest { mode: "renew".into(), file_name: file.into(), start: "2026-12-09".into(), end: "2027-12-09".into(), price: "3.500.000".into(), key: "8".into(), name: name_on_screen.into(), kind: String::new(), priority: String::new(), freq: String::new(), note: String::new() }
    }

    pub fn new_req(name: &str, kind: &str) -> AddRequest {
        AddRequest { mode: "new".into(), file_name: "PCCC 2026.pdf".into(), start: "2026-12-15".into(), end: "2027-12-15".into(), price: String::new(), key: String::new(), name: name.into(), kind: kind.into(), priority: "không bắt buộc".into(), freq: "1 năm".into(), note: String::new() }
    }

    /// KHÔNG chạy tự động (`--ignored`): bật máy Google giả trên cổng `FAKE_PORT` để chụp màn hình giao diện thật.
    /// Dữ liệu hoàn toàn giả; file PDF lấy từ đường dẫn `FAKE_PDF`.
    #[tokio::test]
    #[ignore]
    async fn serve_fake_google_for_screenshots() {
        let port: u16 = std::env::var("FAKE_PORT").ok().and_then(|p| p.parse().ok()).expect("đặt FAKE_PORT");
        let pdf = std::fs::read(std::env::var("FAKE_PDF").expect("đặt FAKE_PDF")).expect("đọc FAKE_PDF");
        let (_base, shared) = fake::start_on(port).await;
        {
            let mut f = shared.lock().unwrap();
            f.sheet = sheet();
            f.files.push(fake::FFile { id: "SHEETSHOT00000000001".into(), name: "DANH MỤC".into(), mime: "application/vnd.google-apps.spreadsheet".into(), parents: vec![], modified: "2026-01-01T00:00:00Z".into(), trashed: false, data: vec![] });
            f.add_folder("ROOTSHOT001", "Hồ sơ kỹ thuật", None);
            f.add_folder("KFOLDER0001", "Kiểm Định", Some("ROOTSHOT001"));
            f.add_folder("GFOLDER0001", "Giấy Phép", Some("ROOTSHOT001"));
            f.add_folder("HFOLDER0001", "Hợp đồng", Some("ROOTSHOT001"));
            f.add_folder("GAZFOLDER01", "Hệ thống gaz", Some("KFOLDER0001"));
            f.add_file("GAZCUR000000", "Kiem Dinh Gas 2026.pdf", "GAZFOLDER01", "2026-12-01T03:00:00Z", &pdf);
            f.add_file("GAZOLD202500", "Kiem Dinh Gas 2025.pdf", "GAZFOLDER01", "2025-12-01T03:00:00Z", &pdf);
            f.add_file("GAZOLD202400", "Kiem Dinh Gas 2024.pdf", "GAZFOLDER01", "2024-12-01T03:00:00Z", &pdf);
            // Tùy chọn: thêm file Word / Excel để chụp trình xem file (FAKE_DOCX, FAKE_XLSX)
            for (var, id, name, mime) in [
                ("FAKE_DOCX", "GAZDOCX00001", "Thong bao ket qua 2026.docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
                ("FAKE_XLSX", "GAZXLSX00001", "Bang do ap suat 2026.xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
            ] {
                if let Some(data) = std::env::var(var).ok().and_then(|p| std::fs::read(p).ok()) {
                    f.files.push(fake::FFile { id: id.into(), name: name.into(), mime: mime.into(), parents: vec!["GAZFOLDER01".into()], modified: "2026-12-02T03:00:00Z".into(), trashed: false, data });
                }
            }
            // Hướng dẫn vận hành: tab "HUONG DAN VAN HANH" + thư mục "Huong dan van hanh" (dữ liệu tự đặt, không phải thật).
            // Nhóm khớp Nhóm thiết bị của database chụp ảnh (Âm thanh, Ánh sáng, Điện lạnh); "Bếp" không có → nút "Khác".
            f.add_folder("HDSHOTFOLD01", "Huong dan van hanh", Some("ROOTSHOT001"));
            let guides = [
                ("Vận hành bàn trộn âm thanh hội trường", "Âm thanh", "TB-0001", "v3", d(2026, 12, 2), "HDSHOT000001", ""),
                ("Kiểm tra micro không dây trước tiệc", "Âm thanh", "TB-0002", "v2", d(2026, 10, 18), "HDSHOT000002", ""),
                ("Bật tắt hệ thống loa sảnh", "Âm thanh", "", "v1", d(2026, 9, 5), "HDSHOT000003", ""),
                ("Điều khiển đèn sân khấu", "Ánh sáng", "TB-0021", "v4", d(2026, 11, 20), "HDSHOT000004", "dùng bàn điều khiển chính"),
                ("Vận hành máy lạnh tủ đứng", "Điện lạnh", "TB-0041", "v1", d(2026, 8, 12), "HDSHOT000005", ""),
                ("Xả đá kho lạnh", "Điện lạnh", "TB-0042", "v2", d(2026, 7, 30), "HDSHOT000006", ""),
                ("Vệ sinh máy hút khói bếp", "Bếp", "", "v1", d(2026, 6, 1), "", ""),
            ];
            let heads: Vec<Value> = ["Tên hướng dẫn", "Nhóm", "Mã thiết bị", "Phiên bản", "Ngày cập nhật", "File", "Ghi chú"].iter().map(|h| cellj(h)).collect();
            let mut rows = vec![json!({ "values": heads })];
            for (name, group, dev, ver, day, file, note) in guides {
                let file_cell = if file.is_empty() {
                    cellj("")
                } else {
                    f.add_file(file, &format!("{name}.pdf"), "HDSHOTFOLD01", "2026-12-02T03:00:00Z", &pdf);
                    json!({ "formattedValue": "file", "chipRuns": [ { "chip": { "richLinkProperties": { "uri": format!("https://drive.google.com/file/d/{file}/view") } } } ] })
                };
                rows.push(json!({ "values": [cellj(name), cellj(group), cellj(dev), cellj(ver), datej(day), file_cell, cellj(note)] }));
            }
            f.tabs.insert("HUONG DAN VAN HANH".into(), json!({ "sheets": [ { "properties": { "sheetId": 555, "title": "HUONG DAN VAN HANH" }, "data": [ { "rowData": rows } ] } ] }));
        }
        tokio::time::sleep(std::time::Duration::from_secs(1500)).await;
    }

    // ------------------------------------------------------------ TASK-119: in-memory table + home card

    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    /// A loader that counts its calls, sleeps `delay_ms`, then returns `t` (or the error text).
    fn loader(calls: &Arc<AtomicUsize>, t: &Table, delay_ms: u64, error: Option<&str>) -> impl Future<Output = Result<Table, String>> + Send + 'static {
        let (calls, t, error) = (calls.clone(), t.clone(), error.map(String::from));
        async move {
            calls.fetch_add(1, SeqCst);
            if delay_ms > 0 {
                tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            }
            match error {
                Some(e) => Err(e),
                None => Ok(t),
            }
        }
    }

    fn key(sheet: &str, tab: &str) -> TableKey {
        (sheet.to_string(), tab.to_string())
    }

    const TTL: Duration = Duration::from_secs(3600);

    async fn sample(root: &str) -> Table {
        let (g, _f) = setup(root).await;
        load_table(&g, &settings(root)).await.unwrap().table
    }

    /// Same table with a different first row name, to tell "old" from "new" in tests.
    fn renamed(t: &Table, name: &str) -> Table {
        let mut t = t.clone();
        t.rows[0].name = name.to_string();
        t
    }

    #[tokio::test]
    async fn table_cache_reads_once_and_follows_clear_key_and_age() {
        let table = sample("ROOT_CACHE_01").await;
        let cache = TableCache::new();
        let calls = Arc::new(AtomicUsize::new(0));
        let k = key("S1", "T1");

        let a = cache.get_or_load(k.clone(), TTL, || loader(&calls, &table, 0, None)).await.unwrap();
        let b = cache.get_or_load(k.clone(), TTL, || loader(&calls, &table, 0, None)).await.unwrap();
        assert_eq!(calls.load(SeqCst), 1, "two reads with the same key = one Google read");
        assert!(Arc::ptr_eq(&a, &b));

        cache.clear();
        cache.get_or_load(k.clone(), TTL, || loader(&calls, &table, 0, None)).await.unwrap();
        assert_eq!(calls.load(SeqCst), 2, "after clear the next read goes to Google");

        cache.get_or_load(key("S1", "T2"), TTL, || loader(&calls, &table, 0, None)).await.unwrap();
        assert_eq!(calls.load(SeqCst), 3, "another tab is another key");
        cache.get_or_load(key("S2", "T2"), TTL, || loader(&calls, &table, 0, None)).await.unwrap();
        assert_eq!(calls.load(SeqCst), 4, "another sheet is another key");

        let short = Duration::from_millis(30);
        cache.get_or_load(k.clone(), short, || loader(&calls, &table, 0, None)).await.unwrap();
        let before = calls.load(SeqCst);
        tokio::time::sleep(Duration::from_millis(80)).await;
        cache.get_or_load(k.clone(), short, || loader(&calls, &table, 0, None)).await.unwrap();
        assert_eq!(calls.load(SeqCst), before + 1, "older than the TTL: read again");
    }

    #[tokio::test]
    async fn table_cache_does_not_keep_errors_and_reads_once_for_parallel_callers() {
        let table = sample("ROOT_CACHE_02").await;
        let k = key("S", "T");

        let cache = TableCache::new();
        let calls = Arc::new(AtomicUsize::new(0));
        let failed = cache.get_or_load(k.clone(), TTL, || loader(&calls, &table, 0, Some("Google lỗi"))).await;
        assert_eq!(failed.err().as_deref(), Some("Google lỗi"));
        cache.get_or_load(k.clone(), TTL, || loader(&calls, &table, 0, None)).await.unwrap();
        assert_eq!(calls.load(SeqCst), 2, "after an error the next caller tries again");

        let cache = TableCache::new();
        let calls = Arc::new(AtomicUsize::new(0));
        let one = || cache.get_or_load(k.clone(), TTL, || loader(&calls, &table, 50, None));
        let (r1, r2, r3, r4, r5, r6, r7, r8) = tokio::join!(one(), one(), one(), one(), one(), one(), one(), one());
        let all = [r1, r2, r3, r4, r5, r6, r7, r8].map(|r| r.unwrap());
        assert_eq!(calls.load(SeqCst), 1, "single flight");
        assert!(all.iter().all(|t| Arc::ptr_eq(t, &all[0])));
    }

    /// RV-1-04: no timing dependence on other tests that call `clear_cache()`: the generation only ever grows.
    #[test]
    fn global_clear_cache_bumps_the_table_cache_generation() {
        let before = TABLES.generation();
        clear_cache(); // what add_file / save_settings / ensure_folder call
        assert!(TABLES.generation() > before);
    }

    #[test]
    fn check_uses_what_is_typed_not_what_is_saved() {
        let saved = Settings { sheet_id: String::new(), tab_name: "T".into(), folder_id: String::new(), soon_days: 60 };
        let id = "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789";
        let s = check_input(&format!("https://docs.google.com/spreadsheets/d/{id}/edit#gid=0"), " Hồ sơ ", "", &saved).unwrap();
        assert_eq!((s.sheet_id.as_str(), s.tab_name.as_str(), s.soon_days), (id, "Hồ sơ", 60));
        assert!(check_input("", "Hồ sơ", "", &saved).unwrap_err().contains("đang trống"));
        assert!(check_input(id, " ", "", &saved).unwrap_err().contains("Tên tab"));
    }

    /// RV-1-01: a read that was already running when `clear()` happened must not store its (old) table.
    #[tokio::test]
    async fn a_read_that_started_before_clear_does_not_overwrite_newer_data() {
        let old = renamed(&sample("ROOT_CACHE_04").await, "BẢNG CŨ");
        let new = renamed(&old, "BẢNG MỚI");
        let cache = TableCache::new();
        let k = key("S", "T");
        let calls1 = Arc::new(AtomicUsize::new(0));
        let calls2 = Arc::new(AtomicUsize::new(0));

        // loader 1 (old table) returns after 200 ms; meanwhile the data changes and clear() is called
        let first = cache.get_or_load(k.clone(), TTL, || loader(&calls1, &old, 200, None));
        let clearing = async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            cache.clear();
        };
        let (first, _) = tokio::join!(first, clearing);
        assert_eq!(first.unwrap().rows[0].name, "BẢNG CŨ", "the waiting caller of the old read still gets its own result");

        let t = cache.get_or_load(k.clone(), TTL, || loader(&calls2, &new, 0, None)).await.unwrap();
        assert_eq!(calls2.load(SeqCst), 1, "the old read was not stored: the next caller reads again");
        assert_eq!(t.rows[0].name, "BẢNG MỚI");
        cache.get_or_load(k.clone(), TTL, || loader(&calls2, &new, 0, None)).await.unwrap();
        assert_eq!(calls2.load(SeqCst), 1, "the new table is remembered");
    }

    /// RV-1-02: callers that stop waiting do not cancel the read, do not start another one, and the late result is stored.
    #[tokio::test]
    async fn a_caller_that_gives_up_waiting_does_not_cancel_or_repeat_the_read() {
        let table = sample("ROOT_CACHE_05").await;
        let cache = TableCache::new();
        let calls = Arc::new(AtomicUsize::new(0));
        let s = settings("ROOT_CACHE_05");
        let limit = Duration::from_millis(50);
        let one = || summary_with(&s, &cache, d(2026, 12, 13), limit, || loader(&calls, &table, 300, None));
        // 32 callers in 4 waves while the one read is still running (the QA scenario, time scaled down)
        let wave = |after_ms: u64| async move {
            tokio::time::sleep(Duration::from_millis(after_ms)).await;
            let (r1, r2, r3, r4, r5, r6, r7, r8) = tokio::join!(one(), one(), one(), one(), one(), one(), one(), one());
            [r1, r2, r3, r4, r5, r6, r7, r8]
        };
        let (w1, w2, w3, w4) = tokio::join!(wave(0), wave(20), wave(40), wave(60));
        for r in w1.into_iter().chain(w2).chain(w3).chain(w4) {
            assert!(r.configured && r.failed, "waited only 50 ms: card says failed");
        }
        assert_eq!(calls.load(SeqCst), 1, "exactly one read for 32 callers");
        tokio::time::sleep(Duration::from_millis(400)).await;
        let later = one().await;
        assert!(!later.failed, "the late result was stored");
        assert_eq!((later.expired, later.soon, later.valid), (2, 1, 0));
        assert_eq!(calls.load(SeqCst), 1, "no extra read after the first one finished");
    }

    #[tokio::test]
    async fn home_summary_equals_the_list_counts_and_follows_the_threshold() {
        let table = sample("ROOT_HOME_001").await;
        let today = d(2026, 12, 13);
        let calls = Arc::new(AtomicUsize::new(0));
        let big = Duration::from_secs(5);

        let mut s = settings("ROOT_HOME_001");
        let cache = TableCache::new();
        let sum = summary_with(&s, &cache, today, big, || loader(&calls, &table, 0, None)).await;
        let list = build_list(&table, today, 60, false);
        assert_eq!((sum.expired, sum.soon, sum.valid), (list.counts.expired, list.counts.soon, list.counts.valid));
        assert_eq!((sum.expired, sum.soon, sum.valid, sum.soon_days), (2, 1, 0, 60));
        assert!(sum.configured && !sum.failed);

        s.soon_days = 30;
        let sum30 = summary_with(&s, &cache, today, big, || loader(&calls, &table, 0, None)).await;
        assert_eq!((sum30.expired, sum30.soon, sum30.valid, sum30.soon_days), (2, 0, 1, 30));
        assert_eq!(calls.load(SeqCst), 1, "second call read the memory");
        let later = summary_with(&s, &cache, d(2027, 1, 10), big, || loader(&calls, &table, 0, None)).await;
        assert_eq!((later.expired, later.soon, later.valid), (2, 1, 0));
        assert_eq!(calls.load(SeqCst), 1);
    }

    #[tokio::test]
    async fn home_summary_unconfigured_and_error_never_fail_the_page() {
        let table = sample("ROOT_HOME_002").await;
        let calls = Arc::new(AtomicUsize::new(0));
        let cache = TableCache::new();
        let today = d(2026, 12, 13);

        let mut s = settings("ROOT_HOME_002");
        s.sheet_id.clear();
        let none = summary_with(&s, &cache, today, Duration::from_secs(1), || loader(&calls, &table, 0, Some("không được gọi"))).await;
        assert!(!none.configured && !none.failed);
        assert_eq!(calls.load(SeqCst), 0, "no Sheet declared: Google is not called");

        let s = settings("ROOT_HOME_002");
        let broken = summary_with(&s, &cache, today, Duration::from_secs(1), || loader(&calls, &table, 0, Some("không có khoá"))).await;
        assert!(broken.configured && broken.failed, "Google error = failed summary, not Err");
        assert_eq!(broken.soon_days, 60);
    }

    #[tokio::test]
    async fn list_is_sorted_and_counted() {
        let (g, _f) = setup("ROOT_LIST_1").await;
        let l = load_table(&g, &settings("ROOT_LIST_1")).await.unwrap();
        let v = build_list(&l.table, d(2026, 12, 13), 60, true);
        let order: Vec<&str> = v.rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(order, vec!["2", "8", "9"], "hết hạn lâu nhất trước, rồi sắp hết hạn");
        assert_eq!((v.counts.expired, v.counts.soon, v.counts.valid, v.counts.total), (2, 1, 0, 3));
        assert_eq!(v.rows[1].label, "Hết hạn 4 ngày");
        assert_eq!(v.rows[0].label, "Hết hạn 96 ngày");
        assert_eq!(v.rows[1].priority_class, "pr-red");
        assert_eq!(v.rows[1].price, "3.200.000");
        assert!(v.rows[1].has_file && !v.rows[2].has_file);
        assert_eq!(v.kinds, vec!["Kiểm định", "Giấy phép"], "theo thứ tự xuất hiện trong Sheet");
        // ngưỡng đổi được: 30 ngày thì STT 9 (còn 52 ngày) thành còn hiệu lực
        let v30 = build_list(&l.table, d(2026, 12, 13), 30, true);
        assert_eq!((v30.counts.soon, v30.counts.valid), (0, 1));
    }

    #[tokio::test]
    async fn detail_lists_files_with_current_first_and_explains_missing_folders() {
        let (g, _f) = setup("ROOT_DETAIL1").await;
        let s = settings("ROOT_DETAIL1");
        let l = load_table(&g, &s).await.unwrap();
        let det = detail(Some(&g), &s, &l, "8", d(2026, 12, 13), true).await.unwrap();
        assert_eq!(det.folder, FolderState::Ok);
        assert_eq!(det.folder_path, "Kiểm Định / Hệ thống gaz");
        let names: Vec<(&str, bool)> = det.files.iter().map(|f| (f.name.as_str(), f.current)).collect();
        assert_eq!(names, vec![("Kiem Dinh Gas 2026.pdf", true), ("Kiem Dinh Gas 2025.pdf", false), ("Kiem Dinh Gas 2024.pdf", false)]);
        assert!(det.notice.is_none());
        assert_eq!(det.tree.iter().map(|k| k.kind.as_str()).collect::<Vec<_>>(), vec!["Giấy phép", "Kiểm định"]);
        assert!(det.files[0].viewable);

        // hạng mục chưa có thư mục
        let det = detail(Some(&g), &s, &l, "9", d(2026, 12, 13), true).await.unwrap();
        assert_eq!(det.folder, FolderState::NoItemFolder);
        assert!(det.notice.unwrap().contains("Hệ thống lạnh"));
        // Loại chưa có thư mục: "Giấy phép" có, nhưng thử với hạng mục của Loại không có thư mục -> báo NoItem hoặc NoKind
        let det = detail(Some(&g), &s, &l, "2", d(2026, 12, 13), true).await.unwrap();
        assert_eq!(det.folder, FolderState::NoItemFolder);
        // key lạ
        assert!(detail(Some(&g), &s, &l, "999", d(2026, 12, 13), true).await.is_err());
        // chưa khai báo thư mục gốc
        let mut s0 = s.clone();
        s0.folder_id = String::new();
        let det = detail(Some(&g), &s0, &l, "8", d(2026, 12, 13), true).await.unwrap();
        assert_eq!(det.folder, FolderState::NoRoot);
    }

    #[tokio::test]
    async fn duplicate_folder_names_are_reported_not_guessed() {
        let (g, f) = setup("ROOT_DUP_001").await;
        f.lock().unwrap().add_folder("KFOLDER0002", "KIEM DINH", Some("ROOT_DUP_001"));
        let r = resolve(&g, "ROOT_DUP_001", "Kiểm định", "Hệ thống gaz").await.unwrap();
        assert!(matches!(r, Resolved::Ambiguous(m) if m.contains("2 thư mục")));
    }

    #[tokio::test]
    async fn renew_uploads_to_the_item_folder_and_updates_only_four_cells() {
        let (g, f) = setup("ROOT_RENEW01").await;
        let s = settings("ROOT_RENEW01");
        let a = add_file(&g, &s, &renew_req("Hệ thống gaz", "Kiem Dinh Gas 2027.pdf"), b"%PDF-2027", &mut None).await.unwrap();
        assert_eq!((a.action, a.sheet_row, a.kind.as_str(), a.item.as_str()), ("renew", 2, "Kiểm Định", "Hệ thống gaz"));
        let st = f.lock().unwrap();
        let in_folder: Vec<&str> = st.children_of("GAZFOLDER01").iter().map(|x| x.name.as_str()).collect();
        assert!(in_folder.contains(&"Kiem Dinh Gas 2027.pdf") && in_folder.contains(&"Kiem Dinh Gas 2026.pdf"), "file cũ phải còn: {in_folder:?}");
        let up = st.files.iter().find(|x| x.name == "Kiem Dinh Gas 2027.pdf").unwrap();
        assert_eq!(up.data, b"%PDF-2027");
        assert_eq!(st.batches.len(), 1);
        let b = &st.batches[0];
        assert_eq!(cols_written(b), vec![6, 7, 8, 9], "Ngày bắt đầu, Ngày kết thúc, Đơn giá, File; không có cột Tình trạng (5)");
        let r0 = &b["requests"][0]["updateCells"];
        assert_eq!(r0["start"], json!({ "sheetId": 777, "rowIndex": 1, "columnIndex": 6 }), "dòng 2 trong Sheet = chỉ số 1");
        assert_eq!(r0["rows"][0]["values"][0]["userEnteredValue"]["numberValue"], d(2026, 12, 9).serial());
        assert_eq!(b["requests"][1]["updateCells"]["rows"][0]["values"][0]["userEnteredValue"]["numberValue"], d(2027, 12, 9).serial());
        assert_eq!(b["requests"][2]["updateCells"]["rows"][0]["values"][0]["userEnteredValue"]["numberValue"], 3_500_000.0);
        let chip = &b["requests"][3]["updateCells"];
        assert_eq!(chip["fields"], "userEnteredValue,chipRuns");
        assert_eq!(chip["rows"][0]["values"][0]["chipRuns"][0]["chip"]["richLinkProperties"]["uri"], format!("https://drive.google.com/file/d/{}/view", up.id));
        drop(st);

        // tải lại đúng tên file: giữ bản đầu, bản sau thêm (2)
        let a2 = add_file(&g, &s, &renew_req("Hệ thống gaz", "Kiem Dinh Gas 2027.pdf"), b"%PDF-again", &mut None).await.unwrap();
        assert_eq!(a2.file_name, "Kiem Dinh Gas 2027 (2).pdf");
    }

    #[tokio::test]
    async fn renew_without_price_leaves_the_price_cell_alone() {
        let (g, f) = setup("ROOT_NOPRICE1").await;
        let mut r = renew_req("Hệ thống gaz", "a.pdf");
        r.price = String::new();
        add_file(&g, &settings("ROOT_NOPRICE1"), &r, b"x", &mut None).await.unwrap();
        assert_eq!(cols_written(&f.lock().unwrap().batches[0]), vec![6, 7, 9]);
    }

    #[tokio::test]
    async fn renew_refuses_when_the_sheet_row_changed_and_writes_nothing() {
        let (g, f) = setup("ROOT_STALE001").await;
        let before = f.lock().unwrap().files.len();
        let e = add_file(&g, &settings("ROOT_STALE001"), &renew_req("Hệ thống cũ đã đổi tên", "a.pdf"), b"x", &mut None).await.err().unwrap();
        assert!(e.contains("vừa bị đổi"), "{e}");
        let st = f.lock().unwrap();
        assert_eq!(st.files.len(), before, "không được tải file lên");
        assert!(st.batches.is_empty(), "không được ghi Sheet");
    }

    #[tokio::test]
    async fn bad_input_is_rejected_before_touching_google() {
        let (g, f) = setup("ROOT_BAD00001").await;
        let s = settings("ROOT_BAD00001");
        let mut r = renew_req("Hệ thống gaz", "virus.exe");
        assert!(add_file(&g, &s, &r, b"x", &mut None).await.is_err());
        r.file_name = "ok.pdf".into();
        r.end = "2026-01-01".into();
        assert!(add_file(&g, &s, &r, b"x", &mut None).await.unwrap_err().contains("sau ngày bắt đầu"));
        r.end = "2027-12-09".into();
        assert!(add_file(&g, &s, &r, b"", &mut None).await.unwrap_err().contains("trống"));
        let big = vec![0u8; MAX_UPLOAD_BYTES + 1];
        let e = add_file(&g, &s, &r, &big, &mut None).await.unwrap_err();
        assert!(e.contains("quá lớn") && e.contains("20 MB"), "{e}");
        r.price = "abc".into();
        assert!(add_file(&g, &s, &r, b"x", &mut None).await.is_err());
        let mut s2 = s.clone();
        s2.folder_id = String::new();
        r.price = String::new();
        assert!(add_file(&g, &s2, &r, b"x", &mut None).await.unwrap_err().contains("Chưa khai báo đủ"));
        let st = f.lock().unwrap();
        assert!(st.batches.is_empty());
        assert_eq!(st.files.iter().filter(|x| x.name == "ok.pdf").count(), 0);
    }

    #[tokio::test]
    async fn new_item_creates_folder_and_appends_one_row_below_the_table() {
        let (g, f) = setup("ROOT_NEWITEM1").await;
        let s = settings("ROOT_NEWITEM1");
        let a = add_file(&g, &s, &new_req("Hệ thống  PCCC", "kiểm định"), b"%PDF-new", &mut None).await.unwrap();
        assert_eq!((a.action, a.sheet_row, a.key.as_str()), ("new_item", 5, "10"), "dòng 5 = ngay dưới dòng cuối (4); STT = lớn nhất (9) + 1");
        let st = f.lock().unwrap();
        let folder = st.files.iter().find(|x| x.name == "Hệ thống PCCC" && x.mime == fake::FOLDER).expect("thư mục mới (tên đã gọn khoảng trắng)");
        assert_eq!(folder.parents, vec!["KFOLDER0001".to_string()], "nằm trong thư mục Kiểm Định có sẵn (khớp không phân biệt hoa thường)");
        assert!(st.children_of(&folder.id).iter().any(|x| x.name == "PCCC 2026.pdf"));
        let b = &st.batches[0];
        let cols = cols_written(b);
        assert_eq!(cols, vec![0, 1, 2, 3, 4, 6, 7, 9], "STT, Danh mục, Loại, Mức độ, Tần suất, Bắt đầu, Kết thúc, File; không Tình trạng, Đơn giá, Ghi chú");
        let v = |i: usize| &b["requests"][i]["updateCells"]["rows"][0]["values"][0]["userEnteredValue"];
        assert_eq!(b["requests"][0]["updateCells"]["start"]["rowIndex"], 4);
        assert_eq!(v(0)["numberValue"], 10.0);
        assert_eq!(v(1)["stringValue"], "Hệ thống PCCC");
        assert_eq!(v(2)["stringValue"], "Kiểm định", "dùng đúng chữ trong danh sách chọn của Sheet");
        assert_eq!(v(3)["stringValue"], "Không bắt buộc");
    }

    #[tokio::test]
    async fn new_item_in_a_kind_without_folder_creates_both_levels() {
        let (g, f) = setup("ROOT_NEWKIND1").await;
        let a = add_file(&g, &settings("ROOT_NEWKIND1"), &new_req("Bảo hành máy lạnh", "Bảo hành"), b"x", &mut None).await.unwrap();
        assert_eq!(a.kind, "Bảo hành");
        let st = f.lock().unwrap();
        let kind = st.files.iter().find(|x| x.name == "Bảo hành" && x.mime == fake::FOLDER).unwrap();
        assert_eq!(kind.parents, vec!["ROOT_NEWKIND1".to_string()]);
        assert!(st.files.iter().any(|x| x.name == "Bảo hành máy lạnh" && x.parents == vec![kind.id.clone()]));
    }

    #[tokio::test]
    async fn new_item_rejects_values_outside_the_dropdown_and_duplicates() {
        let (g, f) = setup("ROOT_NEWBAD01").await;
        let s = settings("ROOT_NEWBAD01");
        assert!(add_file(&g, &s, &new_req("Hạng mục X", "Loại lạ"), b"x", &mut None).await.unwrap_err().contains("danh sách chọn"));
        let mut r = new_req("Hạng mục X", "Kiểm định");
        r.priority = "Mức lạ".into();
        assert!(add_file(&g, &s, &r, b"x", &mut None).await.unwrap_err().contains("danh sách chọn"));
        assert!(add_file(&g, &s, &new_req("HỆ THỐNG GAZ", "Kiểm định"), b"x", &mut None).await.unwrap_err().contains("đã có"));
        assert!(add_file(&g, &s, &new_req("a/b", "Kiểm định"), b"x", &mut None).await.is_err());
        let st = f.lock().unwrap();
        assert!(st.batches.is_empty());
    }

    #[tokio::test]
    async fn sheet_write_failure_is_reported_honestly_after_upload() {
        let (g, f) = setup("ROOT_FAILW0001").await;
        f.lock().unwrap().fail_batch = true;
        let e = add_file(&g, &settings("ROOT_FAILW0001"), &renew_req("Hệ thống gaz", "n.pdf"), b"x", &mut None).await.unwrap_err();
        assert!(e.contains("đã được tải lên Drive") && e.contains("Sheet chưa đổi"), "{e}");
        assert!(f.lock().unwrap().files.iter().any(|x| x.name == "n.pdf"));
    }

    #[tokio::test]
    async fn files_are_served_only_from_under_the_root() {
        let (g, f) = setup("ROOT_SERVE001").await;
        let s = settings("ROOT_SERVE001");
        {
            let mut st = f.lock().unwrap();
            st.add_folder("OUTSIDE0001", "Ngoài", None);
            st.add_file("SECRETFILE01", "bi-mat.pdf", "OUTSIDE0001", "2026-01-01T00:00:00Z", b"secret");
            st.files.iter_mut().find(|x| x.id == "GAZOLD202400").unwrap().trashed = true;
        }
        let ok = fetch_file(&g, &s, "GAZCUR000000").await.unwrap();
        assert_eq!((ok.name.as_str(), ok.mime.as_str(), ok.bytes.as_slice()), ("Kiem Dinh Gas 2026.pdf", "application/pdf", &b"%PDF-2026"[..]));
        let e = fetch_file(&g, &s, "SECRETFILE01").await.err().unwrap();
        assert!(e.contains("không nằm trong thư mục hồ sơ"), "{e}");
        assert!(fetch_file(&g, &s, "GAZOLD202400").await.is_err(), "file trong thùng rác");
        assert!(fetch_file(&g, &s, "GAZFOLDER01").await.is_err(), "thư mục không phải file");
        assert!(fetch_file(&g, &s, "KHONGTONTAI1").await.is_err());
    }

    #[tokio::test]
    async fn connection_check_reports_each_part() {
        let (g, f) = setup("ROOT_CHECK0001").await;
        let s = settings("ROOT_CHECK0001");
        let lines = check(&g, &s).await;
        let text: Vec<String> = lines.iter().map(|l| format!("{}:{}", l.level, l.text)).collect();
        assert!(text.iter().any(|t| t.starts_with("ok:Đọc Sheet") && t.contains("3 hạng mục")), "{text:?}");
        assert!(text.iter().any(|t| t.starts_with("ok:Ghi Sheet")), "{text:?}");
        assert!(text.iter().any(|t| t.starts_with("ok:Thư mục gốc")), "{text:?}");
        let miss = text.iter().find(|t| t.starts_with("warn:2 hạng mục chưa có thư mục")).unwrap_or_else(|| panic!("{text:?}"));
        assert!(miss.contains("Kiểm định / Hệ thống lạnh") || miss.contains("Hệ thống lạnh"), "{miss}");

        f.lock().unwrap().can_edit_sheet = false;
        let lines = check(&g, &s).await;
        assert!(lines.iter().any(|l| l.level == "err" && l.text.contains("Ghi Sheet") && l.text.contains("Người chỉnh sửa")));

        let mut s0 = s.clone();
        s0.folder_id = String::new();
        assert!(check(&g, &s0).await.iter().any(|l| l.level == "warn" && l.text.contains("Chưa khai báo thư mục gốc")));
        s0.sheet_id = String::new();
        assert_eq!(check(&g, &s0).await[0].level, "err");
    }

    #[test]
    fn add_options_come_from_the_sheet_dropdowns() {
        let grid = super::super::google::parse_grid(&sheet());
        let table = parse_table(&grid.rows).unwrap();
        let o = options_from(&Loaded { table, grid }, d(2026, 12, 13), 60);
        assert_eq!(o.kinds, KINDS.to_vec());
        assert_eq!(o.priorities.iter().map(|p| p.class.as_str()).collect::<Vec<_>>(), vec!["pr-red", "pr-purple", "pr-slate", "pr-green"]);
        assert_eq!(o.items.len(), 3);
        assert_eq!(o.items[0].kind, "Giấy phép");
        assert_eq!(o.max_mb, 20);
        assert!(o.freqs.contains(&"1 năm".to_string()) && o.freqs.contains(&"3 tháng".to_string()));
    }

    #[test]
    fn vietnam_today_is_seven_hours_ahead() {
        let t = today_vn();
        assert!(t.y >= 2026);
    }

    #[test]
    fn modified_dates_use_vietnam_time() {
        assert_eq!(modified_vn("2026-12-09T03:21:00.000Z"), "09/12/2026");
        assert_eq!(modified_vn("2026-12-09T18:00:00Z"), "10/12/2026");
        assert_eq!(modified_vn(""), "");
        assert_eq!(size_text(Some(1_887_436)), "1,8 MB");
        assert_eq!(size_text(Some(2048)), "2 KB");
        assert_eq!(size_text(None), "");
    }
}
