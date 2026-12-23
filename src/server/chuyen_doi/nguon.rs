//! Đọc một nguồn thành lưới chữ: Google Sheet (một tab), Excel (một tab), Database (bảng tự tạo hoặc dữ liệu của app).
//! Bảng tài khoản, nhật ký, khóa không nằm trong danh sách nên không đọc được (người dùng chốt 3a, 23/12/2026).

use serde_json::{json, Value};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::cot::dong_tieu_de;
use super::tinh::Nguon;
use crate::api::du_lieu_chung::LocMuc;
use crate::api::export::ExportParams;
use crate::server::auth::users::AuthUser;
use crate::server::du_lieu_chung::{self as dlc, doc_sheet::ten_tab};
use crate::server::export::data::{self, ExportError};
use crate::server::export::Table;
use crate::server::sheets::{self, GoogleApp};
use crate::tool::kieu::{BangDb, Loai};

pub const DONG_TOI_DA: usize = 20_000;
pub const COT_TOI_DA: usize = 100;
/// Số ô tối đa của một nguồn, để máy chủ không hết bộ nhớ.
const O_TOI_DA: usize = 400_000;
pub const NGUON_TOI_DA: i64 = 6;
/// Khóa Google dùng cho tool này (chọn ở Quản trị › Google).
pub const KHOA: GoogleApp = GoogleApp::CommonData;

const THIET_BI: &str = "app:thiet_bi";
const BAO_TRI: &str = "app:lich_su_bao_tri";
const SUA_CHUA: &str = "app:lich_su_sua_chua";
/// (mã, tên, quyền xem của người đang dùng phải có)
const CUA_APP: [(&str, &str, &str); 3] = [
    (THIET_BI, "Bảo trì › Danh sách thiết bị", "maintenance.equipment_view"),
    (BAO_TRI, "Bảo trì › Lịch sử bảo trì (năm nay)", "maintenance.history_view"),
    (SUA_CHUA, "Bảo trì › Lịch sử sửa chữa (năm nay)", "maintenance.repairs"),
];

pub fn loi_db(e: sqlx::Error) -> String {
    tracing::error!("chuyển đổi dữ liệu: {e}");
    "Không đọc được dữ liệu. Thử lại sau.".into()
}

/// Mọi dòng cùng số ô, bỏ khoảng trắng thừa ở hai đầu, bỏ dòng trống ở cuối.
fn lam_deu(mut luoi: Vec<Vec<String>>) -> Result<Vec<Vec<String>>, String> {
    for r in &mut luoi {
        for c in r.iter_mut() {
            if c.trim().len() != c.len() {
                *c = c.trim().to_string();
            }
        }
    }
    while luoi.last().is_some_and(|r| r.iter().all(String::is_empty)) {
        luoi.pop();
    }
    let rong = luoi.iter().map(|r| r.iter().rposition(|c| !c.is_empty()).map_or(0, |i| i + 1)).max().unwrap_or(0);
    if luoi.len() < 2 || rong == 0 {
        return Err("Bảng này chưa có dữ liệu.".into());
    }
    if luoi.len() > DONG_TOI_DA || rong > COT_TOI_DA || luoi.len() * rong > O_TOI_DA {
        return Err(format!("Bảng quá lớn ({} dòng, {rong} cột). Tối đa {DONG_TOI_DA} dòng, {COT_TOI_DA} cột, {O_TOI_DA} ô.", luoi.len()));
    }
    luoi.iter_mut().for_each(|r| r.resize(rong, String::new()));
    Ok(luoi)
}

/// Mã ngẫu nhiên cho nguồn mới.
pub fn ma_moi() -> Uuid {
    use argon2::password_hash::rand_core::{OsRng, RngCore};
    let mut b = [0u8; 16];
    OsRng.fill_bytes(&mut b);
    Uuid::from_bytes(b)
}

fn nguon(loai: Loai, ten: String, dia_chi: Value, luoi: Vec<Vec<String>>) -> Result<Nguon, String> {
    let luoi = lam_deu(luoi)?;
    let tieu_de = if loai == Loai::Db { 0 } else { dong_tieu_de(&luoi) };
    Ok(Nguon { id: ma_moi(), loai, ten, dia_chi, tieu_de, luoi })
}

/// Kết quả đọc, hoặc các tab để người dùng chọn.
pub enum Doc {
    Xong(Nguon),
    ChonTab(Vec<String>),
}

