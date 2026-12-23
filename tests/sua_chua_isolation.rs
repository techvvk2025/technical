//! Canh ranh giới của gói SỬA CHỮA (`src/sua_chua`).
//!
//! Mục đích: sửa hay thêm module khác (Bảo trì, Cài đặt, trang chủ...) không làm hỏng Sửa chữa, và ngược lại.
//! Test này chỉ đọc mã nguồn, không cần cơ sở dữ liệu. Test hỏng nghĩa là có chỗ đã với vào bên trong gói hoặc gói
//! đã bám thêm vào một module bên ngoài; hãy sửa cho đúng ranh giới, hoặc (nếu cố ý) cập nhật danh sách trắng dưới đây
//! và ghi lý do vào `read.md` mục "Gói SỬA CHỮA".
use std::fs;
use std::path::{Path, PathBuf};

/// Sáu "cửa" duy nhất mà module khác được dùng (khớp `src/sua_chua/mod.rs`).
const DOORS: [&str; 5] = ["api", "pages", "ui", "http", "sync"];

/// Phần còn lại của ứng dụng mà gói Sửa chữa được phép dùng (đường dẫn `crate::<nhóm>::<module>`).
/// Muốn bám thêm vào module khác phải thêm dòng ở đây, để việc đó là có chủ ý.
const ALLOWED_OUTWARD: [&str; 27] = [
    "apps::FEATURES", // chỉ trong test: mỗi kết quả phải có một quyền trong danh mục
    "apps::SUACHUA_NAME", // tên ứng dụng "MAINTENANCE REQUIRED" chỉ khai một chỗ: menu, trang chủ, tiêu đề trang dùng chung
    "api::export", // tham số đường dẫn và nhật ký của nút Xuất Excel / CSV
    "server::export", // ghi file Excel / CSV và nhật ký tải dữ liệu dùng chung
    "api::auth",   // người dùng của yêu cầu hiện tại (hàm server)
    "server::auth", // phiên đăng nhập và vai trò
    "server::db",   // kết nối database
    "server::databases", // Phần 2: database của nhóm Phiếu yêu cầu, bản sao tra cứu thiết bị, tên người (read.md 9k)
    "server::sheets", // khóa Service Account và token Google
    "server::google_keys", // khóa Google của ứng dụng này (đổi khóa thì bỏ token nhớ tạm)
    "server::sync_schedule", // đánh thức bộ lập lịch khi có việc mới
    "server::nguoi_ho_tro", // bộ phận kỹ thuật, bộ phận hỗ trợ (Bảo trì cũng dùng)
    "server::sync_schedule", // kiểm tra chu kỳ đồng bộ, người ghi nhật ký tự động
    "server::auto_plan", // "hôm nay" giờ Việt Nam (`today_vn`): kỳ lọc, thời hạn theo dõi
    "components::anh", // khung ảnh dùng chung: chọn, nén, gửi, dải ảnh, phóng to (read.md 9n)
    "components::equipment_table", // khung chờ và khung báo lỗi dùng chung
    "components::modal",
    "components::page",
    "components::ui", // ô kỳ Tháng/Quý + Năm, ô ngày dd/mm/yyyy, ngày `Day` dùng chung
    "components::toast",
    "state::feature_visible",
    "state::FeaturesContext",
    "state::UserContext",
    "sua_chua::api",
    "sua_chua::logic",
    "sua_chua::sheet_map",
    "sua_chua::server",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Các dòng không phải chú thích của một file.
fn code_lines(path: &Path) -> Vec<(usize, String)> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim_start().starts_with("//"))
        .map(|(i, l)| (i + 1, l.to_string()))
        .collect()
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Mọi tên đứng ngay sau `prefix` (ví dụ sau `sua_chua::`); hiểu cả dạng nhóm `{a, b::c}`.
fn names_after(line: &str, prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find(prefix) {
        // phải là đầu một đường dẫn, không phải đuôi của tên khác (vd `my_sua_chua::`)
        let before_ok = rest[..i].chars().last().map_or(true, |c| !is_ident(c));
        let after = &rest[i + prefix.len()..];
        if before_ok {
            if let Some(group) = after.strip_prefix('{') {
                let end = group.find('}').unwrap_or(group.len());
                for part in group[..end].split(',') {
                    let name: String = part.trim().chars().take_while(|c| is_ident(*c)).collect();
                    if !name.is_empty() {
                        out.push(name);
                    }
                }
            } else {
                let name: String = after.chars().take_while(|c| is_ident(*c)).collect();
                if !name.is_empty() {
                    out.push(name);
                }
            }
        }
        rest = after;
    }
    out
}

#[test]
fn the_package_exposes_only_its_four_doors() {
    let text = fs::read_to_string(root().join("src/sua_chua/mod.rs")).unwrap();
    let mut pub_mods: Vec<String> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub mod "))
        .map(|r| r.trim_end_matches([' ', '{', ';']).to_string())
        .collect();
    pub_mods.sort();
    let mut want: Vec<String> = DOORS.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(pub_mods, want, "src/sua_chua/mod.rs chỉ được có `pub mod` của năm cửa");
}

