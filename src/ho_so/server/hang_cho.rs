//! Hàng chờ đưa file hồ sơ / hướng dẫn lên Google (bảng `ho_so_cho_ghi`, database chính). Bấm Lưu chỉ kiểm dữ liệu rồi ghi
//! vào đây và trả lời ngay (L038); bộ lập lịch (`server/scheduler.rs`) đưa lên Drive rồi ghi Sheet, hỏng thì tự thử lại.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::google::Google;
use super::service::{self, today_vn};
use super::store;
use crate::ho_so::api::ChoGhi;
use crate::ho_so::huong_dan::server as huong_dan;
use crate::server::auth::users::AuthUser;

/// Chờ trước lần thử sau (giây), theo số lần đã hỏng. Hết danh sách thì dừng, chờ người bấm Thử lại.
const CHO: [i64; 8] = [15, 60, 300, 900, 1800, 3600, 3600, 3600];
/// Mỗi file tối đa bấy nhiêu giây.
const TOI_DA: Duration = Duration::from_secs(120);

/// File đã nằm trên Drive từ lần thử trước.
#[derive(Clone, Debug, PartialEq)]
pub struct TrenDrive {
    pub id: String,
    pub ten: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "phan")]
pub enum ViecCho {
    #[serde(rename = "HO_SO")]
    HoSo(service::AddRequest),
    #[serde(rename = "HUONG_DAN")]
    HuongDan { yeu_cau: huong_dan::AddRequest, nhom: String, thiet_bi: String },
}

impl ViecCho {
    fn phan(&self) -> &'static str {
        match self {
            ViecCho::HoSo(_) => "HO_SO",
            ViecCho::HuongDan { .. } => "HUONG_DAN",
        }
    }
    fn ten(&self) -> &str {
        match self {
            ViecCho::HoSo(r) => r.name.trim(),
            ViecCho::HuongDan { yeu_cau, .. } => yeu_cau.name.trim(),
        }
    }
    fn ten_file(&self) -> &str {
        match self {
            ViecCho::HoSo(r) => &r.file_name,
            ViecCho::HuongDan { yeu_cau, .. } => &yeu_cau.file_name,
        }
    }
}

/// Ghi vào hàng chờ rồi đánh thức bộ lập lịch.
pub async fn them(pool: &PgPool, user: Uuid, username: &str, viec: &ViecCho, tep: &[u8]) -> Result<Uuid, sqlx::Error> {
    let id = sqlx::query_scalar("INSERT INTO ho_so_cho_ghi (phan, yeu_cau, ten, ten_file, tep, nguoi, ten_dang_nhap) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id")
        .bind(viec.phan())
        .bind(Json(viec))
        .bind(viec.ten())
        .bind(viec.ten_file())
        .bind(tep)
        .bind(user)
        .bind(username)
        .fetch_one(pool)
        .await?;
    crate::server::sync_schedule::wake();
    Ok(id)
}

/// Các mục chưa xong của một phần, cũ trước.
pub async fn danh_sach(pool: &PgPool, phan: &str, user: &AuthUser) -> Result<Vec<ChoGhi>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String, String, Option<Uuid>, bool)> =
        sqlx::query_as("SELECT id, ten, ten_file, loi, nguoi, lan_sau IS NULL FROM ho_so_cho_ghi WHERE trang_thai = 'CHO' AND phan = $1 ORDER BY luc, id")
            .bind(phan)
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, ten, ten_file, loi, nguoi, dung)| ChoGhi { id: id.to_string(), ten, ten_file, loi, dung, xu_ly_duoc: user.role.is_admin() || nguoi == Some(user.id) })
        .collect())
}

/// Thử lại ngay (`bo` = false) hoặc bỏ hẳn mục này (`bo` = true; file đã lên Drive thì vẫn ở Drive). Chỉ người lưu và Admin.
pub async fn xu_ly(pool: &PgPool, user: &AuthUser, id: &str, bo: bool) -> Result<bool, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(false) };
    let sql = if bo {
        "UPDATE ho_so_cho_ghi SET trang_thai = 'BO', tep = NULL, xong_luc = now() WHERE id = $1 AND trang_thai = 'CHO' AND ($2 OR nguoi = $3)"
    } else {
        "UPDATE ho_so_cho_ghi SET so_lan = 0, lan_sau = now(), loi = '' WHERE id = $1 AND trang_thai = 'CHO' AND ($2 OR nguoi = $3)"
    };
    let n = sqlx::query(sql).bind(id).bind(user.role.is_admin()).bind(user.id).execute(pool).await?.rows_affected();
    if n > 0 && !bo {
        crate::server::sync_schedule::wake();
    }
    Ok(n > 0)
}

