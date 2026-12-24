#![cfg(feature = "ssr")]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Tự kiểm tra bên trong hàm (đăng nhập, đăng xuất, đổi mật khẩu, thông tin người dùng hiện tại;
/// `db_schema_warning` tự kiểm Admin và trả `None` cho người khác thay vì báo lỗi).
const SELF_CHECKED: &[&str] = &["current_user", "xem_thu_thoat", "login", "logout", "change_password", "setup_first_password", "db_schema_warning", "am_root_admin",
    "mua_hien_tai", // công khai: trang đăng nhập cần câu chúc theo mùa; không trả dữ liệu nào của app
];

/// Mọi người dùng đã đăng nhập (kể cả Viewer): chỉ ĐỌC dữ liệu.
const USER: &[&str] = &[
    "list_equipment",
    "equipment_filter_options",
    "get_equipment_detail",
    "equipment_qr",
    "current_month",
    "annual_page",
    "annual_filter_options",
    "monthly_page",
    "monthly_filter_options",
    "maintenance_overview",
    "maintenance_summary",
    "history_page",
    "history_filter_options",
    "repair_page",
    "repair_filter_options",
    "equipment_maintenance_log",
    "my_apps",
    "my_features",
    "home_recent_activity",
    "period_years",
    "can_xu_ly",
    "bong_bong_so",    // chỉ đọc và ghi mốc xem của chính người gọi
    "mua_tat_rieng",   // ghi duy nhất cột tắt giao diện theo mùa của chính người gọi
    // Tool hỗ trợ: quyền `tool.dlc` do lớp `guard` kiểm theo tên hàm
    // Chuyển đổi dữ liệu: chỉ sửa bản nháp của chính người gọi; ghi ra bảng thì `tool_cd_chay` kiểm thêm `tool.cd_ghi`
    "tool_cd_mo",
    "tool_cd_them_sheet",
    "tool_cd_email", // chỉ email của tài khoản dịch vụ, không có khóa
    "tool_cd_cac_bang",
    "tool_cd_them_bang",
    "tool_cd_lam",
    "tool_cd_khop",
    "tool_cd_so",
    "tool_cd_ke",
    "tool_cd_chay",
    "tool_cd_lich_su",
    "tool_cd_mot_lan",
    // Tạo mã QR code: chỉ đọc; quyền `tool.qr` do lớp `guard` kiểm
    "tool_qr_mau",
    "tool_qr_mot",
    "tool_qr_ma",
    "tool_qr_ma_het",
    "tool_qr_xem",
    "tool_qr_ls_ban",
    "tool_qr_ls_quet",
    "tool_qr_ls_in",
    // Đổi ID thiết bị: chỉ đọc; quyền `tool.doi_ma` do lớp `guard` kiểm
    "tool_dm_trang",
    "tool_dm_xem",
    "tool_dm_lich_su",
    "tool_dm_mot_lan",
    "quet_qr", // ai đăng nhập cũng quét được; chỉ ghi lịch sử quét của chính người gọi, form trả về theo quyền
    "tool_dlc_danh_sach",
    "tool_dlc_so_sanh",
    "tool_dlc_lich_su",
    "tool_dlc_mot_lan",
    "tool_dlc_mot_muc",
    "tool_dlc_trung",
    "save_card_order", // ghi duy nhất cột thứ tự thẻ của chính người gọi
];

/// Editor và Admin: GHI dữ liệu bảo trì.
const EDITOR: &[&str] = &[
    "create_equipment",
    "update_equipment",
    "hide_equipment",
    "delete_history_entry",
    "delete_repair_entry",
    "remove_equipment_photo",
    "tool_cd_tra_lai",  // quyền `tool.cd_ghi` do lớp `guard` kiểm
    "tool_dlc_khoi_phuc", // quyền `tool.dlc_sua` do lớp `guard` kiểm
    "tool_dlc_tra_ve",
    "tool_dlc_theo_ban_nay",
    "tool_dlc_sua_muc",
    "tool_dlc_xoa_muc",
    // quyền `tool.qr_sua` do lớp `guard` kiểm
    "tool_qr_bang",
    "tool_qr_nguon",
    "tool_qr_kiem",
    "tool_qr_luu",
    "tool_qr_xoa",
    "tool_qr_doc_lai",
    // Đổi ID thiết bị: chỉ sửa bảng đang soạn của chính người gọi
    "tool_dm_sua",
    "tool_dm_goi_y",
    "tool_dm_bo_het",
    "tool_dm_sheet",
    "tool_dlc_dong_bo", // quyền `tool.dlc_sync` do lớp `guard` kiểm
];