pub async fn doc_sheet(link: &str, tab: &str) -> Result<Doc, String> {
    let id = sheets::parse_sheet_input(link)?;
    let cau = |e, t: &str| dlc::doc_sheet::cau_loi(&e, &id, t);
    let tabs = sheets::tabs(KHOA, &id).await.map_err(|e| cau(e, tab))?;
    let tab = match (tabs.iter().find(|t| t.0 == tab), &tabs[..]) {
        (Some(t), _) => t,
        (None, [mot]) => mot,
        _ => return Ok(Doc::ChonTab(tabs.into_iter().map(|t| t.0).collect())),
    };
    let vung = ten_tab(&tab.0);
    let (luoi, file) = tokio::try_join!(sheets::fetch_values(KHOA, &id, &vung), sheets::ten_file(KHOA, &id)).map_err(|e| cau(e, &tab.0))?;
    let file: String = file.chars().take(80).collect();
    nguon(Loai::Sheet, if file.is_empty() { tab.0.clone() } else { format!("{file} › {}", tab.0) }, json!({ "sheet": id, "tab": tab.0 }), luoi).map(Doc::Xong)
}

/// Đọc file Excel trên luồng riêng. File không được lưu lại, chỉ lưu nội dung các ô.
pub async fn doc_excel(ten_file: String, bytes: Vec<u8>, tab: String) -> Result<Doc, String> {
    tokio::task::spawn_blocking(move || {
        let b = crate::server::doc_bang::doc_toi_da(bytes, DONG_TOI_DA + 1, COT_TOI_DA + 1)?;
        let mut co: Vec<_> = b.trang.into_iter().filter(|t| t.dong.len() > 1).collect();
        let vi_tri = match (co.iter().position(|t| t.ten == tab), co.len()) {
            (Some(i), _) => i,
            (None, 0) => return Err("File này chưa có dữ liệu.".into()),
            (None, 1) => 0,
            _ => return Ok(Doc::ChonTab(co.into_iter().map(|t| t.ten).collect())),
        };
        let t = co.swap_remove(vi_tri);
        let goc = ten_file.rsplit_once('.').map_or(ten_file.as_str(), |x| x.0).chars().take(80).collect::<String>();
        nguon(Loai::Excel, format!("{goc} › {}", t.ten), json!({ "file": ten_file, "tab": t.ten }), t.dong).map(Doc::Xong)
    })
    .await
    .map_err(|_| "Không đọc được file này.".to_string())?
}

/// Các bảng trên Database mà người này đọc được.
pub async fn cac_bang(pool: &PgPool, quyen: &[String]) -> Result<Vec<BangDb>, sqlx::Error> {
    let tu_tao: Vec<(Uuid, String, bool, i64)> =
        sqlx::query_as("SELECT b.id, b.ten, b.cho_ghi, (SELECT count(*) FROM cd_bang_dong d WHERE d.bang_id = b.id) FROM cd_bang b ORDER BY lower(b.ten)").fetch_all(pool).await?;
    let mut ra: Vec<BangDb> = tu_tao.into_iter().map(|(id, ten, cho_ghi, so_dong)| BangDb { ma: format!("bang:{id}"), ten, so_dong, tu_tao: true, cho_ghi }).collect();
    ra.extend(CUA_APP.iter().filter(|b| quyen.iter().any(|q| q == b.2)).map(|b| BangDb { ma: b.0.into(), ten: b.1.into(), so_dong: -1, ..Default::default() }));
    ra.extend(dlc::danh_sach::tat_ca(pool).await?.into_iter().map(|d| BangDb { ma: format!("dlc:{}", d.id), ten: format!("Dữ liệu chung › {}", d.ten), so_dong: d.so_muc, ..Default::default() }));
    Ok(ra)
}

fn tu_bang(t: Table) -> Vec<Vec<String>> {
    std::iter::once(t.headers).chain(t.rows).collect()
}

