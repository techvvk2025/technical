//! Ghi số liệu nhập trong app lên Google Sheet của Năng Lượng. Cùng luật và cùng hàng chờ với Bảo trì (`ghi_sheet`): đọc lại Sheet
//! ngay trước khi ghi, chỉ ghi ô gõ tay (Ngày, các ô của `FileNangLuong::o_nhap`, User nhập), Sheet đã khác thì báo xung đột,
//! ghi xong đọc lại để kiểm. Tổng, tiền do công thức của Sheet tính: dòng mới được chép công thức của dòng trên, app không tự tính.
//! Ghi xong thì lưu luôn bản vừa đọc lại vào app, nên số trong app là số của Sheet.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;
use serde_json::Value;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::doc_sheet::{bang_chu, chu, doc_ngay, doc_so, O as OSo};
use super::dong_bo::chay_du_lieu;
use crate::nang_luong::cot::{theo_kind, FileNangLuong, ONhap, So, COT_NGAY, COT_NGUOI_NHAP};
use crate::nang_luong::logic::viet_so;
use crate::server::ghi_sheet::ghi::{ngay_hien, KetQua, LoiGhi, KHONG_KHOP};
use crate::server::ghi_sheet::google::{self, Bang, SheetThat};
use crate::server::ghi_sheet::hang_cho::{self, Viec};
use crate::server::ghi_sheet::logic::{self, cach_dien, vung_doc, CachDien, VungDoc, O};
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheet_sync::parse::norm_header;
use crate::server::sync_schedule::system_actor;

/// Giá trị các ô nhập theo khóa; số viết dạng máy ("3379.5"), rỗng = để trống.
pub type Nhap = BTreeMap<String, String>;

/// Nối vào hàng chờ ghi Sheet (`ghi_sheet::noi_nang_luong`).
pub fn ghi_sheet<'a>(pool: &'a PgPool, src: &'a SheetSourceRow, viec: Vec<Viec>, admin: Option<Uuid>) -> Pin<Box<dyn Future<Output = Result<KetQua, LoiGhi>> + Send + 'a>> {
    Box::pin(async move {
        let bang = SheetThat::mo(src).await.map_err(|e| LoiGhi::Dung(google::cau_loi(&e, src)))?;
        chay(pool, src, &bang, viec, admin).await
    })
}

/// "Chỉ số mới: 3.379 · Sự kiện: Tiệc cưới"
pub fn mo_ta(f: &FileNangLuong, n: &Nhap) -> String {
    f.o_nhap()
        .iter()
        .filter_map(|o| n.get(&o.khoa).filter(|v| !v.is_empty()).map(|v| format!("{}: {}", o.ten, hien(o, v))))
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn hien(o: &ONhap, v: &str) -> String {
    match (o.so, v.parse::<f64>()) {
        _ if v.is_empty() => "(trống)".into(),
        (Some(_), Ok(x)) => viet_so(x, So::Luong),
        _ => v.to_string(),
    }
}

struct DaDoc {
    f: &'static FileNangLuong,
    o: Vec<Vec<Value>>,
    cong_thuc: Vec<Vec<String>>,
    vung: VungDoc,
    tieu_de: usize,
    ten: Vec<String>,
    ngay: usize,
    nguoi: usize,
}

impl DaDoc {
    async fn doc(f: &'static FileNangLuong, src: &SheetSourceRow, bang: &impl Bang) -> Result<Self, String> {
        let (goc, nd) = tokio::try_join!(bang.doc_goc(), bang.doc()).map_err(|e| google::cau_loi(&e, src))?;
        let vung = vung_doc(&src.sheet_range).ok_or_else(|| format!("Không rõ vị trí vùng đọc \"{}\". Bấm Sửa nguồn để chọn lại tab.", src.sheet_range))?;
        let tieu_de = src.header_row.max(1) as usize - 1;
        let ten: Vec<String> = bang_chu(&goc[..goc.len().min(tieu_de + 1)]).pop().unwrap_or_default().iter().map(|h| norm_header(h)).collect();
        let tim = |t: &str| ten.iter().position(|h| *h == norm_header(t));
        if let Some((thieu, _)) = f.cot_sheet().iter().find(|(t, _)| tim(t).is_none()) {
            return Err(format!("Không thấy cột {thieu} trên Sheet."));
        }
        let (ngay, nguoi) = (tim(COT_NGAY).unwrap_or_default(), tim(COT_NGUOI_NHAP).unwrap_or_default());
        Ok(Self { f, o: goc, cong_thuc: nd.cong_thuc, vung, tieu_de, ten, ngay, nguoi })
    }

    /// Vị trí một cột đã khai (đã kiểm đủ cột lúc đọc).
    fn cot(&self, sheet: &str) -> usize {
        self.ten.iter().position(|h| *h == norm_header(sheet)).unwrap_or_default()
    }

    fn v(&self, dong: usize, cot: usize) -> Option<&Value> {
        self.o.get(dong).and_then(|r| r.get(cot))
    }

    fn ct(&self, dong: usize, cot: usize) -> &str {
        self.cong_thuc.get(dong).and_then(|r| r.get(cot)).map_or("", String::as_str)
    }

    fn trong(&self, dong: usize, cot: usize) -> bool {
        chu(self.v(dong, cot)).is_empty() && self.ct(dong, cot).is_empty()
    }

    /// Giá trị một ô nhập, viết cùng kiểu với `Nhap`.
    fn gia_tri(&self, dong: usize, o: &ONhap) -> String {
        let v = self.v(dong, self.cot(o.sheet));
        match (o.so, doc_so(v)) {
            (Some(_), OSo::So(x) | OSo::Doan(x)) => x.to_string(),
            (Some(_), OSo::Trong) => String::new(),
            _ => chu(v),
        }
    }

    /// Chưa gõ chỉ số nào (Sheet hay điền sẵn ngày và công thức).
    fn chua_nhap(&self, dong: usize) -> bool {
        self.f.nhap.iter().all(|k| matches!(doc_so(self.v(dong, self.cot(self.f.so[*k].sheet))), OSo::Trong))
    }

    fn cac_ngay(&self) -> impl Iterator<Item = (usize, NaiveDate)> + '_ {
        (self.tieu_de + 1..self.o.len()).filter_map(|d| doc_ngay(self.v(d, self.ngay)).map(|n| (d, n)))
    }

    /// Dòng đã có số của một ngày; trùng ngày thì lấy dòng dưới, như lúc đồng bộ.
    fn dong_cua(&self, ngay: NaiveDate) -> Option<usize> {
        self.cac_ngay().filter(|(d, n)| *n == ngay && !self.chua_nhap(*d)).last().map(|x| x.0)
    }

    fn nhap_cua(&self, dong: usize) -> Nhap {
        self.f.o_nhap().iter().map(|o| (o.khoa.clone(), self.gia_tri(dong, o))).collect()
    }
}

