//! Ghi thay đổi của Dữ liệu chung lên Google Sheet (nguồn Hai chiều). Cùng luật và cùng hàng chờ với Bảo trì (`ghi_sheet`):
//! đọc lại Sheet ngay trước khi ghi, chỉ đụng đúng ô / đúng dòng, Sheet đã đổi khác thì báo xung đột, ghi xong đọc lại để kiểm.
//! Tìm dòng bằng ID Hạng mục, phân biệt chữ hoa, chữ thường như lúc đồng bộ.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde_json::Value;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::doc_sheet::{chuan_o, BoDoc};
use super::dong_bo::hien;
use super::sua::{self, cot_cua, khoa_viec, mo_nguon, Noi, Nguon};
use crate::api::du_lieu_chung::{Cot, Kieu};
use crate::server::ghi_sheet::ghi::{KetQua, LoiGhi, KHONG_KHOP};
use crate::server::ghi_sheet::google::{self, Bang, NoiDung};
use crate::server::ghi_sheet::hang_cho::{self, Viec};
use crate::server::ghi_sheet::logic::{self, cach_dien, vung_doc, CachDien, VungDoc, O};
use crate::server::import::text::clean;
use crate::server::sheet_sources::SheetSourceRow;

/// Tab nhiều dòng hơn mức này thì không ghi: máy chủ phải giữ cả tab trong bộ nhớ khi đối chiếu.
const DONG_TOI_DA: usize = 30_000;

/// Nội dung Sheet đã ghép cột. Chỉ số dòng, cột tính trong vùng đọc.
struct DaDoc {
    nd: NoiDung,
    vung: VungDoc,
    tieu_de: usize,
    cot: Vec<Cot>,
    vi_tri: Vec<Option<usize>>,
}

impl DaDoc {
    fn moi(nd: NoiDung, src: &SheetSourceRow, n: &Nguon) -> Result<Self, String> {
        let vung = vung_doc(&src.sheet_range).ok_or_else(|| format!("Không rõ vị trí vùng đọc \"{}\". Bấm Sửa nguồn để chọn lại tab.", src.sheet_range))?;
        let tieu_de = src.header_row.max(1) as usize - 1;
        let hang: Vec<String> = nd.chu.get(tieu_de).map(|r| r.iter().map(|h| clean(h)).collect()).unwrap_or_default();
        let cot = n.h.cot();
        let vi_tri = BoDoc::moi(&cot, &n.ghep, &hang).map_err(|l| l.cau)?.vi_tri;
        Ok(Self { nd, vung, tieu_de, cot, vi_tri })
    }

    fn cot(&self, khoa: &str) -> Option<(usize, &Cot)> {
        let i = self.cot.iter().position(|c| c.key == khoa)?;
        Some((self.vi_tri[i]?, &self.cot[i]))
    }

    fn chu(&self, dong: usize, cot: usize) -> &str {
        self.nd.chu.get(dong).and_then(|r| r.get(cot)).map_or("", String::as_str)
    }

    fn o(&self, dong: usize, cot: usize, kieu: Kieu) -> Option<String> {
        chuan_o(kieu, self.chu(dong, cot), self.nd.so.get(dong).and_then(|r| r.get(cot)).copied().flatten())
    }

    fn cong_thuc(&self, dong: usize, cot: usize) -> &str {
        self.nd.cong_thuc.get(dong).and_then(|r| r.get(cot)).map_or("", String::as_str)
    }

    fn dong_cua(&self, ma: &str) -> Vec<usize> {
        let Some((c, _)) = self.cot("ma") else { return vec![] };
        (self.tieu_de + 1..self.nd.chu.len()).filter(|&d| clean(self.chu(d, c)) == ma).collect()
    }

    /// Dòng dữ liệu cuối (theo các cột đã ghép); chưa có dữ liệu thì là hàng tiêu đề.
    fn dong_cuoi(&self) -> usize {
        (self.tieu_de + 1..self.nd.chu.len()).rev().find(|&d| self.vi_tri.iter().flatten().any(|&c| !clean(self.chu(d, c)).is_empty())).unwrap_or(self.tieu_de)
    }

