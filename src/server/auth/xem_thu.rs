//! "Xem thử như…": Admin xem app đúng như một tài khoản khác thấy. Phiên của Admin ghi `xem_thu_id`; từ đó mọi nơi hỏi
//! "đang là ai" (`session::lookup`) đều nhận tài khoản được xem, nên menu, trang, nút và dữ liệu theo đúng luật thật.
//! Chỉ XEM: lớp `chan` từ chối mọi thao tác ghi, nên không có gì được lưu dưới tên người đó.

use axum::extract::Request;
use axum::http::{header, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{http, session, users::AuthUser};
use crate::server::db;

pub const CAU_CHAN: &str = "Đang xem thử: chỉ xem, không lưu.";

/// Hàm máy chủ chỉ ĐỌC, chạy được khi xem thử. Hàm không có ở đây thì bị chặn, nên hàm mới quên khai báo vẫn an toàn;
/// `tests/app_isolation.rs` bắt mỗi hàm phải nằm ở `DOC`, `GHI` hoặc `PHIEN`.
#[rustfmt::skip]
pub const DOC: &[&str] = &[
    // Bảo trì, trang chủ, Quản trị
    "annual_page", "annual_filter_options", "my_features", "home_recent_activity", "my_apps", "list_apps_admin", "list_feature_overrides",
    "preview_features_of", "current_user", "am_root_admin", "bong_bong_so", "bong_bong_nguoi_nhan", "can_xu_ly", "can_xu_ly_cai_dat",
    "list_databases", "list_data_groups", "data_transfer_status", "old_copy_info", "list_departments", "my_department", "head_candidates",
    "dlc_danh_sach", "dlc_nguon", "dlc_muc", "list_equipment", "equipment_filter_options", "get_equipment_detail", "sheet_cho_duyet",
    "list_google_keys", "google_app_keys", "history_page", "history_filter_options", "history_device_options", "maintenance_overview",
    "maintenance_summary", "current_month", "monthly_page", "monthly_filter_options", "mua_hien_tai", "mua_cai_dat", "period_years",
    "repair_page", "repair_filter_options", "repair_device_options", "db_schema_warning", "list_accounts", "list_audit_actors",
    "list_audit_log", "list_export_log", "list_login_log", "list_sheet_sources", "sheet_source_issues", "equipment_maintenance_log",
    "equipment_qr",
    // Lịch tiệc
    "load_week", "get_event", "mail_settings_get", "get_stage", "load_banquet_month", "load_party_month", "load_beo_week", "match_detail",
    "match_overview", "events_summary", "events_overview", "upcoming_banquet", "ccdc_so_luong", "ccdc_cai_dat", "ccdc_nguoi_sua",
    // Hồ sơ
    "hoso_overview", "hoso_summary", "hoso_list", "hoso_item", "hoso_cho_ghi", "hoso_add_options", "hoso_settings_get", "hoso_hd_list",
    "hoso_hd_options", "hoso_hd_file",
    // Năng Lượng
    "nangluong_overview", "nangluong_home", "nangluong_dien", "nangluong_nuoc_cap", "nangluong_w_cafe", "nangluong_nuoc_thai", "nangluong_truoc",
    // Sửa chữa
    "suachua_list", "suachua_overview", "suachua_summary", "suachua_detail", "suachua_options", "suachua_search_devices", "suachua_badges",
    "suachua_assignees", "suachua_settings_get", "suachua_tech_department_get", "suachua_support_department_get",
    // Quét mã QR (không ghi lịch sử quét khi xem thử)
    "quet_qr",
    // Tool hỗ trợ (`tool_cd_mo` không tạo bản nháp khi xem thử)
    "tool_dlc_danh_sach", "tool_dlc_so_sanh", "tool_dlc_lich_su", "tool_dlc_mot_lan", "tool_dlc_mot_muc", "tool_cd_mo", "tool_cd_email",
    "tool_cd_cac_bang", "tool_cd_khop", "tool_cd_so", "tool_cd_ke", "tool_cd_lich_su", "tool_cd_mot_lan", "tool_dlc_trung",
    "tool_qr_mau", "tool_qr_mot", "tool_qr_bang", "tool_qr_ma", "tool_qr_ma_het", "tool_qr_xem", "tool_qr_ls_ban", "tool_qr_ls_quet", "tool_qr_ls_in",
    "tool_dm_trang", "tool_dm_xem", "tool_dm_lich_su", "tool_dm_mot_lan",
];

/// Đăng nhập, đăng xuất, thoát xem thử: chỉ đụng tới phiên của trình duyệt này.
pub const PHIEN: &[&str] = &["login", "setup_first_password", "logout", "xem_thu_thoat"];

/// Hàm ghi, hoặc gọi ra ngoài (Google, hộp thư), hoặc xuất file: bị chặn khi xem thử.
#[rustfmt::skip]
pub const GHI: &[&str] = &[
    "commit_sheet_sync", "set_app_roles", "set_feature_departments", "set_feature_roles", "set_app_enabled", "set_feature_enabled", "set_feature_override", "xem_thu_bat", "save_card_order", "change_password", "bong_bong_luu",
    "can_xu_ly_luu", "preview_database", "add_database", "rename_database", "delete_database", "check_database", "transfer_preview",
    "start_data_transfer", "retry_data_transfer", "delete_old_copy", "rename_data_group", "set_database_timeout", "create_department",
    "update_department", "set_department_active", "delete_department", "set_account_department", "head_add_member", "head_remove_member",
    "dlc_luu_danh_sach", "dlc_doc_thu", "dlc_xem_truoc", "dlc_luu_nguon", "preview_common_sync", "commit_common_sync", "create_equipment",
    "update_equipment", "hide_equipment", "remove_equipment_photo", "sheet_duyet_ghi", "sheet_bo_thay_doi", "sheet_ghi_lai", "preview_google_key", "add_google_key",
    "replace_google_key", "rename_google_key", "set_default_google_key", "delete_google_key", "check_google_key", "set_app_google_key",
    "add_history_entry", "delete_history_entry", "mua_bat_chung", "mua_luu", "mua_xoa", "mua_tat_rieng", "add_repair_entry", "delete_repair_entry",
    "create_account", "update_account", "set_account_active", "reset_account_password", "delete_account", "unlock_account_login",
    "set_sheet_source_interval", "create_sheet_source", "update_sheet_source", "set_sheet_source_active", "delete_sheet_source", "test_sheet_source",
    "preview_sheet_sync", "scan_mail", "refresh_mail", "mail_settings_save", "mail_settings_check", "confirm_party_match", "set_party_match",
    "clear_party_match", "preview_banquet_sync", "commit_banquet_sync", "ccdc_xuat_excel", "ccdc_luu_danh_muc", "ccdc_xoa_thiet_bi",
    "ccdc_luu_tieu_chuan", "ccdc_luu_sanh", "ccdc_luu_loai_su_kien", "ccdc_luu_cach_tinh", "ccdc_luu_he_so", "ccdc_luu_tu_khoa", "ccdc_luu_nhom",
    "ccdc_xac_nhan_doi_ma", "hoso_cho_ghi_xu_ly", "hoso_settings_save", "hoso_check", "preview_energy_sync", "commit_energy_sync", "suachua_report",
    "suachua_supplement", "suachua_claim", "suachua_assign", "suachua_result_decide", "suachua_parts_ready", "suachua_vendor_ready",
    "suachua_release", "suachua_result", "suachua_scrap_decide", "suachua_settings_save", "suachua_tech_department_save",
    "suachua_support_department_save", "suachua_settings_check", "suachua_check_data", "suachua_sync_app", "suachua_sync_sheet",
    "suachua_category_save", "tool_dlc_dong_bo", "tool_cd_them_sheet", "tool_cd_them_bang", "tool_cd_lam", "tool_cd_chay", "tool_cd_tra_lai",
    "tool_cd_cho_ghi", "dlc_luu_muc", "dlc_xoa_muc", "tool_dlc_theo_ban_nay", "tool_dlc_sua_muc", "tool_dlc_xoa_muc", "tool_dlc_khoi_phuc", "tool_dlc_tra_ve",
    "tool_qr_nguon", "tool_qr_kiem", "tool_qr_luu", "tool_qr_xoa", "tool_qr_doc_lai",
    "tool_dm_sua", "tool_dm_goi_y", "tool_dm_bo_het", "tool_dm_sheet", "tool_dm_chay", "tool_dm_lam_tiep", "tool_dm_tra_lai", "nangluong_luu", "nangluong_bo",
];

/// Đường tải file xuất: có ghi nhật ký xuất file (ảnh mã QR: lịch sử in, tải) theo tên người dùng.
fn la_xuat_file(path: &str) -> bool {
    path.starts_with("/export/") || path.ends_with("/xuat") || path == "/tool/ma-qr/anh"
}

/// Yêu cầu này có thể ghi (hoặc để lại dấu vết) không?
fn co_the_ghi(method: &Method, path: &str) -> bool {
    match path.strip_prefix("/api/") {
        Some(rest) => {
            let ten = rest.rsplit('/').next().unwrap_or("").trim_end_matches(|c: char| c.is_ascii_digit());
            !DOC.contains(&ten) && !PHIEN.contains(&ten)
        }
        None => !matches!(*method, Method::GET | Method::HEAD) || la_xuat_file(path),
    }
}

/// Chặn thao tác ghi khi phiên đang xem thử. Yêu cầu chỉ đọc đi thẳng, không tra thêm gì.
pub async fn chan(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    if !co_the_ghi(request.method(), path) {
        return next.run(request).await;
    }
    let dang_xem = match http::session_token(request.headers()) {
        None => false,
        Some(token) => match session::lookup(db::pool(), &token).await {
            Ok(user) => user.is_some_and(|u| u.xem_thu),
            Err(e) => {
                eprintln!("Lỗi kiểm tra phiên đăng nhập: {e}");
                return (StatusCode::SERVICE_UNAVAILABLE, "ServerError|Lỗi hệ thống, vui lòng thử lại sau.").into_response();
            }
        },
    };
    if !dang_xem {
        return next.run(request).await;
    }
    if path.starts_with("/api/") {
        // Đúng dạng lỗi của server function để giao diện hiện nguyên câu
        return (StatusCode::FORBIDDEN, format!("ServerError|{CAU_CHAN}")).into_response();
    }
    if la_xuat_file(path) {
        let html = format!("<!doctype html><html lang=\"vi\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>Đang xem thử</title><p>{CAU_CHAN}</p><p><a href=\"/\">Về Trang chủ</a></p></html>");
        return (StatusCode::FORBIDDEN, [(header::CONTENT_TYPE, "text/html; charset=utf-8")], html).into_response();
    }
    (StatusCode::FORBIDDEN, [(header::CONTENT_TYPE, "application/json")], serde_json::json!({ "ok": false, "message": CAU_CHAN }).to_string()).into_response()
}

/// Bắt đầu xem thử. `Err(Ok(câu báo))` = không được phép, `Err(Err(..))` = lỗi database.
pub async fn bat_dau(pool: &PgPool, token: &str, me: &AuthUser, me_la_goc: bool, id: Uuid) -> Result<(), Result<&'static str, sqlx::Error>> {
    if me.xem_thu {
        return Err(Ok(CAU_CHAN));
    }
    if me.id == id {
        return Err(Ok("Đây là tài khoản của chính bạn."));
    }
    let mut tx = pool.begin().await.map_err(Err)?;
    let dich: Option<(String, String)> = sqlx::query_as("SELECT username, role FROM users WHERE id = $1 AND is_active AND deleted_at IS NULL")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(Err)?;
    let Some((ten, vai)) = dich else {
        return Err(Ok("Không tìm thấy tài khoản, hoặc tài khoản đang khóa."));
    };
    // Admin thường xem như admin gốc sẽ thấy cả phần chỉ dành cho admin gốc
    if vai == "ADMIN" && !me_la_goc && crate::api::auth::root_name_matches(std::env::var("ADMIN_USERNAME").ok().as_deref(), &ten) {
        return Err(Ok("Chỉ admin gốc xem được màn hình của admin gốc."));
    }
    dat(&mut tx, token, Some(id)).await.map_err(Err)?;
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) VALUES ($1, 'user', $2, 'UPDATE', $3)")
        .bind(me.id)
        .bind(id)
        .bind(format!("Xem thử như tài khoản {ten} (chỉ xem)"))
        .execute(&mut *tx)
        .await
        .map_err(Err)?;
    tx.commit().await.map_err(Err)?;
    session::clear_cache();
    Ok(())
}

