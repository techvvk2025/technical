//! Đối chiếu hàng chờ với nội dung Sheet đang có, gửi lệnh ghi, đọc lại để kiểm rồi mới kết thúc việc.

use std::collections::HashMap;
use std::fmt;

use chrono::NaiveDate;
use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::google::{self, Bang, NoiDung};
use super::hang_cho::{self, Viec};
use super::logic::{self, cach_dien, giong, so_o, tach_van_tay, ten_truong, vung_doc, CachDien, SoO, VungDoc, O};
use super::{DU_LIEU_CHUNG, THIET_BI};
use crate::nang_luong::cot::{la_nang_luong, ten_o, theo_kind};
use crate::server::du_lieu_chung::ghi as dlc;
use crate::server::databases::{lookup, routing};
use crate::server::import::text::{clean, key};
use crate::server::ma_thiet_bi::{self, BangMa};
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheet_sync::parse::{frequency_from_label, map_columns, parse_maintenance, split_header, Kind, Mapping, MaintenanceRow};
use crate::server::sheets::SheetError;

#[derive(Debug)]
pub enum LoiGhi {
    /// Câu báo cho Admin (chưa ghi gì, hoặc chưa biết đã ghi chưa: lần sau tự đối chiếu lại).
    Dung(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for LoiGhi {
    fn from(e: sqlx::Error) -> Self {
        LoiGhi::Db(e)
    }
}

impl fmt::Display for LoiGhi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiGhi::Dung(m) => write!(f, "{m}"),
            LoiGhi::Db(e) => write!(f, "Lỗi database: {e}"),
        }
    }
}

/// Kết quả một lần Admin duyệt.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct KetQua {
    pub da_ghi: usize,
    pub xung_dot: usize,
    /// Câu lý do của từng dòng không ghi được.
    pub loi: Vec<String>,
}

pub const KHONG_KHOP: &str = "Đã gửi lệnh ghi nhưng đọc lại Sheet không khớp. Hãy mở Sheet kiểm tra rồi chọn giữ bản nào.";

/// Nội dung Sheet đã ghép cột.
struct DaDoc<'a> {
    ma: &'a BangMa,
    nd: NoiDung,
    cot: Mapping,
    vung: VungDoc,
    /// Chỉ số (trong vùng đọc) của hàng tiêu đề.
    tieu_de: usize,
}

impl<'a> DaDoc<'a> {
    fn moi(nd: NoiDung, src: &SheetSourceRow, kind: Kind, ma: &'a BangMa) -> Result<Self, String> {
        let vung = vung_doc(&src.sheet_range)
            .ok_or_else(|| format!("Vùng đọc \"{}\" là vùng đặt tên, app không biết ghi vào ô nào. Hãy đổi thành dạng Tên tab!A:Z.", src.sheet_range))?;
        let (header, _) = split_header(&nd.chu, src.header_row)?;
        let cot = map_columns(kind, header)?;
        Ok(Self { ma, cot, vung, tieu_de: src.header_row as usize - 1, nd })
    }

    fn o(&self, dong: usize, cot: usize) -> String {
        self.nd.chu.get(dong).and_then(|r| r.get(cot)).map(|s| clean(s)).unwrap_or_default()
    }

    fn cong_thuc(&self, dong: usize, cot: usize) -> &str {
        self.nd.cong_thuc.get(dong).and_then(|r| r.get(cot)).map_or("", String::as_str)
    }

    /// Dòng dữ liệu cuối (tính theo các cột app đọc); chưa có dữ liệu thì là hàng tiêu đề.
    fn dong_cuoi(&self) -> usize {
        let cot: Vec<usize> = self.cot.matches.iter().filter_map(|m| m.found.as_ref().map(|f| f.0)).collect();
        (self.tieu_de + 1..self.nd.chu.len()).rev().find(|&d| cot.iter().any(|&c| !self.o(d, c).is_empty())).unwrap_or(self.tieu_de)
    }

    fn cach_dien(&self, cot: usize, cuoi: usize) -> CachDien {
        cach_dien(&(self.tieu_de..=cuoi).map(|d| self.cong_thuc(d, cot)).collect::<Vec<_>>())
    }