    fn cach_dien(&self, cot: usize, cuoi: usize) -> CachDien {
        cach_dien(&(self.tieu_de..=cuoi).map(|d| self.cong_thuc(d, cot)).collect::<Vec<_>>())
    }

    /// Các cột đã ghép kèm vị trí.
    fn ghep(&self) -> impl Iterator<Item = (usize, &Cot)> {
        self.cot.iter().zip(&self.vi_tri).filter_map(|(c, v)| Some(((*v)?, c)))
    }
}

/// Giá trị chuẩn → ô gửi Google.
fn o_gui(kieu: Kieu, v: &str) -> O {
    let chu = || O::Chu(v.to_string());
    match kieu {
        _ if v.is_empty() => chu(),
        Kieu::Ngay => v.parse::<NaiveDate>().map_or_else(|_| chu(), O::Ngay),
        Kieu::So => v.parse::<f64>().map_or_else(|_| chu(), O::So),
        _ => chu(),
    }
}

enum Gui {
    O { dong: usize, cot: usize, kieu: Kieu, o: O },
    Them(Vec<(usize, O)>),
    Xoa { dong: usize },
}

enum KetLuan {
    Gui(Gui),
    /// Sheet đã đúng như ý muốn
    DaCo,
    XungDot(String),
    Loi(String),
    Bo,
}

const NHIEU_DONG: &str = "Sheet có nhiều dòng trùng ID này, hãy sửa trên Sheet trước";

fn xet_sua(d: &DaDoc, v: &Viec) -> KetLuan {
    let khoa = cot_cua(&v.khoa);
    let Some((cot, c)) = d.cot(khoa) else { return KetLuan::Loi("cột này không còn ghép với Sheet".into()) };
    let doi_id = khoa == "ma";
    let dong = match d.dong_cua(&v.ma)[..] {
        [dong] => dong,
        [] if doi_id && d.dong_cua(&v.moi).len() == 1 => return KetLuan::DaCo,
        [] => return KetLuan::Loi("không thấy ID này trên Sheet".into()),
        _ => return KetLuan::Loi(NHIEU_DONG.into()),
    };
    if doi_id && !d.dong_cua(&v.moi).is_empty() {
        return KetLuan::Loi(format!("ID {} đã có ở dòng khác trên Sheet", v.moi));
    }
    let sheet = d.o(dong, cot, c.kieu).unwrap_or_default();
    if sheet == v.moi {
        KetLuan::DaCo
    } else if sheet != v.cu && !(v.trang_thai == "XUNG_DOT" && v.tren_sheet == sheet) {
        // "Giữ bản app" chỉ áp cho đúng giá trị Admin đã nhìn thấy; Sheet lại đổi tiếp thì hỏi lại
        KetLuan::XungDot(sheet)
    } else if !d.cong_thuc(dong, cot).is_empty() {
        KetLuan::Loi(format!("ô {} trên Sheet là công thức, app không ghi đè", c.ten))
    } else {
        KetLuan::Gui(Gui::O { dong, cot, kieu: c.kieu, o: o_gui(c.kieu, &v.moi) })
    }
}

fn xet_xoa(d: &DaDoc, v: &Viec) -> KetLuan {
    let dong = match d.dong_cua(&v.ma)[..] {
        [dong] => dong,
        [] => return KetLuan::DaCo,
        _ => return KetLuan::Loi(NHIEU_DONG.into()),
    };
    let app: Noi = v.du_lieu.as_ref().and_then(|x| serde_json::from_value(x["dong"].clone()).ok()).unwrap_or_default();
    let khac: Vec<String> = d
        .ghep()
        .filter_map(|(i, c)| {
            let sheet = d.o(dong, i, c.kieu);
            (sheet != app.get(&c.key).cloned().flatten()).then(|| format!("{}: {}", c.ten, sheet.map_or("(trống)".into(), |s| hien(c.kieu, &s))))
        })
        .collect();
    let sheet = khac.join(" · ");
    if !khac.is_empty() && !(v.trang_thai == "XUNG_DOT" && v.tren_sheet == sheet) {
        return KetLuan::XungDot(sheet);
    }
    KetLuan::Gui(Gui::Xoa { dong })
}