pub async fn thoat(pool: &PgPool, token: &str) -> Result<(), sqlx::Error> {
    dat(&mut *pool.acquire().await?, token, None).await?;
    session::clear_cache();
    Ok(())
}

async fn dat(c: &mut sqlx::PgConnection, token: &str, id: Option<Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sessions SET xem_thu_id = $2 WHERE token_hash = encode(sha256(convert_to($1, 'UTF8')), 'hex')").bind(token).bind(id).execute(c).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::auth::users::Role;

    #[test]
    fn duong_nao_bi_chan() {
        for (m, p) in [
            (Method::POST, "/api/maintenance/create_equipment123456"),
            (Method::GET, "/api/maintenance/create_equipment123456"),
            (Method::POST, "/api/xem_thu_bat77"),
            (Method::POST, "/api/ham_moi_chua_khai_bao1"),
            (Method::POST, "/sua-chua/anh"),
            (Method::GET, "/export/equipment"),
            (Method::GET, "/ho-so/xuat"),
            (Method::GET, "/tool/ma-qr/anh"),
            (Method::POST, "/tool/ma-qr/tai"),
            (Method::POST, "/equipment/anh"),
        ] {
            assert!(co_the_ghi(&m, p), "{m} {p} phải bị chặn");
        }
        for (m, p) in [
            (Method::POST, "/api/maintenance/list_equipment123456"),
            (Method::POST, "/api/current_user9"),
            (Method::POST, "/api/xem_thu_thoat5"),
            (Method::GET, "/sua-chua"),
            (Method::GET, "/equipment/anh/1"),
            (Method::GET, "/pkg/app.wasm"),
        ] {
            assert!(!co_the_ghi(&m, p), "{m} {p} phải được đi");
        }
    }

    #[tokio::test]
    async fn phien_xem_thu() {
        // Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch)
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return };
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(2).connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
        db::run_migrations(&pool).await.unwrap();
        let them = |ten: &'static str, vai: &'static str, tam: bool| {
            sqlx::query_scalar::<_, Uuid>("INSERT INTO users (username, full_name, password_hash, role, must_change_password) VALUES ($1, $1, 'x', $2, $3) RETURNING id").bind(ten).bind(vai).bind(tam)
        };
        let a = them("admin_xt", "ADMIN", false).fetch_one(&pool).await.unwrap();
        let b = them("nguoi_xem_xt", "VIEWER", true).fetch_one(&pool).await.unwrap();
        let (t, khac) = (session::create(&pool, a).await.unwrap(), session::create(&pool, a).await.unwrap());
        let ai = |t: String| { let pool = pool.clone(); async move { session::lookup(&pool, &t).await.unwrap().unwrap() } };

        let me = ai(t.clone()).await;
        assert!(!me.xem_thu);
        assert!(matches!(bat_dau(&pool, &t, &me, true, a).await, Err(Ok(_))), "không xem thử chính mình");
        bat_dau(&pool, &t, &me, true, b).await.unwrap();
        let xem = ai(t.clone()).await;
        assert_eq!((xem.id, xem.role, xem.xem_thu, xem.must_change_password), (b, Role::Viewer, true, false));
        assert!(!ai(khac.clone()).await.xem_thu, "thiết bị khác của Admin không đổi");
        assert!(matches!(bat_dau(&pool, &t, &xem, true, a).await, Err(Ok(_))), "đang xem thử thì không xem tiếp người khác");
        let nk: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE user_id = $1 AND entity_id = $2").bind(a).bind(b).fetch_one(&pool).await.unwrap();
        assert_eq!(nk, 1, "nhật ký ghi tên Admin");

        // Tài khoản bị khóa giữa chừng: vẫn là chế độ chỉ xem, không lặng lẽ trở lại quyền Admin
        sqlx::query("UPDATE users SET is_active = false WHERE id = $1").bind(b).execute(&pool).await.unwrap();
        session::clear_cache();
        assert!(ai(t.clone()).await.xem_thu);
        // Admin bị hạ quyền thì hết xem thử
        sqlx::query("UPDATE users SET role = 'EDITOR' WHERE id = $1").bind(a).execute(&pool).await.unwrap();
        session::clear_cache();
        let ha = ai(t.clone()).await;
        assert_eq!((ha.id, ha.xem_thu), (a, false));

        thoat(&pool, &t).await.unwrap();
        assert_eq!(ai(t).await.id, a);
    }
}
