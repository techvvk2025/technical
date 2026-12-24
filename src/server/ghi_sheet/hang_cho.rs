//! Hàng chờ ghi lên Sheet (bảng `sheet_cho_ghi`, database chính): thêm việc, đọc, đổi trạng thái.

use serde_json::Value;
use sqlx::types::Uuid;
use sqlx::{FromRow, PgPool};

use super::logic::giong;
use crate::server::sheet_sources::{self, SheetSourceRow};

#[derive(Debug, Clone, FromRow)]
pub struct Viec {
    pub id: Uuid,
    pub source_id: Option<Uuid>,
    pub kind: String,
    pub viec: String,
    pub ma: String,
    pub khoa: String,
    pub cu: String,
    pub moi: String,
    pub tren_sheet: String,
    pub du_lieu: Option<Value>,
    pub so_ban: Option<i32>,
    pub trang_thai: String,
}

const COT: &str = "id, source_id, kind, viec, ma, khoa, cu, moi, tren_sheet, du_lieu, so_ban, trang_thai";
/// Việc của một nguồn: ghi rõ nguồn đó, hoặc chưa ghi nguồn nào mà nguồn đó là nguồn duy nhất đang bật của loại.
const CUA_NGUON: &str = "kind = $1 AND (source_id = $2 OR (source_id IS NULL AND \
    (SELECT count(*) FROM sheet_sources s WHERE s.kind = $1 AND s.is_active) = 1))";

/// Nguồn sẽ ghi vào khi thêm việc mới. `None` = loại này chưa khai báo nguồn nào, không có gì để ghi.
async fn nguon_cho_viec_moi(pool: &PgPool, kind: &str) -> Result<Option<Option<Uuid>>, sqlx::Error> {
    let ds: Vec<(Uuid, bool)> = sqlx::query_as("SELECT id, is_active FROM sheet_sources WHERE kind = $1").bind(kind).fetch_all(pool).await?;
    if ds.is_empty() {
        return Ok(None);
    }
    let bat: Vec<Uuid> = ds.iter().filter(|d| d.1).map(|d| d.0).collect();
    Ok(Some((bat.len() == 1).then(|| bat[0])))
}

pub struct ViecMoi<'a> {
    pub source_id: Option<Uuid>,
    pub kind: &'a str,
    pub viec: &'a str,
    pub ma: &'a str,
    pub khoa: &'a str,
    pub cu: &'a str,
    pub moi: &'a str,
    pub du_lieu: Option<Value>,
    pub trang_thai: &'a str,
    pub nguoi: Uuid,
}

pub async fn them(pool: &PgPool, v: ViecMoi<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sheet_cho_ghi (source_id, kind, viec, ma, khoa, cu, moi, du_lieu, trang_thai, nguoi) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         ON CONFLICT (kind, viec, upper(ma), khoa) WHERE trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT') \
         DO UPDATE SET source_id = EXCLUDED.source_id, cu = EXCLUDED.cu, moi = EXCLUDED.moi, du_lieu = EXCLUDED.du_lieu, \
             trang_thai = EXCLUDED.trang_thai, nguoi = EXCLUDED.nguoi, luc = now(), so_ban = NULL, loi = '', tren_sheet = ''",
    )
    .bind(v.source_id)
    .bind(v.kind)
    .bind(v.viec)
    .bind(v.ma)
    .bind(v.khoa)
    .bind(v.cu)
    .bind(v.moi)
    .bind(v.du_lieu)
    .bind(v.trang_thai)
    .bind(v.nguoi)
    .execute(pool)
    .await?;
    Ok(())
}

/// Thiết bị mới hoặc lần bảo trì mới (`khoa` = dấu vân tay; thiết bị để rỗng): tự ghi, không cần duyệt.
pub async fn them_moi(pool: &PgPool, nguoi: Uuid, kind: &str, ma: &str, khoa: &str) -> Result<(), sqlx::Error> {
    let Some(source_id) = nguon_cho_viec_moi(pool, kind).await? else { return Ok(()) };
    // Thêm lại đúng dòng đang chờ xóa trên Sheet: thôi không xóa nữa
    if !khoa.is_empty() {
        sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', xong_luc = now() WHERE kind = $1 AND viec = 'XOA' AND khoa = $2 AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT')")
            .bind(kind)
            .bind(khoa)
            .execute(pool)
            .await?;
    }
    them(pool, ViecMoi { source_id, kind, viec: "THEM", ma, khoa, cu: "", moi: "", du_lieu: None, trang_thai: "CHO_GHI", nguoi }).await
}