    /// Các dòng của một thiết bị, kể cả dòng còn ghi ID cũ.
    fn dong_cua(&self, ma: &str) -> Vec<usize> {
        let Some(c) = self.cot.idx("code") else { return vec![] };
        (self.tieu_de + 1..self.nd.chu.len()).filter(|&d| self.ma.cung(&self.o(d, c), ma)).collect()
    }
}

/// Các ô còn ghi ID khác với ID mới của thiết bị.
fn o_ma(d: &DaDoc<'_>, v: &Viec) -> Vec<(usize, usize)> {
    let Some(c) = d.cot.idx("code") else { return vec![] };
    d.dong_cua(&v.ma).into_iter().filter(|&dong| !giong("code", &d.o(dong, c), &v.moi)).map(|dong| (dong, c)).collect()
}

/// Dòng lịch sử bảo trì đang có trên Sheet (chỉ số dòng trong vùng đọc).
fn lich_su(d: &DaDoc<'_>, src: &SheetSourceRow) -> Result<Vec<(usize, MaintenanceRow)>, String> {
    Ok(parse_maintenance(&d.nd.chu, src.header_row, d.ma)?.rows.into_iter().map(|r| (r.line - 1, r)).collect())
}

fn so_ban(ls: &[(usize, MaintenanceRow)], bam: &str) -> usize {
    ls.iter().filter(|(_, r)| tach_van_tay(&r.fingerprint).is_some_and(|(b, _)| b == bam)).count()
}