pub async fn doc_db(pool: &PgPool, ma: &str, me: &AuthUser, quyen: &[String]) -> Result<Nguon, String> {
    let khong_co = || "Không tìm thấy bảng này.".to_string();
    let cau = |e: ExportError| match e {
        ExportError::Invalid(m) => m,
        ExportError::TooMany => format!("Bảng quá lớn (hơn {} dòng).", data::MAX_ROWS),
        ExportError::Db(e) => loi_db(e),
    };
    if let Some(id) = ma.strip_prefix("bang:") {
        let id = Uuid::parse_str(id).map_err(|_| khong_co())?;
        let (ten, cot): (String, Json<Vec<CotBang>>) = sqlx::query_as("SELECT ten, cot FROM cd_bang WHERE id = $1").bind(id).fetch_optional(pool).await.map_err(loi_db)?.ok_or_else(khong_co)?;
        let dong: Vec<(i32, Json<Vec<String>>)> =
            sqlx::query_as("SELECT stt, o FROM cd_bang_dong WHERE bang_id = $1 ORDER BY stt LIMIT $2").bind(id).bind(DONG_TOI_DA as i64 + 1).fetch_all(pool).await.map_err(loi_db)?;
        // Vị trí trong lưới → số thứ tự dòng trong bảng (dòng đã trả lại thì số bị bỏ trống)
        let stt: Vec<i32> = dong.iter().map(|d| d.0).collect();
        let luoi = std::iter::once(cot.0.into_iter().map(|c| c.ten).collect()).chain(dong.into_iter().map(|d| d.1 .0)).collect();
        return nguon(Loai::Db, ten, json!({ "bang": id.to_string(), "stt": stt }), luoi);
    }
    if let Some(id) = ma.strip_prefix("dlc:") {
        let loc = LocMuc { ds: id.into(), ..Default::default() };
        let (ds, muc) = dlc::muc::tat_ca(pool, &loc, DONG_TOI_DA as i64 + 1).await.map_err(loi_db)?.ok_or_else(khong_co)?;
        return nguon(Loai::Db, format!("Dữ liệu chung › {}", ds.ten), json!({ "ma": ma }), tu_bang(dlc::xuat_file::bang(&ds, muc)));
    }
    let b = CUA_APP.iter().find(|b| b.0 == ma).ok_or_else(khong_co)?;
    if !quyen.iter().any(|q| q == b.2) {
        tracing::warn!("chuyển đổi dữ liệu: {} không có quyền xem {}", me.username, b.0);
        return Err("Tài khoản này chưa có quyền xem bảng này.".into());
    }
    let nam = chrono::Datelike::year(&crate::server::auto_plan::today(pool).await.map_err(loi_db)?);
    let p = ExportParams::default();
    let t = match b.0 {
        THIET_BI => data::equipment(pool, &p).await,
        BAO_TRI => data::history(pool, nam, &p).await,
        _ => data::repairs(pool, nam, &p).await,
    }
    .map_err(cau)?;
    nguon(Loai::Db, b.1.into(), json!({ "ma": ma }), tu_bang(t))
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CotBang {
    pub ten: String,
    pub la_so: bool,
}

/// Vì sao không ghi được vào nguồn này (rỗng = ghi được). File Excel thì app xuất ra file mới nên không chặn.
pub fn khong_ghi(n: &Nguon, cho_ghi: &[Uuid]) -> String {
    match (n.loai, bang_id(n)) {
        (Loai::Sheet | Loai::Excel, _) => String::new(),
        (Loai::Db, Some(id)) if cho_ghi.contains(&id) => String::new(),
        (Loai::Db, Some(_)) => "Admin chưa cho phép ghi vào bảng này".into(),
        (Loai::Db, None) => "Bảng này của app, tool chỉ đọc".into(),
    }
}

pub fn bang_id(n: &Nguon) -> Option<Uuid> {
    n.dia_chi["bang"].as_str().and_then(|s| Uuid::parse_str(s).ok())
}

pub async fn cho_ghi(pool: &PgPool) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM cd_bang WHERE cho_ghi").fetch_all(pool).await
}

pub async fn dat_cho_ghi(pool: &PgPool, ma: &str, co: bool) -> Result<(), sqlx::Error> {
    let Some(id) = ma.strip_prefix("bang:").and_then(|s| Uuid::parse_str(s).ok()) else { return Ok(()) };
    sqlx::query("UPDATE cd_bang SET cho_ghi = $2 WHERE id = $1").bind(id).bind(co).execute(pool).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luoi_deu_nhau_va_co_gioi_han() {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(lam_deu(vec![r(&[" Tên ", "", ""]), r(&["Quạt", "4 "]), r(&["", ""])]).unwrap(), vec![r(&["Tên", ""]), r(&["Quạt", "4"])]);
        assert!(lam_deu(vec![r(&["Tên"])]).is_err());
        assert!(lam_deu(vec![r(&["x"]); DONG_TOI_DA + 1]).unwrap_err().contains("quá lớn"));
    }
}