/// Mọi người dùng đã đăng nhập, nhưng hàm GHI chỉ chạy khi đúng dòng ở Cài đặt ứng dụng bật cho người đó
/// (`feature_allowed`), không cần ngoại lệ trên vai trò: "Sửa chữa thiết bị" (người dùng chọn 1b).
const USER_BY_FEATURE: &[(&str, &str)] =
    &[
        ("repair_device_options", "maintenance.repair_add"),
        ("add_repair_entry", "maintenance.repair_add"),
        ("history_device_options", "maintenance.history_add"), // L041
        ("add_history_entry", "maintenance.history_add"),
    ];

/// Hàm EDITOR còn phải kiểm đúng dòng của nó ở Cài đặt ứng dụng (3a: "Xóa lần sửa chữa").
const EDITOR_FEATURE: &[(&str, &str)] = &[("delete_repair_entry", "maintenance.repair_delete")];

/// Chỉ Admin: người dùng, nhập dữ liệu, nhật ký.
const ADMIN: &[&str] = &[
    "tool_dm_chay",
    "tool_dm_lam_tiep",
    "tool_dm_tra_lai",
    "tool_cd_cho_ghi",
    "dlc_danh_sach",
    "dlc_luu_danh_sach",
    "dlc_doc_thu",
    "dlc_xem_truoc",
    "dlc_luu_nguon",
    "dlc_nguon",
    "dlc_muc",
    "dlc_luu_muc",
    "dlc_xoa_muc",
    "preview_common_sync",
    "commit_common_sync",
    "list_accounts",
    "create_account",
    "update_account",
    "set_account_active",
    "delete_account",
    "reset_account_password",
    "list_audit_actors",
    "list_audit_log",
    "list_export_log",
    "unlock_account_login",
    "list_login_log",
    "list_google_keys",
    "google_app_keys",
    "list_sheet_sources",
    "create_sheet_source",
    "update_sheet_source",
    "set_sheet_source_active",
    "set_sheet_source_interval",
    "delete_sheet_source",
    "test_sheet_source",
    "sheet_source_issues",
    "sheet_cho_duyet",
    "sheet_duyet_ghi",
    "sheet_bo_thay_doi",
    "sheet_ghi_lai",
    "preview_sheet_sync",
    "commit_sheet_sync",
    "list_apps_admin",
    "can_xu_ly_cai_dat",
    "can_xu_ly_luu",
    "bong_bong_nguoi_nhan",
    "bong_bong_luu",
    "mua_cai_dat",
    "mua_bat_chung",
    "mua_luu",
    "mua_xoa",
    "set_app_enabled",
    "set_app_roles", "set_feature_enabled", "set_feature_roles",
    "list_departments",
    "create_department",
    "update_department",
    "set_department_active",
    "delete_department",
    "set_account_department",
    "set_feature_departments",
    "set_feature_override",
    "list_feature_overrides",
    "preview_features_of",
    "xem_thu_bat",
];

/// Chỉ admin gốc (tài khoản trùng ADMIN_USERNAME): tab Quản trị › Nguồn dữ liệu › Cài đặt (A–E).
const ROOT: &[&str] = &[
    "preview_google_key",
    "add_google_key",
    "replace_google_key",
    "rename_google_key",
    "set_default_google_key",
    "delete_google_key",
    "check_google_key",
    "set_app_google_key",
    "list_databases",
    "preview_database",
    "add_database",
    "rename_database",
    "delete_database",
    "check_database",
    "set_database_timeout",
    "list_data_groups",
    "rename_data_group",
    "data_transfer_status",
    "transfer_preview",
    "start_data_transfer",
    "retry_data_transfer",
    "old_copy_info",
    "delete_old_copy",
];