/// Một trường đã sửa: (khóa trường, giá trị trước, giá trị sau).
pub type TruongSua = (&'static str, String, String);

/// Sửa thiết bị: mỗi trường một dòng chờ duyệt. Thiết bị chưa ghi lên Sheet thì thôi: lúc ghi lấy giá trị mới nhất.
pub async fn sua_thiet_bi(pool: &PgPool, nguoi: Uuid, ma: &str, truong: &[TruongSua]) -> Result<(), sqlx::Error> {
    let kind = super::THIET_BI;
    let Some(source_id) = nguon_cho_viec_moi(pool, kind).await? else { return Ok(()) };
    type Cho = (Uuid, String, String, String, String);
    let dang_cho: Vec<Cho> = sqlx::query_as(
        "SELECT id, viec, khoa, cu, moi FROM sheet_cho_ghi \
         WHERE kind = $1 AND upper(ma) = upper($2) AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')",
    )
    .bind(kind)
    .bind(ma)
    .fetch_all(pool)
    .await?;
    if dang_cho.iter().any(|c| c.1 == "THEM") {
        return Ok(());
    }
    for (khoa, truoc, sau) in truong {
        let truoc_do = dang_cho.iter().find(|c| c.1 == "SUA" && c.2 == *khoa);
        // Sửa tiếp trên bản đang chờ: giá trị cũ vẫn là giá trị trên Sheet lúc sửa lần đầu
        let cu = truoc_do.filter(|c| giong(khoa, &c.4, truoc)).map_or(truoc, |c| &c.3);
        if giong(khoa, cu, sau) {
            if let Some(c) = truoc_do {
                sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $2, xong_luc = now() WHERE id = $1").bind(c.0).bind(nguoi).execute(pool).await?;
            }
            continue;
        }
        them(pool, ViecMoi { source_id, kind, viec: "SUA", ma, khoa, cu, moi: sau, du_lieu: None, trang_thai: "CHO_DUYET", nguoi }).await?;
    }
    Ok(())
}

/// Một lần bảo trì vừa xóa trong app.
pub struct LanBaoTriDaXoa {
    pub ma: String,
    pub van_tay: String,
    /// "12/12/2026 (Kiểm tra tổng thể)"
    pub mo_ta: String,
    pub source_id: Option<Uuid>,
    pub tu_sheet: bool,
    pub du_lieu: Value,
}

/// Xóa một lần bảo trì: dòng có trên Sheet thì chờ duyệt xóa. Trả về có dòng chờ duyệt hay không.
pub async fn xoa_bao_tri(pool: &PgPool, nguoi: Uuid, x: LanBaoTriDaXoa) -> Result<bool, sqlx::Error> {
    let kind = super::BAO_TRI;
    let Some(nguon) = nguon_cho_viec_moi(pool, kind).await? else { return Ok(false) };
    // Dòng thêm tay chưa kịp ghi: bỏ luôn việc thêm. Đã ghi (hoặc có thể đã ghi) thì phải xóa trên Sheet.
    let bo = sqlx::query(
        "UPDATE sheet_cho_ghi SET trang_thai = 'BO', xong_luc = now(), nguoi_duyet = $3 \
         WHERE kind = $1 AND viec = 'THEM' AND khoa = $2 AND trang_thai = 'CHO_GHI'",
    )
    .bind(kind)
    .bind(&x.van_tay)
    .bind(nguoi)
    .execute(pool)
    .await?
    .rows_affected();
    let da_ghi: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM sheet_cho_ghi WHERE kind = $1 AND viec = 'THEM' AND khoa = $2 AND trang_thai IN ('DA_GHI', 'XUNG_DOT'))",
    )
    .bind(kind)
    .bind(&x.van_tay)
    .fetch_one(pool)
    .await?;
    if bo > 0 || !(x.tu_sheet || da_ghi) {
        return Ok(false);
    }
    let source_id = match x.source_id {
        Some(id) if sheet_sources::get(pool, id).await?.is_some() => Some(id),
        _ => nguon,
    };
    them(
        pool,
        ViecMoi { source_id, kind, viec: "XOA", ma: &x.ma, khoa: &x.van_tay, cu: &x.mo_ta, moi: "", du_lieu: Some(x.du_lieu), trang_thai: "CHO_DUYET", nguoi },
    )
    .await?;
    Ok(true)
}