#[test]
fn outside_code_only_uses_the_doors() {
    let mut files = Vec::new();
    rs_files(&root().join("src"), &mut files);
    rs_files(&root().join("tests"), &mut files);
    let inside = root().join("src").join("sua_chua");
    let me = root().join("tests").join("sua_chua_isolation.rs");
    let mut problems = Vec::new();
    for f in files.iter().filter(|f| !f.starts_with(&inside) && **f != me) {
        for (n, line) in code_lines(f) {
            for name in names_after(&line, "sua_chua::") {
                if !DOORS.contains(&name.as_str()) {
                    problems.push(format!(
                        "{}:{n}: dùng `sua_chua::{name}`, chỉ được dùng các cửa {DOORS:?}",
                        f.strip_prefix(root()).unwrap().display()
                    ));
                }
            }
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn the_package_only_depends_on_allowed_modules() {
    let mut files = Vec::new();
    rs_files(&root().join("src").join("sua_chua"), &mut files);
    assert!(files.len() >= 12, "đọc được quá ít file của gói: {}", files.len());
    let mut problems = Vec::new();
    for f in &files {
        for (n, line) in code_lines(f) {
            let mut rest = line.as_str();
            while let Some(i) = rest.find("crate::") {
                let before_ok = rest[..i].chars().last().map_or(true, |c| !is_ident(c));
                let after = &rest[i + "crate::".len()..];
                rest = after;
                if !before_ok {
                    continue;
                }
                let group: String = after.chars().take_while(|c| is_ident(*c)).collect();
                if group == "sua_chua" || group.is_empty() {
                    continue;
                }
                let tail = after[group.len()..].strip_prefix("::").unwrap_or("");
                for module in names_after(&format!("X{}", tail), "X") {
                    let key = format!("{group}::{module}");
                    if !ALLOWED_OUTWARD.contains(&key.as_str()) {
                        problems.push(format!(
                            "{}:{n}: bám vào `crate::{key}` ngoài danh sách trắng",
                            f.strip_prefix(root()).unwrap().display()
                        ));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}


/// Mỗi hàm server của gói phải tự kiểm quyền bằng đúng một hàm của `server::auth`, và mức quyền khớp danh sách dưới đây
/// (Viewer: ai đăng nhập cũng gọi được, người xem thường bị giới hạn ở tầng dữ liệu; Editor: kỹ thuật; Worker: người đang giữ phiếu; Admin: quản trị).
#[test]
fn every_server_function_checks_its_role() {
    const VIEWER: &[&str] = &["suachua_list", "suachua_summary", "suachua_overview", "suachua_detail", "suachua_options", "suachua_search_devices", "suachua_badges", "suachua_report", "suachua_supplement", "suachua_parts_ready", "suachua_vendor_ready", "suachua_result"];
    const EDITOR: &[&str] = &["suachua_claim", "suachua_assignees", "suachua_assign", "suachua_result_decide"];
    // `suachua_result`: `repo.rs` kiểm ai giữ phiếu và quyền của từng kết quả (test `giao_phieu_va_duyet_ket_qua`, `quyen_tung_ket_qua`)
    const WORKER: &[&str] = &["suachua_release"];
    const ADMIN: &[&str] = &[
        "suachua_scrap_decide", "suachua_settings_get", "suachua_settings_save", "suachua_settings_check", "suachua_check_data", "suachua_sync_app", "suachua_sync_sheet", "suachua_category_save", "suachua_tech_department_get", "suachua_tech_department_save",
        "suachua_support_department_get", "suachua_support_department_save",
    ];
    let text = fs::read_to_string(root().join("src/sua_chua/api.rs")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut seen = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim_start().starts_with("#[server") {
            assert!(lines[i].contains("prefix = \"/api/suachua\""), "{}", lines[i]);
            let sig = lines[i + 1..].iter().find(|l| l.contains("async fn ")).unwrap();
            let name = sig.split("async fn ").nth(1).unwrap().split('(').next().unwrap().to_string();
            let mut body = String::new();
            for l in &lines[i + 1..] {
                body.push_str(l);
                body.push('\n');
                if *l == "}" {
                    break;
                }
            }
            let level = if VIEWER.contains(&name.as_str()) {
                "viewer"
            } else if EDITOR.contains(&name.as_str()) {
                "editor"
            } else if WORKER.contains(&name.as_str()) {
                "worker"
            } else if ADMIN.contains(&name.as_str()) {
                "admin"
            } else {
                panic!("hàm {name} chưa được xếp mức quyền trong test này");
            };
            let want = format!("server::auth::{level}().await");
            assert!(body.contains(&want), "{name}: phải gọi {want}");
            for other in ["viewer", "editor", "worker", "admin"] {
                if other != level {
                    assert!(!body.contains(&format!("server::auth::{other}().await")), "{name}: gọi nhầm mức {other}");
                }
            }
            seen.push(name);
        }
        i += 1;
    }
    assert_eq!(seen.len(), VIEWER.len() + EDITOR.len() + WORKER.len() + ADMIN.len(), "{seen:?}");
}

/// Hai đường dẫn HTTP của gói phải kiểm đăng nhập trước mọi việc khác.
#[test]
fn http_handlers_require_login_first() {
    let text = fs::read_to_string(root().join("src/sua_chua/server/http.rs")).unwrap();
    for f in ["pub async fn upload_handler", "pub async fn photo_handler"] {
        let at = text.find(f).unwrap();
        let body = &text[at..];
        let first = body.find("http_user(").expect("không thấy kiểm đăng nhập");
        assert!(first < 400, "{f}: kiểm đăng nhập phải nằm ngay đầu hàm");
    }
    let text = fs::read_to_string(root().join("src/sua_chua/server/xuat_file.rs")).unwrap();
    let body = &text[text.find("pub async fn export_handler").unwrap()..];
    let (login, view, read) = (body.find("http_user(").unwrap(), body.find("\"suachua.view\"").unwrap(), body.find("table(pool").unwrap());
    assert!(login < view && view < read, "xuất file: kiểm đăng nhập, rồi quyền xem, rồi mới đọc phiếu");
}