/// Số giây tới lần thử gần nhất (`None` = không có gì chờ). Postgres bỏ qua NULL trong `greatest` nên phải lọc dòng đã dừng (`lan_sau` NULL).
pub async fn secs_until_next(pool: &PgPool) -> Option<f64> {
    sqlx::query_scalar::<_, Option<f64>>("SELECT min(greatest(0, extract(epoch FROM lan_sau - now())))::float8 FROM ho_so_cho_ghi WHERE trang_thai = 'CHO' AND lan_sau IS NOT NULL").fetch_one(pool).await.ok().flatten()
}

/// Một lượt của bộ lập lịch: làm lần lượt mọi mục đến hạn.
pub async fn tick(pool: &PgPool) {
    if !matches!(secs_until_next(pool).await, Some(s) if s <= 0.0) {
        return;
    }
    let g = Google::connect().await.map_err(|e| e.message(service::sa_email().as_deref()));
    chay(pool, &g).await;
}

type Dong = (Uuid, Json<ViecCho>, Option<Vec<u8>>, Option<String>, Option<String>, Option<Uuid>, String);

pub(in crate::ho_so) async fn chay(pool: &PgPool, g: &Result<Google, String>) {
    loop {
        // Giữ chỗ trước khi làm (lần sau = 5 phút nữa): máy chủ tắt giữa chừng thì lượt sau làm lại
        let row: Result<Option<Dong>, _> = sqlx::query_as(
            "UPDATE ho_so_cho_ghi SET lan_sau = now() + interval '5 minutes' WHERE id = \
             (SELECT id FROM ho_so_cho_ghi WHERE trang_thai = 'CHO' AND lan_sau <= now() ORDER BY luc, id LIMIT 1 FOR UPDATE SKIP LOCKED) \
             RETURNING id, yeu_cau, tep, drive_id, drive_ten, nguoi, ten_dang_nhap",
        )
        .fetch_optional(pool)
        .await;
        let (id, viec, tep, drive_id, drive_ten, nguoi, ten_dn) = match row {
            Ok(Some(r)) => r,
            Ok(None) => return,
            Err(e) => {
                tracing::error!("ho_so: đọc hàng chờ: {e}");
                return;
            }
        };
        let mut da_tai = drive_id.map(|id| TrenDrive { id, ten: drive_ten.unwrap_or_default() });
        let truoc = da_tai.clone();
        let tep = tep.unwrap_or_default();
        let kq = match g {
            Ok(g) => match tokio::time::timeout(TOI_DA, lam(pool, g, &viec.0, &tep, &mut da_tai, nguoi, &ten_dn)).await {
                Ok(r) => r,
                Err(_) => Err("Google trả lời quá lâu.".to_string()),
            },
            Err(m) => Err(m.clone()),
        };
        if da_tai != truoc {
            if let Some(d) = &da_tai {
                let r = sqlx::query("UPDATE ho_so_cho_ghi SET drive_id = $2, drive_ten = $3, tep = NULL WHERE id = $1").bind(id).bind(&d.id).bind(&d.ten).execute(pool).await;
                if let Err(e) = r {
                    tracing::error!("ho_so: ghi hàng chờ: {e}");
                }
            }
        }
        let r = match kq {
            Ok(()) => sqlx::query("UPDATE ho_so_cho_ghi SET trang_thai = 'XONG', tep = NULL, loi = '', xong_luc = now() WHERE id = $1").bind(id).execute(pool).await,
            Err(m) => {
                tracing::warn!("ho_so: chưa đưa được lên Google: {m}");
                sqlx::query(
                    "UPDATE ho_so_cho_ghi SET so_lan = so_lan + 1, loi = $2, lan_sau = now() + ($3::bigint[])[so_lan + 1] * interval '1 second' WHERE id = $1 AND trang_thai = 'CHO'",
                )
                .bind(id)
                .bind(m)
                .bind(&CHO[..])
                .execute(pool)
                .await
            }
        };
        if let Err(e) = r {
            tracing::error!("ho_so: ghi hàng chờ: {e}");
            return;
        }
    }
}