/// Thiết bị này còn dòng sửa chờ duyệt không.
pub async fn dang_cho_duyet(pool: &PgPool, kind: &str, ma: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sheet_cho_ghi WHERE kind = $1 AND upper(ma) = upper($2) AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT'))")
        .bind(kind)
        .bind(ma)
        .fetch_one(pool)
        .await
}

pub async fn nguon_bat(pool: &PgPool, kind: &str) -> Result<Vec<SheetSourceRow>, sqlx::Error> {
    Ok(sheet_sources::list(pool).await?.into_iter().filter(|s| s.is_active && s.kind == kind).collect())
}

pub async fn con_cho(pool: &PgPool, src: &SheetSourceRow) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 FROM sheet_cho_ghi WHERE {CUA_NGUON} AND trang_thai IN ('CHO_GHI', 'CHO_DUYET'))"))
        .bind(&src.kind)
        .bind(src.id)
        .fetch_one(pool)
        .await
}

/// Việc đang chờ của một nguồn: dòng mới chờ ghi và dòng chờ duyệt.
pub async fn cua_nguon(pool: &PgPool, src: &SheetSourceRow) -> Result<Vec<Viec>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {COT} FROM sheet_cho_ghi WHERE {CUA_NGUON} AND trang_thai IN ('CHO_GHI', 'CHO_DUYET') ORDER BY luc, id"))
        .bind(&src.kind)
        .bind(src.id)
        .fetch_all(pool)
        .await
}

/// Các dòng Admin vừa chọn mà vẫn còn chờ duyệt / xung đột.
pub async fn theo_id(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Viec>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {COT} FROM sheet_cho_ghi WHERE id = ANY($1) AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT') ORDER BY luc, id"))
        .bind(ids)
        .fetch_all(pool)
        .await
}

/// Kết thúc một việc: `DA_GHI` hoặc `BO`. Trong lúc đang ghi mà có người sửa tiếp (giá trị mới khác) thì việc vẫn chờ.
pub async fn xong(pool: &PgPool, v: &Viec, trang_thai: &str, nguoi: Uuid) -> Result<(), sqlx::Error> {
    dat_xong(pool, v, trang_thai, Some(nguoi)).await
}

/// Máy tự kết thúc việc (không có người duyệt).
pub async fn tu_xong(pool: &PgPool, v: &Viec, trang_thai: &str) -> Result<(), sqlx::Error> {
    dat_xong(pool, v, trang_thai, None).await
}

async fn dat_xong(pool: &PgPool, v: &Viec, trang_thai: &str, nguoi: Option<Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = $2, loi = '', nguoi_duyet = $3, xong_luc = now() WHERE id = $1 AND moi = $4")
        .bind(v.id)
        .bind(trang_thai)
        .bind(nguoi)
        .bind(&v.moi)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn dat_loi(pool: &PgPool, id: Uuid, loi: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET loi = $2 WHERE id = $1").bind(id).bind(loi).execute(pool).await?;
    Ok(())
}

pub async fn xung_dot(pool: &PgPool, id: Uuid, tren_sheet: &str, loi: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'XUNG_DOT', tren_sheet = $2, loi = $3 WHERE id = $1")
        .bind(id)
        .bind(tren_sheet)
        .bind(loi)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn dat_so_ban(pool: &PgPool, id: Uuid, so_ban: usize) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET so_ban = $2 WHERE id = $1").bind(id).bind(so_ban as i32).execute(pool).await?;
    Ok(())
}

/// Không mở được Sheet: ghi lý do vào các dòng mới đang chờ của nguồn.
pub async fn ghi_loi_cho_ghi(pool: &PgPool, src: &SheetSourceRow, loi: &str) -> Result<(), sqlx::Error> {
    sqlx::query(&format!("UPDATE sheet_cho_ghi SET loi = $3 WHERE {CUA_NGUON} AND trang_thai = 'CHO_GHI'"))
        .bind(&src.kind)
        .bind(src.id)
        .bind(loi)
        .execute(pool)
        .await?;
    Ok(())
}

/// Sau khi xóa bản thứ `k` trong `n` dòng giống hệt trên Sheet: các bản sau lùi một số, việc đang chờ của chúng cũng vậy.
pub async fn lui_so_ban(pool: &PgPool, bam: &str, k: u32, n: u32) -> Result<(), sqlx::Error> {
    for j in k + 1..=n {
        sqlx::query("UPDATE sheet_cho_ghi SET khoa = $2 WHERE kind = 'maintenance_log' AND khoa = $1 AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')")
            .bind(format!("{bam}#{j}"))
            .bind(format!("{bam}#{}", j - 1))
            .execute(pool)
            .await?;
    }
    Ok(())
}