/// Người đã đăng nhập; quyền trưởng bộ phận do chính hàm kiểm trong cơ sở dữ liệu (không dựa vào phiên).
const HEAD: &[&str] = &["my_department", "head_candidates", "head_add_member", "head_remove_member"];

struct ServerFn {
    name: String,
    file: String,
    body: String,
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Tìm mọi hàm `#[server]` trong src/api và Tool hỗ trợ. Thân hàm kết thúc ở dòng chỉ có một dấu `}` sát lề trái.
fn read_server_functions() -> Vec<ServerFn> {
    let dir = manifest_dir().join("src").join("api");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("Không mở được {}: {e}", dir.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.extension().map(|e| e == "rs").unwrap_or(false))
        .collect();
    files.push(manifest_dir().join("src/tool/api.rs"));
    files.sort();

    let mut found = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path).expect("không đọc được file");
        let lines: Vec<&str> = text.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            if lines[i].trim_start().starts_with("#[server") {
                let mut j = i + 1;
                while j < lines.len() && !lines[j].contains("pub async fn ") {
                    j += 1;
                }
                assert!(j < lines.len(), "Không tìm thấy hàm sau #[server] ở {}", path.display());
                let name = lines[j]
                    .split("pub async fn ")
                    .nth(1)
                    .and_then(|rest| rest.split('(').next())
                    .expect("không đọc được tên hàm")
                    .trim()
                    .to_string();
                let mut k = j;
                while k < lines.len() && lines[k] != "}" {
                    k += 1;
                }
                found.push(ServerFn {
                    name,
                    file: path.file_name().unwrap().to_string_lossy().to_string(),
                    body: lines[j..=k.min(lines.len() - 1)].join("\n"),
                });
                i = k;
            }
            i += 1;
        }
    }
    found
}