enum KetLuan {
    Gui(Vec<Value>),
    DaCo,
    XungDot(String),
    Loi(String),
}

fn o_gui(o: &ONhap, v: &str) -> O {
    match v.parse::<f64>() {
        Ok(x) if o.so.is_some() => O::So(x),
        _ => O::Chu(v.to_string()),
    }
}

/// Mọi ô có gõ trong app đều đã đúng trên Sheet.
fn da_dung(app: &Nhap, sheet: &Nhap) -> bool {
    app.iter().filter(|(_, v)| !v.is_empty()).all(|(k, v)| sheet.get(k) == Some(v))
}

fn xet_them(d: &DaDoc, gid: i64, so_dong_tab: usize, v: &Viec, ngay: NaiveDate) -> KetLuan {
    let lay = |k: &str| v.du_lieu.as_ref().map(|x| x[k].clone()).unwrap_or_default();
    let app: Nhap = serde_json::from_value(lay("o")).unwrap_or_default();
    let mut lenh = Vec::new();
    // (dòng sẽ điền, dòng mẫu để chép công thức, dòng mới chèn, phải ghi ô ngày)
    let (dong, mau, chen, ghi_ngay) = if let Some(dong) = d.dong_cua(ngay) {
        let sheet = d.nhap_cua(dong);
        if da_dung(&app, &sheet) {
            return KetLuan::DaCo;
        }
        let ta = mo_ta(d.f, &sheet);
        if !(v.trang_thai == "XUNG_DOT" && v.tren_sheet == ta) {
            return KetLuan::XungDot(ta);
        }
        (dong, dong - 1, false, false)
    } else if let Some((dong, _)) = d.cac_ngay().find(|x| x.1 == ngay) {
        (dong, dong - 1, false, false)
    } else {
        let Some((cuoi, _)) = d.cac_ngay().last() else { return KetLuan::Loi("Sheet chưa có dòng ngày nào để chép công thức".into()) };
        if d.cac_ngay().any(|x| x.1 > ngay) {
            return KetLuan::Loi("Sheet chưa có dòng của ngày này ở giữa bảng. Chèn dòng ngày đó trên Sheet, app sẽ tự điền số".into());
        }
        let sau = cuoi + 1;
        let tay: Vec<usize> = [d.ngay, d.nguoi].into_iter().chain(d.f.o_nhap().iter().map(|o| d.cot(o.sheet))).collect();
        // Dòng dưới đã kéo sẵn công thức mà chưa gõ gì: điền vào đó
        let keo_san = (0..d.ten.len()).any(|c| !d.ct(sau, c).is_empty()) && tay.iter().all(|&c| d.trong(sau, c));
        if !keo_san {
            let den = d.vung.dong + sau;
            if d.vung.dong_cuoi.is_some_and(|c| den > c) {
                return KetLuan::Loi("vùng đọc của nguồn đã hết dòng trống. Hãy mở rộng vùng đọc (ví dụ A:Z) ở phần Sửa nguồn".into());
            }
            lenh.push(logic::lenh_them_dong(gid, den, so_dong_tab, true));
        }
        (sau, cuoi, !keo_san, true)
    };

    let (r, goc_cot) = (d.vung.dong + dong, d.vung.cot);
    let mut da_tay = vec![d.ngay, d.nguoi];
    if ghi_ngay {
        if d.cach_cot(d.ngay, mau) == CachDien::GiaTri {
            lenh.push(logic::lenh_o(gid, r, goc_cot + d.ngay, &O::Ngay(ngay)));
        } else {
            return KetLuan::Loi("cột NGÀY trên Sheet là công thức, app không tự thêm dòng".into());
        }
    }
    for o in d.f.o_nhap() {
        let c = d.cot(o.sheet);
        let gia_tri = app.get(&o.khoa).map_or("", String::as_str);
        // Cột gõ tay mà Sheet lại dùng công thức: để công thức tự tính
        let ct = if chen { d.cach_cot(c, mau) != CachDien::GiaTri } else { !d.ct(dong, c).is_empty() };
        if ct && o.bat_buoc {
            return KetLuan::Loi(format!("ô {} trên Sheet là công thức, app không ghi đè", o.ten));
        }
        if ct {
            continue;
        }
        da_tay.push(c);
        if !gia_tri.is_empty() {
            lenh.push(logic::lenh_o(gid, r, goc_cot + c, &o_gui(&o, gia_tri)));
        }
    }
    let nguoi = chu(Some(&lay("nguoi")));
    if d.cach_cot(d.nguoi, mau) == CachDien::GiaTri && (chen || d.ct(dong, d.nguoi).is_empty()) && !nguoi.is_empty() {
        lenh.push(logic::lenh_o(gid, r, goc_cot + d.nguoi, &O::Chu(nguoi)));
    }

    // Các cột còn lại: công thức thì chép của dòng trên, đơn giá gõ tay thì giữ giá của dòng trên
    let tong = d.cot(d.f.so[d.f.tong].sheet);
    let mut co_tong = false;
    for c in (0..d.ten.len()).filter(|c| !da_tay.contains(c)) {
        if !chen && !d.trong(dong, c) {
            co_tong |= c == tong;
            continue;
        }
        match d.cach_cot(c, mau) {
            CachDien::ChepCongThuc => {
                lenh.push(logic::lenh_chep_cong_thuc(gid, d.vung.dong + mau, r, goc_cot + c));
                co_tong |= c == tong;
            }
            CachDien::BoTrong => co_tong |= c == tong,
            CachDien::GiaTri if d.trong(mau, c) || mau <= d.tieu_de => {}
            CachDien::GiaTri => {
                let la_gia = d.f.so.iter().enumerate().any(|(k, s)| s.so == So::Tien && k != d.f.tong && Some(k) != d.f.tien && d.cot(s.sheet) == c && !s.sheet.starts_with("TỔNG"));
                // "CHỈ SỐ CŨ" gõ tay = chỉ số mới của dòng trên; nhiều đồng hồ thì không biết ứng với cột nào
                let chi_so_cu = ["CHỈ SỐ CŨ", "CHỈ SỐ CỦ"].iter().any(|t| d.ten[c].starts_with(&norm_header(t)));
                let lay_tu = match d.f.nhap {
                    _ if la_gia => c,
                    [k] if chi_so_cu => d.cot(d.f.so[*k].sheet),
                    _ if chi_so_cu => return KetLuan::Loi("cột CHỈ SỐ CŨ trên Sheet gõ tay, app không biết điền theo đồng hồ nào".into()),
                    _ => continue,
                };
                if let OSo::So(x) | OSo::Doan(x) = doc_so(d.v(mau, lay_tu)) {
                    lenh.push(logic::lenh_o(gid, r, goc_cot + c, &O::So(x)));
                }
            }
        }
    }
    if !co_tong {
        return KetLuan::Loi(format!("cột {} trên Sheet không có công thức để chép xuống, app không tự tính", d.f.so[d.f.tong].sheet));
    }
    KetLuan::Gui(lenh)
}