/// Phần của một lần bảo trì không nằm trong dấu vân tay: để biết Sheet có bị sửa sau khi app đọc không.
fn nguoi_ghi_chu(by: &str, helper: &str, note: &str) -> String {
    [("Người thực hiện", by), ("Người hỗ trợ", helper), ("Ghi chú", note)]
        .iter()
        .filter(|(_, v)| !clean(v).is_empty())
        .map(|(t, v)| format!("{t}: {}", clean(v)))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Việc của một dòng Sheet sẽ được gửi đi trong lô này.
enum Gui {
    O { dong: usize, cot: usize, o: O },
    /// Đổi ID: mọi ô còn ghi ID cũ.
    Ma(Vec<(usize, usize)>),
    Them(Vec<(&'static str, O)>),
    Xoa { dong: usize },
}

/// Kết luận cho một việc sau khi so với Sheet.
enum KetLuan {
    Gui(Gui),
    /// Sheet đã đúng như ý muốn.
    DaCo,
    XungDot(String),
    Loi(String),
    /// Không còn gì để ghi (thiết bị đã ẩn, lần bảo trì đã xóa).
    Bo,
}

async fn doc<'a>(src: &SheetSourceRow, bang: &impl Bang, kind: Kind, ma: &'a BangMa) -> Result<DaDoc<'a>, String> {
    let nd = bang.doc().await.map_err(|e| google::cau_loi(&e, src))?;
    DaDoc::moi(nd, src, kind, ma)
}

/// Lượt tự chạy: ghi các dòng mới đang chờ; dòng chờ duyệt thì chỉ tìm xung đột (hoặc nhận ra Sheet đã có sẵn).
pub async fn tu_chay(pool: &PgPool, src: &SheetSourceRow, bang: &impl Bang) -> Result<(), sqlx::Error> {
    let viec = hang_cho::cua_nguon(pool, src).await?;
    match chay(pool, src, bang, viec, None).await {
        Ok(_) => Ok(()),
        Err(LoiGhi::Dung(m)) => hang_cho::ghi_loi_cho_ghi(pool, src, &m).await,
        Err(LoiGhi::Db(e)) => Err(e),
    }
}

/// Admin duyệt các dòng của một nguồn. Dòng đang xung đột mà có trong `viec` nghĩa là Admin chọn "Giữ bản app".
pub async fn duyet(pool: &PgPool, src: &SheetSourceRow, bang: &impl Bang, viec: Vec<Viec>, admin: Uuid) -> Result<KetQua, LoiGhi> {
    chay(pool, src, bang, viec, Some(admin)).await
}

async fn chay(pool: &PgPool, src: &SheetSourceRow, bang: &impl Bang, mut viec: Vec<Viec>, admin: Option<Uuid>) -> Result<KetQua, LoiGhi> {
    if src.kind == DU_LIEU_CHUNG {
        return dlc::chay(pool, src, bang, viec, admin).await;
    }
    let mut kq = KetQua::default();
    if viec.is_empty() {
        return Ok(kq);
    }
    if ma_thiet_bi::dang_do(pool).await? {
        return Err(LoiGhi::Dung(ma_thiet_bi::DANG_DOI.into()));
    }
    let ma = BangMa::doc(pool).await?;
    let kind = if src.kind == THIET_BI { Kind::Equipment } else { Kind::MaintenanceLog };
    // Các bản giống hệt nhau: xử lý từ bản cuối lên để số thứ tự của bản trước không bị lệch
    viec.sort_by_key(|v| std::cmp::Reverse(tach_van_tay(&v.khoa).map_or(0, |(_, n)| n)));
    // Ghi trên Sheet xong phải ghi được cả trong app: nhóm đang chuyển dữ liệu thì dừng trước khi đụng tới Sheet
    if admin.is_some() {
        let nhom = if kind == Kind::Equipment { lookup::THIET_BI } else { lookup::BAO_TRI };
        drop(routing::writer_with(nhom, pool).map_err(LoiGhi::Dung)?);
    }
    let d = doc(src, bang, kind, &ma).await.map_err(LoiGhi::Dung)?;
    let ls = if kind == Kind::MaintenanceLog { lich_su(&d, src).map_err(LoiGhi::Dung)? } else { vec![] };

    let mut gui: Vec<(Viec, Gui)> = Vec::new();
    for v in viec {
        let kl = match v.viec.as_str() {
            "THEM" => xet_them(pool, &d, &ls, &v).await?,
            "SUA" if logic::la_ma(&v.khoa) => xet_ma(&d, &v),
            "SUA" => xet_sua(&d, &v),
            _ => xet_xoa(&ls, &v),
        };
        match kl {
            // Chưa ai duyệt: để nguyên, bỏ câu lỗi cũ
            KetLuan::Gui(_) if admin.is_none() && v.viec != "THEM" => hang_cho::dat_loi(pool, v.id, "").await?,
            KetLuan::Gui(g) => gui.push((v, g)),
            KetLuan::DaCo => {
                ket_thuc(pool, &v, &ls, admin).await?;
                kq.da_ghi += 1;
            }
            KetLuan::XungDot(tren_sheet) => {
                hang_cho::xung_dot(pool, v.id, &tren_sheet, "").await?;
                kq.xung_dot += 1;
            }
            KetLuan::Loi(m) => {
                hang_cho::dat_loi(pool, v.id, &m).await?;
                kq.loi.push(format!("{}: {m}", v.ma));
            }
            KetLuan::Bo => hang_cho::tu_xong(pool, &v, "BO").await?,
        }
    }
    if gui.is_empty() {
        return Ok(kq);
    }

    let loi_google = |e: SheetError| LoiGhi::Dung(google::cau_loi(&e, src));
    let (gid, so_dong_tab) =
        bang.tab().await.map_err(loi_google)?.ok_or_else(|| LoiGhi::Dung(format!("Không tìm thấy tab của vùng đọc {}.", src.sheet_range)))?;
    for (v, g) in &gui {
        if let (Gui::Xoa { .. }, Some((bam, _))) = (g, tach_van_tay(&v.khoa)) {
            hang_cho::dat_so_ban(pool, v.id, so_ban(&ls, bam)).await?;
        }
    }
    let lenh = lap_lenh(&d, gid, so_dong_tab, &gui).map_err(LoiGhi::Dung)?;
    bang.gui(lenh).await.map_err(loi_google)?;

    // Ghi xong đọc lại để kiểm. Đọc lại lỗi thì chưa kết luận: việc vẫn chờ, lần sau tự đối chiếu với Sheet.
    let moi = doc(src, bang, kind, &ma).await.map_err(|m| LoiGhi::Dung(format!("Đã gửi lệnh ghi nhưng chưa đọc lại được Sheet để kiểm: {m}")))?;
    let ls_moi = if kind == Kind::MaintenanceLog { lich_su(&moi, src).map_err(LoiGhi::Dung)? } else { vec![] };
    let mut da_xoa: HashMap<&str, usize> = HashMap::new();
    for (v, g) in &gui {
        if let (Gui::Xoa { .. }, Some((bam, _))) = (g, tach_van_tay(&v.khoa)) {
            *da_xoa.entry(bam).or_default() += 1;
        }
    }
    let mut ket: Vec<(&Viec, bool)> = Vec::new();
    for (v, g) in &gui {
        let khop = match g {
            Gui::O { cot, .. } => matches!(moi.dong_cua(&v.ma)[..], [dong] if giong(&v.khoa, &moi.o(dong, *cot), &v.moi)),
            Gui::Ma(_) => o_ma(&moi, v).is_empty(),
            Gui::Them(_) if kind == Kind::Equipment => moi.dong_cua(&v.ma).len() == 1,
            Gui::Them(_) => ls_moi.iter().any(|(_, r)| r.fingerprint == v.khoa),
            Gui::Xoa { .. } => tach_van_tay(&v.khoa).is_some_and(|(bam, _)| so_ban(&ls_moi, bam) + da_xoa[bam] == so_ban(&ls, bam)),
        };
        ket.push((v, khop));
    }
    for (v, khop) in ket {
        if khop {
            ket_thuc(pool, v, &ls, admin).await?;
            kq.da_ghi += 1;
        } else {
            hang_cho::xung_dot(pool, v.id, &v.tren_sheet, KHONG_KHOP).await?;
            kq.xung_dot += 1;
        }
    }
    Ok(kq)
}

/// Đổi ID đã được đồng ý ở app: chỉ thay các ô đang ghi ID khác của đúng thiết bị này, nên không có xung đột.
fn xet_ma(d: &DaDoc<'_>, v: &Viec) -> KetLuan {
    if d.dong_cua(&v.ma).is_empty() {
        return KetLuan::Bo; // thiết bị không có trong Sheet này
    }
    let o = o_ma(d, v);
    if o.is_empty() {
        KetLuan::DaCo
    } else if o.iter().any(|&(dong, cot)| !d.cong_thuc(dong, cot).is_empty()) {
        KetLuan::Loi("ô ID trên Sheet là công thức, app không ghi đè".into())
    } else {
        KetLuan::Gui(Gui::Ma(o))
    }
}

fn xet_sua(d: &DaDoc<'_>, v: &Viec) -> KetLuan {
    let dong = match d.dong_cua(&v.ma)[..] {
        [dong] => dong,
        [] => return KetLuan::Loi("không thấy ID này trên Sheet".into()),
        _ => return KetLuan::Loi("Sheet có nhiều dòng trùng ID này, hãy sửa trên Sheet trước".into()),
    };
    let ten = ten_truong(&v.khoa);
    let Some(cot) = d.cot.idx(&v.khoa) else { return KetLuan::Loi(format!("Sheet không có cột của trường {ten}")) };
    let sheet = d.o(dong, cot);
    let ghi = || {
        if d.cong_thuc(dong, cot).is_empty() {
            KetLuan::Gui(Gui::O { dong, cot, o: O::Chu(v.moi.clone()) })
        } else {
            KetLuan::Loi(format!("ô {ten} trên Sheet là công thức, app không ghi đè"))
        }
    };
    match so_o(&v.khoa, &v.cu, &v.moi, &sheet) {
        SoO::DaCo => KetLuan::DaCo,
        SoO::GhiDuoc => ghi(),
        // "Giữ bản app" chỉ áp cho đúng giá trị Admin đã nhìn thấy; Sheet lại đổi tiếp thì hỏi lại
        SoO::XungDot if v.trang_thai == "XUNG_DOT" && giong(&v.khoa, &v.tren_sheet, &sheet) => ghi(),
        SoO::XungDot => KetLuan::XungDot(sheet),
    }
}

fn xet_xoa(ls: &[(usize, MaintenanceRow)], v: &Viec) -> KetLuan {
    let Some((bam, _)) = tach_van_tay(&v.khoa) else { return KetLuan::Loi("không nhận ra dòng này trên Sheet".into()) };
    if v.so_ban.is_some_and(|n| so_ban(ls, bam) < n as usize) {
        return KetLuan::DaCo; // lần trước đã xóa xong trên Sheet nhưng chưa kịp ghi nhận
    }
    // Không còn trên Sheet (đã xóa, hoặc đã sửa ngày / nội dung thành dòng khác): không có gì để xóa
    let Some((dong, r)) = ls.iter().find(|(_, r)| r.fingerprint == v.khoa) else { return KetLuan::DaCo };
    let t = |o: &Option<String>| o.clone().unwrap_or_default();
    let sheet = nguoi_ghi_chu(&t(&r.performed_by), &t(&r.helper), &t(&r.note));
    let chu = |k: &str| v.du_lieu.as_ref().and_then(|d| d[k].as_str()).unwrap_or_default();
    let app = nguoi_ghi_chu(chu("performed_by"), chu("helper"), chu("note"));
    let da_xem = v.trang_thai == "XUNG_DOT" && key(&v.tren_sheet) == key(&sheet);
    if key(&app) != key(&sheet) && !da_xem {
        return KetLuan::XungDot(sheet);
    }
    KetLuan::Gui(Gui::Xoa { dong: *dong })
}

async fn xet_them(pool: &PgPool, d: &DaDoc<'_>, ls: &[(usize, MaintenanceRow)], v: &Viec) -> Result<KetLuan, sqlx::Error> {
    let chu = |s: Option<String>| O::Chu(s.unwrap_or_default());
    type Dong = (String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>);
    // (các ô, các trường bắt buộc phải là ô chữ để lần đọc sau nhận ra đúng dòng này)
    let (o, khoa): (Vec<(&'static str, O)>, &[&str]) = if v.kind == THIET_BI {
        if !d.dong_cua(&v.ma).is_empty() {
            return Ok(KetLuan::DaCo);
        }
        let tb: Option<Dong> = sqlx::query_as(
            "SELECT e.name, g.name, e.type_label, e.location, e.model_code, e.frequency_label \
             FROM equipment e JOIN equipment_groups g ON g.id = e.group_id WHERE upper(e.code) = upper($1) AND e.deleted_at IS NULL",
        )
        .bind(&v.ma)
        .fetch_optional(&routing::pool_or(lookup::THIET_BI, pool))
        .await?;
        let Some((ten, nhom, loai, vi_tri, model, tan_suat)) = tb else { return Ok(KetLuan::Bo) };
        let o = vec![
            ("code", O::Chu(v.ma.clone())),
            ("name", O::Chu(ten)),
            ("group", chu(nhom)),
            ("type_label", chu(loai)),
            ("location", chu(vi_tri)),
            ("model_code", chu(model)),
            ("frequency", chu(tan_suat)),
        ];
        (o, &["code", "name", "group"])
    } else {
        if ls.iter().any(|(_, r)| r.fingerprint == v.khoa) {
            return Ok(KetLuan::DaCo);
        }
        type Lan = (NaiveDate, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>);
        let kho = routing::pool_or(lookup::BAO_TRI, pool);
        let lan: Option<Lan> = sqlx::query_as("SELECT performed_on, form, content, performed_by, helper, note FROM maintenance_log_entries WHERE fingerprint = $1")
            .bind(&v.khoa)
            .fetch_optional(&kho)
            .await?;
        let Some((ngay, form, content, by, helper, note)) = lan else { return Ok(KetLuan::Bo) };
        type Tb = (Option<String>, Option<String>, Option<String>, Option<String>);
        let tb: Option<Tb> = sqlx::query_as("SELECT name, group_name, type_label, location FROM equipment_lookup WHERE upper(code) = upper($1) AND deleted_at IS NULL")
            .bind(&v.ma)
            .fetch_optional(&kho)
            .await?;
        let (ten, nhom, loai, vi_tri) = tb.unwrap_or_default();
        let o = vec![
            ("date", O::Ngay(ngay)),
            ("code", O::Chu(v.ma.clone())),
            ("group", chu(nhom)),
            ("type_label", chu(loai)),
            ("name", chu(ten)),
            ("location", chu(vi_tri)),
            ("form", chu(form)),
            ("content", chu(content)),
            ("performed_by", chu(by)),
            ("helper", chu(helper)),
            ("note", chu(note)),
        ];
        (o, &["date", "code", "form", "content"])
    };
    let cuoi = d.dong_cuoi();
    for (truong, gia_tri) in &o {
        let trong = matches!(gia_tri, O::Chu(s) if s.is_empty());
        if !khoa.contains(truong) || trong {
            continue;
        }
        match d.cot.idx(truong) {
            None => return Ok(KetLuan::Loi(format!("Sheet không có cột {}", ten_cot(d, truong)))),
            Some(c) if d.cach_dien(c, cuoi) != CachDien::GiaTri => {
                return Ok(KetLuan::Loi(format!("cột {} trên Sheet là công thức, app không tự thêm dòng", ten_cot(d, truong))))
            }
            Some(_) => {}
        }
    }
    Ok(KetLuan::Gui(Gui::Them(o)))
}

fn ten_cot(d: &DaDoc<'_>, truong: &str) -> &'static str {
    d.cot.matches.iter().find(|m| m.field == truong).map_or("", |m| m.expected)
}

/// Thứ tự trong lô: sửa ô, thêm dòng ở cuối, rồi xóa dòng từ dưới lên, nên lệnh trước không làm lệch dòng của lệnh sau.
fn lap_lenh(d: &DaDoc<'_>, gid: i64, so_dong_tab: usize, gui: &[(Viec, Gui)]) -> Result<Vec<Value>, String> {
    let (goc, goc_cot) = (d.vung.dong, d.vung.cot);
    let mut lenh = Vec::new();
    let mut xoa = Vec::new();
    let cuoi = d.dong_cuoi();
    let mut dong_moi = cuoi;
    for (v, g) in gui {
        match g {
            Gui::O { dong, cot, o } => lenh.push(logic::lenh_o(gid, goc + dong, goc_cot + cot, o)),
            Gui::Ma(ds) => lenh.extend(ds.iter().map(|(dong, cot)| logic::lenh_o(gid, goc + dong, goc_cot + cot, &O::Chu(v.moi.clone())))),
            Gui::Xoa { dong } => xoa.push(goc + dong),
            Gui::Them(_) => {}
        }
    }
    for (_, g) in gui {
        let Gui::Them(o) = g else { continue };
        dong_moi += 1;
        let den = goc + dong_moi;
        if d.vung.dong_cuoi.is_some_and(|c| den > c) {
            return Err("Vùng đọc của nguồn đã hết dòng trống. Hãy mở rộng vùng đọc (ví dụ A:Z) ở phần Sửa nguồn.".into());
        }
        lenh.push(logic::lenh_them_dong(gid, den, so_dong_tab + dong_moi - cuoi - 1, cuoi > d.tieu_de));
        for (truong, gia_tri) in o {
            let Some(cot) = d.cot.idx(truong) else { continue };
            match d.cach_dien(cot, cuoi) {
                CachDien::ChepCongThuc => lenh.push(logic::lenh_chep_cong_thuc(gid, goc + cuoi, den, goc_cot + cot)),
                CachDien::GiaTri if !matches!(gia_tri, O::Chu(s) if s.is_empty()) => lenh.push(logic::lenh_o(gid, den, goc_cot + cot, gia_tri)),
                _ => {}
            }
        }
    }
    xoa.sort_unstable();
    xoa.dedup();
    lenh.extend(xoa.into_iter().rev().map(|dong| logic::lenh_xoa_dong(gid, dong)));
    Ok(lenh)
}

/// Sheet đã đúng: làm phần còn lại trong app rồi kết thúc việc.
async fn ket_thuc(pool: &PgPool, v: &Viec, ls: &[(usize, MaintenanceRow)], admin: Option<Uuid>) -> Result<(), LoiGhi> {
    match v.viec.as_str() {
        // Lượt đồng bộ trong lúc chờ duyệt có thể đã đưa giá trị cũ của Sheet về app
        "SUA" => dat_truong(pool, &v.ma, &v.khoa, &v.moi, None).await?,
        "XOA" => {
            // Máy tự thấy dòng không còn trên Sheet: app cũng đã xóa lúc người dùng bấm, không đụng thêm
            if let Some((bam, k)) = tach_van_tay(&v.khoa) {
                let n = so_ban(ls, bam).max(v.so_ban.unwrap_or(0) as usize) as u32;
                xoa_trong_app(pool, bam, k, n).await?;
                xong(pool, v, admin).await?;
                hang_cho::lui_so_ban(pool, bam, k, n).await?;
                return Ok(());
            }
        }
        _ => {}
    }
    xong(pool, v, admin).await
}

async fn xong(pool: &PgPool, v: &Viec, admin: Option<Uuid>) -> Result<(), LoiGhi> {
    match admin {
        Some(a) => hang_cho::xong(pool, v, "DA_GHI", a).await?,
        None => hang_cho::tu_xong(pool, v, "DA_GHI").await?,
    }
    Ok(())
}

/// Xóa bản thứ `k` trong app; các bản giống hệt phía sau lùi một số cho khớp với Sheet (Sheet còn `n - 1` dòng).
async fn xoa_trong_app(pool: &PgPool, bam: &str, k: u32, n: u32) -> Result<(), LoiGhi> {
    let w = routing::writer_with(lookup::BAO_TRI, pool).map_err(LoiGhi::Dung)?;
    let mut tx = w.pool.begin().await?;
    sqlx::query("DELETE FROM maintenance_log_entries WHERE fingerprint = $1").bind(format!("{bam}#{k}")).execute(&mut *tx).await?;
    for j in k + 1..=n {
        sqlx::query("UPDATE maintenance_log_entries SET fingerprint = $2 WHERE fingerprint = $1")
            .bind(format!("{bam}#{j}"))
            .bind(format!("{bam}#{}", j - 1))
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Đặt một trường của thiết bị trong app. `chi_khi` = chỉ đổi khi app đang giữ đúng giá trị này.
async fn dat_truong(pool: &PgPool, ma: &str, khoa: &str, gia_tri: &str, chi_khi: Option<&str>) -> Result<(), LoiGhi> {
    let w = routing::writer_with(lookup::THIET_BI, pool).map_err(LoiGhi::Dung)?;
    type Dong = (Uuid, String, String, Option<String>, Option<String>, Option<String>, String);
    let tb: Option<Dong> = sqlx::query_as(
        "SELECT e.id, e.name, g.name, e.type_label, e.location, e.model_code, e.frequency_label \
         FROM equipment e JOIN equipment_groups g ON g.id = e.group_id WHERE upper(e.code) = upper($1) AND e.deleted_at IS NULL",
    )
    .bind(ma)
    .fetch_optional(&w.pool)
    .await?;
    let Some((id, ten, nhom, loai, vi_tri, model, tan_suat)) = tb else { return Ok(()) };
    let dang_co = match khoa {
        "name" => ten,
        "group" => nhom,
        "type_label" => loai.unwrap_or_default(),
        "location" => vi_tri.unwrap_or_default(),
        "model_code" => model.unwrap_or_default(),
        "frequency" => tan_suat,
        _ => return Ok(()),
    };
    if giong(khoa, &dang_co, gia_tri) || chi_khi.is_some_and(|c| !giong(khoa, &dang_co, c)) {
        return Ok(());
    }
    let gia_tri = clean(gia_tri);
    let so = match khoa {
        "name" if !gia_tri.is_empty() => {
            sqlx::query("UPDATE equipment SET name = $2 WHERE id = $1").bind(id).bind(&gia_tri).execute(&w.pool).await?.rows_affected()
        }
        "group" => {
            let ds: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM equipment_groups").fetch_all(&w.pool).await?;
            match ds.iter().find(|g| key(&g.1) == key(&gia_tri)) {
                Some(g) => sqlx::query("UPDATE equipment SET group_id = $2 WHERE id = $1").bind(id).bind(g.0).execute(&w.pool).await?.rows_affected(),
                None => 0, // nhóm lạ: lượt đồng bộ sẽ tạo nhóm rồi gán
            }
        }
        "frequency" => match frequency_from_label(&gia_tri) {
            Some((nhan, thang)) => sqlx::query("UPDATE equipment SET frequency_label = $2, frequency_months = $3 WHERE id = $1")
                .bind(id)
                .bind(nhan)
                .bind(thang)
                .execute(&w.pool)
                .await?
                .rows_affected(),
            None => 0,
        },
        "type_label" | "location" | "model_code" => {
            // `khoa` là một trong ba tên cột cố định ở trên, không phải chữ người dùng nhập
            sqlx::query(&format!("UPDATE equipment SET {khoa} = NULLIF($2, '') WHERE id = $1")).bind(id).bind(&gia_tri).execute(&w.pool).await?.rows_affected()
        }
        _ => 0,
    };
    drop(w);
    if so > 0 {
        lookup::after_equipment_write(pool).await;
    }
    Ok(())
}

/// "Bỏ thay đổi" (hoặc "Giữ bản Sheet" khi xung đột): Sheet để nguyên, app quay về nội dung của Sheet.
pub async fn bo(pool: &PgPool, v: &Viec, admin: Uuid) -> Result<(), LoiGhi> {
    if v.kind == DU_LIEU_CHUNG {
        return dlc::bo(pool, v, admin).await;
    }
    match v.viec.as_str() {
        // Năng Lượng chỉ đổi số trong app sau khi Sheet đã đổi, nên không có gì phải trả lại
        _ if la_nang_luong(&v.kind) => {}
        "SUA" => {
            let ve = if v.trang_thai == "XUNG_DOT" { &v.tren_sheet } else { &v.cu };
            dat_truong(pool, &v.ma, &v.khoa, ve, Some(&v.moi)).await?;
        }
        "XOA" => tra_lai(pool, v).await?,
        _ => {}
    }
    hang_cho::xong(pool, v, "BO", admin).await?;
    Ok(())
}

/// Trả lại lần bảo trì đã xóa trong app (lượt đồng bộ có thể đã đọc lại từ Sheet trước đó).
async fn tra_lai(pool: &PgPool, v: &Viec) -> Result<(), LoiGhi> {
    let Some(d) = &v.du_lieu else { return Ok(()) };
    let w = routing::writer_with(lookup::BAO_TRI, pool).map_err(LoiGhi::Dung)?;
    sqlx::query(
        "INSERT INTO maintenance_log_entries (id, equipment_code, performed_on, sheet_group, sheet_type, sheet_name, sheet_location, form, content, \
             image_ref, performed_by, helper, note, fingerprint, source_id, origin, created_by, created_at) \
         SELECT id, equipment_code, performed_on, sheet_group, sheet_type, sheet_name, sheet_location, form, content, \
             image_ref, performed_by, helper, note, $2, source_id, origin, created_by, created_at \
         FROM jsonb_populate_record(NULL::maintenance_log_entries, $1) ON CONFLICT DO NOTHING",
    )
    .bind(d)
    .bind(&v.khoa)
    .execute(&w.pool)
    .await?;
    Ok(())
}

/// Câu tả một việc, cho nhật ký thay đổi.
pub fn tom_tat(v: &Viec) -> String {
    if v.kind == DU_LIEU_CHUNG {
        return dlc::tom_tat(v);
    }
    if let Some(f) = theo_kind(&v.kind) {
        let ngay = ngay_hien(&v.ma);
        return match v.viec.as_str() {
            "SUA" => format!("{} {ngay} {}: {} → {}", f.ten, ten_o(&v.kind, &v.khoa), trong(&v.cu), trong(&v.moi)),
            _ => format!("{} {ngay}: {}", f.ten, v.moi),
        };
    }
    match v.viec.as_str() {
        "SUA" => format!("{} {}: {} → {}", v.ma, ten_truong(&v.khoa), trong(&v.cu), trong(&v.moi)),
        "XOA" => format!("{} xóa lần bảo trì {}", v.ma, v.cu),
        _ => format!("{} dòng mới", v.ma),
    }
}

/// "2026-12-24" → "24/12/2026"
pub fn ngay_hien(ma: &str) -> String {
    ma.parse::<NaiveDate>().map_or_else(|_| ma.to_string(), |d| d.format("%d/%m/%Y").to_string())
}

fn trong(s: &str) -> &str {
    if s.is_empty() {
        "(trống)"
    } else {
        s
    }
}

/// Nhật ký thay đổi của một lần duyệt / bỏ.
pub async fn nhat_ky(pool: &PgPool, admin: Uuid, viec: &str, ds: &[Viec]) -> Result<(), sqlx::Error> {
    if ds.is_empty() {
        return Ok(());
    }
    let ke: Vec<String> = ds.iter().take(5).map(tom_tat).collect();
    let them = if ds.len() > 5 { format!(" và {} dòng khác", ds.len() - 5) } else { String::new() };
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) VALUES ($1, 'sheet_source', $2, 'UPDATE', $3, $4)",
    )
    .bind(admin)
    .bind(ds[0].source_id)
    .bind(format!("{viec}: {}{them}", ke.join("; ")))
    .bind(json!({ "dong": ds.iter().map(tom_tat).collect::<Vec<_>>() }))
    .execute(pool)
    .await?;
    Ok(())
}