#[test]
fn every_server_function_is_classified_and_guarded() {
    let found = read_server_functions();

    let classified: Vec<&str> = SELF_CHECKED
        .iter()
        .chain(USER)
        .chain(EDITOR)
        .chain(ADMIN)
        .chain(ROOT)
        .chain(HEAD)
        .copied()
        .chain(USER_BY_FEATURE.iter().map(|(f, _)| *f))
        .collect();
    let expected: BTreeSet<&str> = classified.iter().copied().collect();
    assert_eq!(expected.len(), classified.len(), "Một hàm bị xếp vào hai mức quyền");

    let names: BTreeSet<&str> = found.iter().map(|f| f.name.as_str()).collect();
    let unclassified: Vec<&&str> = names.difference(&expected).collect();
    assert!(
        unclassified.is_empty(),
        "Hàm server CHƯA được phân loại quyền: {unclassified:?}. Hãy gọi require_user/require_editor/require_admin \
         ở dòng đầu hàm, rồi thêm tên hàm vào đúng danh sách trong tests/security_audit.rs"
    );
    let missing: Vec<&&str> = expected.difference(&names).collect();
    assert!(missing.is_empty(), "Danh sách có hàm không còn tồn tại (đổi tên?): {missing:?}");

    for f in &found {
        let name = f.name.as_str();
        let guard = if ROOT.contains(&name) {
            Some("require_root_admin().await")
        } else if ADMIN.contains(&name) {
            Some("require_admin().await")
        } else if EDITOR.contains(&name) {
            Some("require_editor().await")
        } else if USER.contains(&name) || HEAD.contains(&name) || USER_BY_FEATURE.iter().any(|(f, _)| *f == name) {
            Some("require_user().await")
        } else {
            None
        };
        if let Some(guard) = guard {
            assert!(
                f.body.contains(guard),
                "Hàm `{name}` trong {} PHẢI gọi `{guard}` (mức quyền đã khai báo)",
                f.file
            );
        }
    }

    // Các hàm tự kiểm tra: đảm bảo những lớp bảo vệ quan trọng không bị lỡ tay gỡ mất
    let body_of = |name: &str| found.iter().find(|f| f.name == name).map(|f| f.body.as_str()).unwrap_or("");
    for (name, key) in USER_BY_FEATURE.iter().chain(EDITOR_FEATURE) {
        let check = format!("feature_allowed(&user, \"{key}\").await");
        assert!(body_of(name).contains(&check), "Hàm `{name}` PHẢI gọi `{check}` (quyền theo dòng ở Cài đặt ứng dụng)");
        assert!(
            maintenance_dashboard::apps::FEATURE_FNS.contains(&(*name, *key)),
            "Hàm `{name}` phải có trong FEATURE_FNS với khóa {key}"
        );
    }
    assert!(body_of("db_schema_warning").contains("require_admin().await"), "db_schema_warning chỉ được lộ cho Admin");
    assert!(body_of("login").contains("throttle::check"), "login phải kiểm tra khóa tạm");
    assert!(body_of("login").contains("throttle::record"), "login phải ghi lần thử");
    // Public like `login` (no session yet): the body delegates to `first_password::attempt`, which owns the throttle
    assert!(body_of("setup_first_password").contains("first_password::attempt"), "setup_first_password phải đi qua first_password::attempt");
    assert!(!body_of("setup_first_password").contains("println!") && !body_of("setup_first_password").contains("eprintln!"), "setup_first_password không được log");
    let fp = std::fs::read_to_string("src/server/auth/first_password.rs").expect("đọc first_password.rs");
    assert!(fp.contains("throttle::check"), "first_password::attempt phải kiểm tra khóa tạm");
    assert!(fp.contains("throttle::record_ip_failure"), "lần đặt thất bại phải chỉ tính theo IP");
    assert!(!fp.contains("throttle::record(pool, &attempted, ip, false)"), "lần đặt thất bại không được tính theo tên");
    assert!(!fp.contains("println!") && !fp.contains("eprintln!") && !fp.contains("tracing::"), "first_password không được log");
    let us = std::fs::read_to_string("src/server/auth/users.rs").expect("đọc users.rs");
    let sfp = us.split("pub async fn set_first_password").nth(1).expect("phải có set_first_password");
    let sfp = sfp.split("pub async fn find_user_id").next().unwrap();
    let (pending, hash) = (sfp.find("first_password_pending"), sfp.find("hash_password("));
    assert!(pending.is_some() && hash.is_some() && pending < hash, "set_first_password phải kiểm first_password_pending trước khi băm");
    assert!(
        body_of("change_password").contains("throttle::check"),
        "change_password phải giới hạn số lần sai"
    );
    assert!(body_of("change_password").contains("session::lookup"), "change_password phải kiểm tra phiên");
    // current_user và require_user đều đi qua `request_user`, nơi duy nhất quyết định "đã đăng nhập chưa":
    // dùng kết quả middleware đã tra cho yêu cầu này, nếu không có thì tra database theo cookie.
    assert!(body_of("current_user").contains("request_user()"), "current_user phải kiểm tra phiên (qua request_user)");
    let auth_src = std::fs::read_to_string("src/api/auth.rs").expect("đọc src/api/auth.rs");
    let ru = auth_src.split("pub async fn request_user").nth(1).expect("phải có request_user");
    let ru = ru.split("pub async fn require_user").next().unwrap();
    assert!(ru.contains("session::lookup"), "request_user phải tra phiên trong database khi middleware chưa tra");
    assert!(ru.contains("RequestUser"), "request_user phải đọc RequestUser do middleware đặt");
    // Admin gốc: phải là Admin trước (require_admin) rồi mới so tên với ADMIN_USERNAME
    let rr = auth_src.split("pub async fn require_root_admin").nth(1).expect("phải có require_root_admin");
    let rr = rr.split("\n}").next().unwrap();
    assert!(rr.contains("require_admin().await") && rr.contains("is_root_admin("), "require_root_admin phải gọi require_admin rồi is_root_admin");
    assert!(body_of("am_root_admin").contains("request_user()"), "am_root_admin phải kiểm tra phiên (qua request_user)");
    let mw = std::fs::read_to_string("src/server/auth/middleware.rs").expect("đọc middleware.rs");
    assert!(
        mw.contains("RequestUser(u)") && mw.contains("session::lookup"),
        "require_login phải tự tra phiên rồi mới đặt RequestUser (client không thể tự đặt extension)"
    );

    println!("Đã kiểm tra {} hàm server", found.len());
}