impl DaDoc {
    fn cach_cot(&self, cot: usize, den: usize) -> CachDien {
        cach_dien(&(self.tieu_de..=den).map(|d| self.ct(d, cot)).collect::<Vec<_>>())
    }
}

fn xet_sua(d: &DaDoc, gid: i64, v: &Viec, ngay: NaiveDate) -> KetLuan {
    let Some(o) = d.f.o_nhap().into_iter().find(|o| o.khoa == v.khoa) else { return KetLuan::Loi("không nhận ra cột này".into()) };
    let Some(dong) = d.dong_cua(ngay) else { return KetLuan::Loi("không thấy ngày này trên Sheet".into()) };
    let (sheet, c) = (d.gia_tri(dong, &o), d.cot(o.sheet));
    if sheet == v.moi {
        KetLuan::DaCo
    } else if sheet != v.cu && !(v.trang_thai == "XUNG_DOT" && v.tren_sheet == sheet) {
        KetLuan::XungDot(sheet)
    } else if !d.ct(dong, c).is_empty() {
        KetLuan::Loi(format!("ô {} trên Sheet là công thức, app không ghi đè", o.ten))
    } else {
        KetLuan::Gui(vec![logic::lenh_o(gid, d.vung.dong + dong, d.vung.cot + c, &o_gui(&o, &v.moi))])
    }
}