async fn xet_them(pool: &PgPool, d: &DaDoc, src: &SheetSourceRow, v: &Viec) -> Result<KetLuan, sqlx::Error> {
    if !d.dong_cua(&v.ma).is_empty() {
        return Ok(KetLuan::DaCo);
    }
    let Some(noi) = sua::noi_dung(pool, src.id, &v.ma).await? else { return Ok(KetLuan::Bo) };
    let cuoi = d.dong_cuoi();
    let mut o = Vec::new();
    for (i, c) in d.ghep() {
        let gia_tri = noi.get(&c.key).cloned().flatten().unwrap_or_default();
        if c.bat_buoc && d.cach_dien(i, cuoi) != CachDien::GiaTri {
            return Ok(KetLuan::Loi(format!("cột {} trên Sheet là công thức, app không tự thêm dòng", c.ten)));
        }
        o.push((i, o_gui(c.kieu, &gia_tri)));
    }
    Ok(KetLuan::Gui(Gui::Them(o)))
}

/// Sửa ô, thêm dòng ở cuối, rồi xóa dòng từ dưới lên: lệnh trước không làm lệch dòng của lệnh sau.
fn lap_lenh(d: &DaDoc, gid: i64, so_dong_tab: usize, gui: &[(Viec, Gui)]) -> Vec<Value> {
    let (goc, goc_cot) = (d.vung.dong, d.vung.cot);
    let (mut lenh, mut xoa) = (Vec::new(), Vec::new());
    let cuoi = d.dong_cuoi();
    let mut dong_moi = cuoi;
    for (_, g) in gui {
        match g {
            Gui::O { dong, cot, o, .. } => lenh.push(logic::lenh_o(gid, goc + dong, goc_cot + cot, o)),
            Gui::Xoa { dong } => xoa.push(goc + dong),
            Gui::Them(_) => {}
        }
    }
    for (_, g) in gui {
        let Gui::Them(o) = g else { continue };
        dong_moi += 1;
        let den = goc + dong_moi;
        lenh.push(logic::lenh_them_dong(gid, den, so_dong_tab + dong_moi - cuoi - 1, cuoi > d.tieu_de));
        for (cot, gia_tri) in o {
            match d.cach_dien(*cot, cuoi) {
                CachDien::ChepCongThuc => lenh.push(logic::lenh_chep_cong_thuc(gid, goc + cuoi, den, goc_cot + cot)),
                CachDien::GiaTri if !matches!(gia_tri, O::Chu(s) if s.is_empty()) => lenh.push(logic::lenh_o(gid, den, goc_cot + cot, gia_tri)),
                _ => {}
            }
        }
    }
    xoa.sort_unstable();
    xoa.dedup();
    lenh.extend(xoa.into_iter().rev().map(|dong| logic::lenh_xoa_dong(gid, dong)));
    lenh
}