#[test]
fn main_layers_are_in_the_right_order() {
    let main = fs::read_to_string(manifest_dir().join("src").join("main.rs")).expect("không đọc được main.rs");

    let login_layer = main
        .find(".layer(middleware::from_fn(require_login))")
        .expect("main.rs thiếu lớp require_login");
    let security_layer = main
        .find(".layer(middleware::from_fn(security_layer))")
        .expect("main.rs thiếu lớp security_layer");
    assert!(security_layer > login_layer, "security_layer phải là lớp NGOÀI CÙNG (đặt sau require_login)");

    // Mọi route đều phải được khai báo TRƯỚC lớp đăng nhập, nếu không sẽ không được bảo vệ
    for marker in [".route(", ".route_service(", ".nest_service(", ".leptos_routes(", ".fallback("] {
        if let Some(last) = main.rfind(marker) {
            assert!(last < login_layer, "`{marker}` nằm SAU lớp require_login nên không được bảo vệ");
        }
    }
    assert!(
        main.contains("into_make_service_with_connect_info"),
        "main.rs phải bật ConnectInfo để biết địa chỉ IP"
    );
}

#[test]
fn secrets_and_data_are_git_ignored() {
    let ignore = fs::read_to_string(manifest_dir().join(".gitignore")).expect("không đọc được .gitignore");
    let lines: Vec<&str> = ignore.lines().map(str::trim).collect();
    for needed in [".env", "data/"] {
        assert!(lines.contains(&needed), ".gitignore phải có dòng `{needed}`");
    }
}
/// CHECKS-CC-DC (`src/event_visual/api/ccdc.rs`): mọi hàm server phải đăng nhập (`require_user`) rồi đi vào
/// `server::ccdc`, nơi MỌI hàm đọc quyền 9a (`quyen_cua`) trước khi đọc hay ghi dữ liệu.
#[test]
fn ccdc_functions_check_login_and_department_rights() {
    let api = fs::read_to_string(manifest_dir().join("src/event_visual/api/ccdc.rs")).expect("đọc api/ccdc.rs");
    let mut n = 0;
    for part in api.split("#[server(").skip(1) {
        let body = part.split("\n}\n").next().unwrap();
        let name = body.split("pub async fn ").nth(1).and_then(|r| r.split('(').next()).unwrap_or("?");
        assert!(part.starts_with("prefix = \"/api/events\")"), "{name}: phải có prefix /api/events");
        assert!(body.contains("crate::api::auth::require_user().await?"), "{name}: phải gọi require_user ở đầu hàm");
        assert!(body.contains(&format!("crate::{}::server::ccdc::", "event_visual")), "{name}: thân hàm phải ở server::ccdc");
        n += 1;
    }
    assert_eq!(n, 14, "số hàm server CHECKS-CC-DC");
    let srv = fs::read_to_string(manifest_dir().join("src/event_visual/server/ccdc/mod.rs")).expect("đọc server/ccdc/mod.rs");
    for f in [
        "so_luong", "cai_dat", "luu_danh_muc", "xoa_thiet_bi", "luu_tieu_chuan", "luu_sanh", "nguoi_sua",
        "luu_loai_su_kien", "luu_cach_tinh", "luu_he_so", "luu_tu_khoa", "luu_nhom", "xac_nhan_doi_ma",
    ] {
        let body = srv.split(&format!("pub async fn {f}(")).nth(1).unwrap_or_else(|| panic!("thiếu {f}"));
        let body = body.split("\n}\n").next().unwrap();
        assert!(body.contains("quyen_cua(user).await?"), "{f}: phải đọc quyền 9a trước");
    }
    let xe = srv.split("pub async fn xuat_excel(").nth(1).unwrap().split("\n}\n").next().unwrap();
    assert!(xe.contains("so_luong(user, q).await?"), "xuat_excel phải đi qua so_luong (đã kiểm quyền)");
}