async fn lam(pool: &PgPool, g: &Google, viec: &ViecCho, tep: &[u8], da_tai: &mut Option<TrenDrive>, nguoi: Option<Uuid>, ten_dn: &str) -> Result<(), String> {
    let s = store::load(pool).await.map_err(|e| {
        tracing::error!("ho_so: đọc cài đặt: {e}");
        "Lỗi hệ thống khi đọc cài đặt.".to_string()
    })?;
    match viec {
        ViecCho::HoSo(req) => {
            // Nhóm dữ liệu "ho_so" (nhật ký) đang chuyển sang database khác: để lượt sau
            let w = crate::server::databases::routing::writer_with("ho_so", pool)?;
            let a = service::add_file(g, &s, req, tep, da_tai).await?;
            if let Some(user_id) = nguoi {
                let e = store::LogEntry {
                    user_id,
                    username: ten_dn,
                    action: a.action,
                    kind: &a.kind,
                    item: &a.item,
                    file_name: &a.file_name,
                    drive_file_id: &a.drive_file_id,
                    sheet_row: a.sheet_row as i32,
                };
                if let Err(e) = store::log(&w.pool, &e).await {
                    tracing::error!("ho_so: ghi nhật ký: {e}");
                }
            }
            tracing::info!("ho_so: {}", a.message);
        }
        ViecCho::HuongDan { yeu_cau, nhom, thiet_bi } => {
            let (m, _) = huong_dan::add(g, &s, yeu_cau, nhom, thiet_bi, tep, today_vn(), da_tai).await?;
            tracing::info!("ho_so/huong_dan: {m}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Hàng chờ trên PostgreSQL thật + Google giả. TỰ XÓA và tạo lại schema `public`; bỏ qua khi không có TEST_DATABASE_URL.
    use super::*;
    use crate::ho_so::server::service::tests::{new_req, renew_req, settings, setup};

    async fn dem(pool: &PgPool, id: Uuid) -> (String, bool, Option<String>, String, bool) {
        sqlx::query_as("SELECT trang_thai, tep IS NULL, drive_id, loi, lan_sau IS NULL FROM ho_so_cho_ghi WHERE id = $1").bind(id).fetch_one(pool).await.unwrap()
    }
    async fn den_han(pool: &PgPool) {
        sqlx::query("UPDATE ho_so_cho_ghi SET lan_sau = now() WHERE trang_thai = 'CHO'").execute(pool).await.unwrap();
    }

    #[tokio::test]
    async fn luu_ngay_roi_dua_len_google_o_phia_sau() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
            return;
        };
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(4).connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
        crate::server::db::run_migrations(&pool).await.unwrap();
        let u: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('nguoi_luu', 'Người lưu', 'x', 'EDITOR') RETURNING id").fetch_one(&pool).await.unwrap();
        let (g, f) = setup("ROOT_QUEUE001").await;
        store::save(&pool, u, &settings("ROOT_QUEUE001")).await.unwrap();

        // Mất Google: vẫn giữ file, có câu lỗi, hẹn lần sau
        let id = them(&pool, u, "a", &ViecCho::HoSo(renew_req("Hệ thống gaz", "gia han.pdf")), b"%PDF-1").await.unwrap();
        chay(&pool, &Err("Không kết nối được Google.".into())).await;
        assert_eq!(dem(&pool, id).await, ("CHO".into(), false, None, "Không kết nối được Google.".into(), false));

        // Lên Drive được, ghi Sheet hỏng: nhớ file trên Drive, bỏ nội dung khỏi database
        den_han(&pool).await;
        f.lock().unwrap().fail_batch = true;
        let g = Ok(g);
        chay(&pool, &g).await;
        let d = dem(&pool, id).await;
        assert!(d.0 == "CHO" && d.1 && d.2.is_some() && d.3.contains("Sheet chưa đổi"), "{d:?}");

        // Sheet chạy lại: xong, không tải thêm bản thứ hai, có nhật ký
        den_han(&pool).await;
        f.lock().unwrap().fail_batch = false;
        chay(&pool, &g).await;
        assert_eq!(dem(&pool, id).await.0, "XONG");
        assert_eq!(f.lock().unwrap().files.iter().filter(|x| x.name.starts_with("gia han")).count(), 1);
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM ho_so_log").fetch_one(&pool).await.unwrap();
        assert_eq!(n, 1);

        // Lỗi không tự hết (hạng mục đã có): hết số lần thì dừng, bấm Bỏ thì xóa nội dung file
        let id = them(&pool, u, "a", &ViecCho::HoSo(new_req("HỆ THỐNG GAZ", "Kiểm định")), b"x").await.unwrap();
        for _ in 0..=CHO.len() {
            den_han(&pool).await;
            chay(&pool, &g).await;
        }
        let d = dem(&pool, id).await;
        assert!(d.0 == "CHO" && d.4 && d.3.contains("đã có"), "{d:?}");
        assert_eq!(secs_until_next(&pool).await, None);
        let n = sqlx::query("UPDATE ho_so_cho_ghi SET trang_thai = 'BO', tep = NULL WHERE id = $1").bind(id).execute(&pool).await.unwrap();
        assert_eq!(n.rows_affected(), 1);
    }
}