/// `admin` = người duyệt; `None` = lượt tự chạy: chỉ ghi ngày mới, việc chờ duyệt thì tìm xung đột hoặc nhận ra Sheet đã có sẵn.
/// Làm từng việc một, mỗi lần ghi xong đọc lại: ngày sau dựa vào dòng của ngày trước.
pub async fn chay(pool: &PgPool, src: &SheetSourceRow, bang: &impl Bang, mut viec: Vec<Viec>, admin: Option<Uuid>) -> Result<KetQua, LoiGhi> {
    let mut kq = KetQua::default();
    let (Some(f), false) = (theo_kind(&src.kind), viec.is_empty()) else { return Ok(kq) };
    viec.sort_by(|a, b| a.ma.cmp(&b.ma));
    let mut d = DaDoc::doc(f, src, bang).await.map_err(LoiGhi::Dung)?;
    for v in viec {
        let Ok(ngay) = v.ma.parse::<NaiveDate>() else { continue };
        let loi_google = |e| LoiGhi::Dung(google::cau_loi(&e, src));
        let (gid, so_dong_tab) = bang.tab().await.map_err(loi_google)?.ok_or_else(|| LoiGhi::Dung(format!("Không tìm thấy tab của vùng đọc {}.", src.sheet_range)))?;
        let them = v.viec == "THEM";
        let kl = if them { xet_them(&d, gid, so_dong_tab, &v, ngay) } else { xet_sua(&d, gid, &v, ngay) };
        let khop = match kl {
            KetLuan::Gui(_) if admin.is_none() && !them => {
                hang_cho::dat_loi(pool, v.id, "").await?;
                continue;
            }
            KetLuan::Gui(lenh) => {
                bang.gui(lenh).await.map_err(loi_google)?;
                // Đọc lại lỗi thì chưa kết luận: việc vẫn chờ, lần sau tự đối chiếu với Sheet
                d = DaDoc::doc(f, src, bang).await.map_err(|m| LoiGhi::Dung(format!("Đã gửi lệnh ghi nhưng chưa đọc lại được Sheet để kiểm: {m}")))?;
                let muon = if them { serde_json::from_value(v.du_lieu.as_ref().map(|x| x["o"].clone()).unwrap_or_default()).unwrap_or_default() } else { Nhap::from([(v.khoa.clone(), v.moi.clone())]) };
                d.dong_cua(ngay).map(|x| d.nhap_cua(x)).is_some_and(|s| if them { da_dung(&muon, &s) } else { s.get(&v.khoa) == Some(&v.moi) })
            }
            KetLuan::DaCo => true,
            KetLuan::XungDot(s) => {
                hang_cho::xung_dot(pool, v.id, &s, "").await?;
                kq.xung_dot += 1;
                continue;
            }
            KetLuan::Loi(m) => {
                hang_cho::dat_loi(pool, v.id, &m).await?;
                kq.loi.push(format!("{}: {m}", ngay_hien(&v.ma)));
                continue;
            }
        };
        if !khop {
            hang_cho::xung_dot(pool, v.id, &v.tren_sheet, KHONG_KHOP).await?;
            kq.xung_dot += 1;
            continue;
        }
        match admin {
            Some(a) => hang_cho::xong(pool, &v, "DA_GHI", a).await?,
            None => hang_cho::tu_xong(pool, &v, "DA_GHI").await?,
        }
        kq.da_ghi += 1;
    }
    if kq.da_ghi > 0 {
        let nguoi = match admin {
            Some(a) => Some(a),
            None => system_actor(pool).await?,
        };
        if let Some(n) = nguoi {
            // Sheet đã đúng; lưu vào app lỗi thì lượt đồng bộ sau làm lại
            if let Err(e) = chay_du_lieu(pool, n, src, &d.o, true, false, true).await {
                tracing::warn!("Năng Lượng «{}»: đã ghi Sheet, chưa cập nhật được app: {e}", src.label);
            }
        }
    }
    Ok(kq)
}