/// Hồ sơ › Hướng dẫn vận hành (`src/ho_so/huong_dan/`): quyền "Hướng dẫn vận hành" và "Thêm hướng dẫn".
/// Mỗi hàm server tự kiểm đăng nhập/vai trò rồi tính năng; đường tải file lên kiểm phiên, vai trò và tính năng.
#[test]
fn ho_so_guide_functions_check_login_role_and_feature() {
    let api = fs::read_to_string(manifest_dir().join("src/ho_so/huong_dan/api.rs")).expect("đọc huong_dan/api.rs");
    let srv = fs::read_to_string(manifest_dir().join("src/ho_so/huong_dan/server.rs")).expect("đọc huong_dan/server.rs");
    let body = |text: &str, f: &str| text.split(&format!("pub async fn {f}(")).nth(1).unwrap_or_else(|| panic!("thiếu {f}")).split("\n}\n").next().unwrap().to_string();
    let mut n = 0;
    for part in api.split("#[server(").skip(1) {
        let name = part.split("pub async fn ").nth(1).and_then(|r| r.split('(').next()).unwrap_or("?").to_string();
        let b = body(&api, &name);
        let (guard, inner, key) = match name.as_str() {
            "hoso_hd_list" => ("auth::viewer().await?", "list", "hoso.guide"),
            "hoso_hd_file" => ("auth::viewer().await?", "file", "hoso.guide"),
            "hoso_hd_options" => ("auth::editor().await?", "options", "hoso.guide_add"),
            other => panic!("hàm server mới chưa được kiểm quyền: {other}"),
        };
        assert!(part.starts_with("prefix = \"/api/hoso\")"), "{name}: phải có prefix /api/hoso");
        assert!(b.contains(guard), "{name}: phải gọi {guard}");
        assert!(body(&srv, inner).contains(&format!("require_feature(user, \"{key}\").await?")), "{inner}: phải kiểm tính năng {key}");
        assert!(maintenance_dashboard::apps::FEATURE_FNS.contains(&(name.as_str(), key)), "{name} phải có trong FEATURE_FNS với {key}");
        n += 1;
    }
    assert_eq!(n, 3, "số hàm server Hướng dẫn vận hành");
    let h = body(&srv, "add_handler");
    assert!(h.contains("http_user(&headers).await"), "add_handler phải kiểm phiên");
    assert!(h.contains("user.role.can_edit()") && h.contains("feature_allowed(&user, \"hoso.guide_add\")"), "add_handler phải kiểm vai trò và tính năng hoso.guide_add");
    assert_eq!(maintenance_dashboard::apps::feature_for_path("/ho-so/huong-dan/them"), Some("hoso.guide_add"));
}

/// Hai đường dẫn Hồ sơ không gắn tính năng ở `apps.rs` (hai quyền dùng chung) phải tự kiểm trước khi đụng tới Google;
/// xuất file ở mọi ứng dụng tự kiểm quyền XEM của đúng trang (E1: xuất đi kèm quyền xem).
#[test]
fn shared_paths_and_exports_check_rights_themselves() {
    let read = |p: &str| fs::read_to_string(manifest_dir().join(p)).unwrap_or_else(|_| panic!("đọc {p}"));
    let body = |text: &str, f: &str| text.split(&format!("async fn {f}(")).nth(1).unwrap_or_else(|| panic!("thiếu {f}")).split("\n}\n").next().unwrap().to_string();
    let before = |b: &str, a: &str, z: &str| {
        let (i, j) = (b.find(a).unwrap_or_else(|| panic!("thiếu {a}")), b.find(z).unwrap_or_else(|| panic!("thiếu {z}")));
        assert!(i < j, "{a} phải đứng trước {z}");
    };
    let h = read("src/ho_so/server/http.rs");
    before(&body(&h, "file_handler"), "can_open_file(&user)", "Google::connect()");
    before(&body(&h, "add_handler"), "add_rights(&user)", "hang_cho::them(");
    before(&body(&read("src/ho_so/api.rs"), "hoso_add_options"), "add_rights(&user)", "service::add_options()");
    before(&body(&read("src/ho_so/server/xuat_file.rs"), "export_handler"), "\"hoso.view\"", "list_view(&user)");
    let e = body(&read("src/event_visual/server/xuat_file.rs"), "export_handler");
    assert!(e.contains("\"thang\" => \"events.month\"") && e.contains("\"tuan\" => \"events.week\""));
    before(&e, "feature_allowed(&user, feature)", "party_month(");
    before(&body(&read("src/server/export/http.rs"), "respond"), "dataset.view_feature()", "build(pool");
    before(&body(&read("src/event_visual/server/ccdc/mod.rs"), "xuat_excel"), "\"events.export\"", "so_luong(user, q)");
}