/// `admin` = người duyệt; `None` = lượt tự chạy: chỉ ghi mục mới, việc chờ duyệt thì tìm xung đột hoặc nhận ra Sheet đã có sẵn.
pub async fn chay(pool: &PgPool, src: &SheetSourceRow, bang: &impl Bang, viec: Vec<Viec>, admin: Option<Uuid>) -> Result<KetQua, LoiGhi> {
    let mut kq = KetQua::default();
    if viec.is_empty() {
        return Ok(kq);
    }
    let n = mo_nguon(pool, src.id).await?.map_err(LoiGhi::Dung)?;
    let loi_google = |e| LoiGhi::Dung(google::cau_loi(&e, src));
    let (gid, so_dong_tab) = bang.tab().await.map_err(loi_google)?.ok_or_else(|| LoiGhi::Dung(format!("Không tìm thấy tab của vùng đọc {}.", src.sheet_range)))?;
    if so_dong_tab > DONG_TOI_DA {
        return Err(LoiGhi::Dung(format!("Tab này có {so_dong_tab} dòng, vượt mức {DONG_TOI_DA} dòng app ghi được. Hãy xóa bớt dòng trống ở cuối tab hoặc tách tab.")));
    }
    let d = DaDoc::moi(bang.doc().await.map_err(loi_google)?, src, &n).map_err(LoiGhi::Dung)?;

    let mut gui: Vec<(Viec, Gui)> = Vec::new();
    for v in viec {
        let kl = match v.viec.as_str() {
            "THEM" => xet_them(pool, &d, src, &v).await?,
            "SUA" => xet_sua(&d, &v),
            _ => xet_xoa(&d, &v),
        };
        match kl {
            KetLuan::Gui(_) if admin.is_none() && v.viec != "THEM" => hang_cho::dat_loi(pool, v.id, "").await?,
            KetLuan::Gui(g) => gui.push((v, g)),
            KetLuan::DaCo => {
                ket_thuc(pool, &n, &v, admin).await?;
                kq.da_ghi += 1;
            }
            KetLuan::XungDot(s) => {
                hang_cho::xung_dot(pool, v.id, &s, "").await?;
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
    bang.gui(lap_lenh(&d, gid, so_dong_tab, &gui)).await.map_err(loi_google)?;

    // Đọc lại lỗi thì chưa kết luận: việc vẫn chờ, lần sau tự đối chiếu với Sheet.
    let doc_lai = |m: String| LoiGhi::Dung(format!("Đã gửi lệnh ghi nhưng chưa đọc lại được Sheet để kiểm: {m}"));
    let nd = bang.doc().await.map_err(|e| doc_lai(google::cau_loi(&e, src)))?;
    let moi = DaDoc::moi(nd, src, &n).map_err(doc_lai)?;
    // Các dòng vừa đổi ID trong lô này: từ đây tìm bằng ID mới
    let id_moi: HashMap<String, String> =
        gui.iter().filter(|(v, g)| matches!(g, Gui::O { .. }) && cot_cua(&v.khoa) == "ma").map(|(v, _)| (v.ma.clone(), v.moi.clone())).collect();
    let mut ket: Vec<(&Viec, bool)> = gui
        .iter()
        .map(|(v, g)| {
            let dong = moi.dong_cua(id_moi.get(&v.ma).unwrap_or(&v.ma));
            let khop = match g {
                Gui::O { cot, kieu, .. } => matches!(dong[..], [x] if moi.o(x, *cot, *kieu).unwrap_or_default() == v.moi),
                Gui::Them(_) => dong.len() == 1,
                Gui::Xoa { .. } => dong.is_empty(),
            };
            (v, khop)
        })
        .collect();
    // Đổi ID xong sau cùng: bước đó sửa ID của các việc còn lại
    ket.sort_by_key(|(v, _)| cot_cua(&v.khoa) == "ma");
    for (v, khop) in ket {
        if khop {
            ket_thuc(pool, &n, v, admin).await?;
            kq.da_ghi += 1;
        } else {
            hang_cho::xung_dot(pool, v.id, &v.tren_sheet, KHONG_KHOP).await?;
            kq.xung_dot += 1;
        }
    }
    Ok(kq)
}

/// Sheet đã đúng: làm phần còn lại trong app rồi kết thúc việc.
async fn ket_thuc(pool: &PgPool, n: &Nguon, v: &Viec, admin: Option<Uuid>) -> Result<(), LoiGhi> {
    if v.viec == "XOA" {
        let nguoi = match admin {
            Some(a) => super::lich_su::ten_nguoi(pool, a).await?,
            None => String::new(),
        };
        sua::ngung(pool, &nguoi, n, &v.ma).await?.map_err(LoiGhi::Dung)?;
    }
    match admin {
        Some(a) => hang_cho::xong(pool, v, "DA_GHI", a).await?,
        None => hang_cho::tu_xong(pool, v, "DA_GHI").await?,
    }
    if v.viec == "SUA" && cot_cua(&v.khoa) == "ma" {
        doi_id_viec_con(pool, n.src.id, &v.ma, &v.moi).await?;
    }
    Ok(())
}

/// Dòng trên Sheet đã mang ID mới: các việc khác của mục đó cũng tìm bằng ID mới.
async fn doi_id_viec_con(pool: &PgPool, source: Uuid, cu: &str, moi: &str) -> Result<(), sqlx::Error> {
    let con: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, khoa FROM sheet_cho_ghi WHERE kind = 'common_data' AND source_id = $1 AND ma = $2 AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')",
    )
    .bind(source)
    .bind(cu)
    .fetch_all(pool)
    .await?;
    for (id, khoa) in con {
        sqlx::query("UPDATE sheet_cho_ghi SET ma = $2, khoa = $3 WHERE id = $1").bind(id).bind(moi).bind(khoa_viec(source, cot_cua(&khoa), moi)).execute(pool).await?;
    }
    Ok(())
}

/// "Bỏ thay đổi" (hoặc "Giữ bản Sheet" khi xung đột): Sheet để nguyên, app quay về nội dung của Sheet.
pub async fn bo(pool: &PgPool, v: &Viec, admin: Uuid) -> Result<(), LoiGhi> {
    if let ("SUA", Some(s)) = (v.viec.as_str(), v.source_id) {
        let n = mo_nguon(pool, s).await?.map_err(LoiGhi::Dung)?;
        let cot = cot_cua(&v.khoa);
        // Xung đột do đọc lại không khớp (có câu lỗi) thì `tren_sheet` có thể trống: lượt đồng bộ sau tự lấy theo Sheet
        let ve = if v.trang_thai == "XUNG_DOT" { &v.tren_sheet } else { &v.cu };
        let co = |s: &str| (!s.is_empty()).then(|| s.to_string());
        let kieu = n.h.cot().into_iter().find(|c| c.key == cot).map(|c| (c.kieu, c.bat_buoc)).unwrap_or_default();
        let hop_le = match kieu.0 {
            Kieu::Ngay => ve.is_empty() || ve.parse::<NaiveDate>().is_ok(),
            Kieu::So => ve.is_empty() || ve.parse::<f64>().is_ok(),
            _ => !(kieu.1 && ve.is_empty()),
        };
        if hop_le {
            let ma = if cot == "ma" { v.moi.clone() } else { sua::ma_trong_app(pool, s, &v.ma).await? };
            sua::dat_lai(pool, admin, &n, &ma, cot, co(ve), co(&v.moi)).await?.map_err(LoiGhi::Dung)?;
        }
    }
    hang_cho::xong(pool, v, "BO", admin).await?;
    Ok(())
}

/// Câu tả một việc, cho nhật ký thay đổi.
pub fn tom_tat(v: &Viec) -> String {
    match v.viec.as_str() {
        "SUA" => {
            let (ten, kieu) = truong(v);
            let h = |s: &str| if s.is_empty() { "(trống)".to_string() } else { hien(kieu, s) };
            format!("{} {ten}: {} → {}", v.ma, h(&v.cu), h(&v.moi))
        }
        "XOA" => format!("{} xóa mục \"{}\"", v.ma, v.cu),
        _ => format!("{} dòng mới", v.ma),
    }
}

/// Tên và kiểu của cột đang sửa.
pub fn truong(v: &Viec) -> (String, Kieu) {
    let d = v.du_lieu.as_ref();
    let ten = d.and_then(|d| d["truong"].as_str()).unwrap_or("Nội dung").to_string();
    (ten, d.and_then(|d| serde_json::from_value(d["kieu"].clone()).ok()).unwrap_or_default())
}
