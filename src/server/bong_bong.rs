//! Bong bóng thông báo: đếm việc mới từ dữ liệu sẵn có, sau lần cuối người đó mở ứng dụng (`bong_bong_nhan.xem_luc`).
//! Mỗi gói ứng dụng tự đếm việc của mình; một ứng dụng lỗi thì các ứng dụng khác vẫn hiện.
//! Việc do chính người đó làm không đếm.

use chrono::{DateTime, Utc};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::api::bong_bong::{NguoiNhan, SoMoi, UNG_DUNG};
use crate::api::equipment::MutationResult;
use crate::server::apps::{self, Verdict, Who};
use crate::server::auth::users::AuthUser;
use crate::server::databases::{lookup, routing};
use crate::server::db;

fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("bong bóng: lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

fn duoc_xem(snap: &apps::Snapshot, app: &str, who: &Who) -> bool {
    UNG_DUNG.iter().find(|(a, _)| *a == app).and_then(|(_, f)| crate::apps::find_feature(f)).is_some_and(|f| apps::evaluate(snap, app, Some(f), Some(who)) == Verdict::Allowed)
}

pub async fn so(user: &AuthUser, dang_mo: &str) -> Result<SoMoi, ServerFnError> {
    let main = db::pool();
    // Xem thử: không ghi mốc "đã xem" của người đó
    let (cua_toi, tin) = da_xem(main, user.id, dang_mo, !user.xem_thu).await.map_err(db_error)?;
    if cua_toi.is_empty() {
        return Ok(SoMoi { so: Vec::new(), tin });
    }
    let snap = apps::snapshot(main).await.map_err(db_error)?;
    let who = Who::of(user);
    let viec = cua_toi.into_iter().filter(|(app, _)| duoc_xem(&snap, app, &who)).map(|(app, tu)| async move {
        let n = match app.as_str() {
            "maintenance" => bao_tri(main, user.id, tu).await.map_err(db_error),
            "suachua" => crate::sua_chua::api::bong_bong(user, tu).await,
            "events" => crate::event_visual::api::bong_bong(tu).await,
            "hoso" => crate::ho_so::api::bong_bong(user.id, tu).await,
            "nangluong" => crate::nang_luong::api::bong_bong(tu).await,
            _ => Ok(0),
        };
        let n = n.inspect_err(|e| tracing::warn!("bong bóng {app}: {e}")).unwrap_or(0) + dem_tin(main, &app, tu).await.inspect_err(|e| tracing::warn!("bong bóng {app}: {e}")).unwrap_or(0);
        Some(n).filter(|n| *n > 0).map(|n| (app, n))
    });
    Ok(SoMoi { so: futures_util::future::join_all(viec).await.into_iter().flatten().collect(), tin })
}

/// Số tin tính năng mới của ứng dụng (`bong_bong_tin`).
async fn dem_tin(main: &PgPool, app: &str, tu: DateTime<Utc>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM bong_bong_tin WHERE ung_dung = $1 AND luc > $2").bind(app).bind(tu).fetch_one(main).await
}

type CuaToi = Vec<(String, DateTime<Utc>)>;

/// Ghi "đã xem" cho ứng dụng đang mở và lấy tin tính năng mới của nó (mỗi người thấy một lần); trả các ứng dụng còn lại người này được nhận và mốc xem của từng ứng dụng.
/// `ghi_moc` sai (xem thử): không ghi, cũng không trả tin, vì chưa ghi mốc thì tin lặp lại ở mỗi trang.
async fn da_xem(main: &PgPool, user: Uuid, dang_mo: &str, ghi_moc: bool) -> Result<(CuaToi, Vec<String>), sqlx::Error> {
    let mut tin = Vec::new();
    if ghi_moc && !dang_mo.is_empty() {
        tin = sqlx::query_scalar(
            "WITH cu AS (SELECT xem_luc FROM bong_bong_nhan WHERE user_id = $1 AND ung_dung = $2 FOR UPDATE), \
             moi AS (UPDATE bong_bong_nhan SET xem_luc = now() WHERE user_id = $1 AND ung_dung = $2 AND EXISTS (SELECT 1 FROM cu)) \
             SELECT t.noi_dung FROM bong_bong_tin t, cu WHERE t.ung_dung = $2 AND t.luc > cu.xem_luc ORDER BY t.id",
        )
        .bind(user)
        .bind(dang_mo)
        .fetch_all(main)
        .await?;
    }
    let con = sqlx::query_as("SELECT ung_dung, xem_luc FROM bong_bong_nhan WHERE user_id = $1 AND ung_dung <> $2").bind(user).bind(dang_mo).fetch_all(main).await?;
    Ok((con, tin))
}

/// Lần bảo trì mới (nhập tay hoặc từ Google Sheet) và thiết bị thêm, sửa, ẩn, đổi ảnh (đếm theo thiết bị, sửa nhiều lần vẫn là một).
async fn bao_tri(main: &PgPool, user: Uuid, tu: DateTime<Utc>) -> Result<i64, sqlx::Error> {
    let thiet_bi: i64 = sqlx::query_scalar("SELECT count(DISTINCT entity_id) FROM maintenance_history WHERE created_at > $1 AND entity_type = 'equipment' AND user_id IS DISTINCT FROM $2")
        .bind(tu)
        .bind(user)
        .fetch_one(main)
        .await?;
    let lan: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_log_entries WHERE created_at > $1 AND created_by IS DISTINCT FROM $2")
        .bind(tu)
        .bind(user)
        .fetch_one(&routing::pool_or(lookup::BAO_TRI, main))
        .await?;
    Ok(lan + thiet_bi)
}

pub async fn nguoi_nhan() -> Result<Vec<NguoiNhan>, ServerFnError> {
    let main = db::pool();
    let snap = apps::snapshot(main).await.map_err(db_error)?;
    doc_nguoi_nhan(main, &snap).await.map_err(db_error)
}

async fn doc_nguoi_nhan(main: &PgPool, snap: &apps::Snapshot) -> Result<Vec<NguoiNhan>, sqlx::Error> {
    let nguoi: Vec<(Uuid, String, Option<Uuid>)> = sqlx::query_as("SELECT id, role, department_id FROM users WHERE deleted_at IS NULL").fetch_all(main).await?;
    let nhan: Vec<(String, Uuid)> = sqlx::query_as("SELECT ung_dung, user_id FROM bong_bong_nhan").fetch_all(main).await?;
    Ok(UNG_DUNG
        .iter()
        .map(|(app, _)| NguoiNhan {
            app: app.to_string(),
            nhan: nhan.iter().filter(|(a, id)| a == app && nguoi.iter().any(|n| n.0 == *id)).map(|(_, id)| id.to_string()).collect(),
            khong_quyen: nguoi.iter().filter(|(id, role, department)| !duoc_xem(snap, app, &Who { id: *id, role, department: *department })).map(|n| n.0.to_string()).collect(),
        })
        .collect())
}

pub async fn luu(user: &AuthUser, app: &str, ids: &str) -> Result<MutationResult, ServerFnError> {
    if !UNG_DUNG.iter().any(|(a, _)| *a == app) {
        return Err(ServerFnError::new("Ứng dụng không hợp lệ."));
    }
    let ids: Vec<Uuid> = ids.split(',').filter(|s| !s.is_empty()).map(Uuid::parse_str).collect::<Result<_, _>>().map_err(|_| ServerFnError::new("Tài khoản không hợp lệ."))?;
    ghi(db::pool(), user.id, app, &ids).await.map_err(db_error)?;
    Ok(MutationResult { ok: true, message: "Đã lưu người nhận thông báo.".into(), code: String::new() })
}

/// Người mới được chọn bắt đầu đếm từ lúc này; người đã có giữ nguyên mốc xem.
async fn ghi(main: &PgPool, actor: Uuid, app: &str, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    let mut tx = main.begin().await?;
    sqlx::query("DELETE FROM bong_bong_nhan WHERE ung_dung = $1 AND user_id <> ALL($2)").bind(app).bind(ids).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO bong_bong_nhan (ung_dung, user_id) SELECT $1, id FROM users WHERE id = ANY($2) AND deleted_at IS NULL ON CONFLICT DO NOTHING").bind(app).bind(ids).execute(&mut *tx).await?;
    let ten = crate::apps::APPS.iter().find(|a| a.key == app).map(|a| a.name).unwrap_or(app);
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) VALUES ($1, 'app', NULL, 'UPDATE', $2, $3)")
        .bind(actor)
        .bind(format!("Người nhận thông báo {ten}: {} người", ids.len()))
        .bind(serde_json::json!({ "app": app, "nhan": ids.iter().map(|i| i.to_string()).collect::<Vec<_>>() }))
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn dem_viec_moi_theo_nguoi() {
        // Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch)
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return };
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(2).connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
        db::run_migrations(&pool).await.unwrap();
        // Mỗi bản cập nhật thêm tin riêng: test chỉ giữ một tin của mình
        sqlx::raw_sql("DELETE FROM bong_bong_tin; INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES ('maintenance', 'Tin thử')").execute(&pool).await.unwrap();
        let them = |ten: &'static str, vai: &'static str| {
            sqlx::query_scalar::<_, Uuid>("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', $2) RETURNING id").bind(ten).bind(vai)
        };
        let a = them("admin_thu", "ADMIN").fetch_one(&pool).await.unwrap();
        let b = them("nguoi_xem", "VIEWER").fetch_one(&pool).await.unwrap();
        ghi(&pool, a, "maintenance", &[a, b]).await.unwrap();
        ghi(&pool, a, "hoso", &[b]).await.unwrap();
        let ds = doc_nguoi_nhan(&pool, &apps::snapshot(&pool).await.unwrap()).await.unwrap();
        assert_eq!((ds[0].nhan.len(), ds[3].nhan.len(), ds[1].nhan.len()), (2, 1, 0));

        // Admin thêm một lần bảo trì, một phiếu, một hồ sơ: người khác được báo, chính Admin thì không
        let lau = Utc::now() - chrono::Duration::hours(1);
        sqlx::query("UPDATE bong_bong_nhan SET xem_luc = $1").bind(lau).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO maintenance_log_entries (equipment_code, performed_on, fingerprint, origin, created_by) VALUES ('T1', current_date, 'x', 'manual', $1)").bind(a).execute(&pool).await.unwrap();
        assert_eq!((bao_tri(&pool, b, lau).await.unwrap(), bao_tri(&pool, a, lau).await.unwrap()), (1, 0));
        // Mở ứng dụng: mốc xem là bây giờ, chỉ của ứng dụng đó
        sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action) SELECT $1, 'equipment', g, 'UPDATE' FROM (SELECT gen_random_uuid() g) x, generate_series(1, 2)").bind(a).execute(&pool).await.unwrap();
        assert_eq!((bao_tri(&pool, b, lau).await.unwrap(), bao_tri(&pool, a, lau).await.unwrap()), (2, 0));
        assert_eq!(dem_tin(&pool, "maintenance", lau).await.unwrap(), 1);
        assert!(da_xem(&pool, b, "maintenance", false).await.unwrap().1.is_empty(), "xem thử không lấy tin của người đó");
        let (con, tin) = da_xem(&pool, b, "maintenance", true).await.unwrap();
        assert_eq!(tin.len(), 1);
        assert!(da_xem(&pool, b, "maintenance", true).await.unwrap().1.is_empty(), "tin chỉ hiện một lần");
        assert_eq!(con.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["hoso"]);
        let moc: DateTime<Utc> = sqlx::query_scalar("SELECT xem_luc FROM bong_bong_nhan WHERE user_id = $1 AND ung_dung = 'maintenance'").bind(b).fetch_one(&pool).await.unwrap();
        assert_eq!(bao_tri(&pool, b, moc).await.unwrap(), 0);
        // Lưu lại danh sách: người cũ giữ mốc, người bị bỏ thì mất dòng
        ghi(&pool, a, "maintenance", &[b]).await.unwrap();
        let con: Vec<(Uuid, DateTime<Utc>)> = sqlx::query_as("SELECT user_id, xem_luc FROM bong_bong_nhan WHERE ung_dung = 'maintenance'").fetch_all(&pool).await.unwrap();
        assert_eq!(con, [(b, moc)]);
    }
}
