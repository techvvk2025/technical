//! Canh ranh giới của gói NĂNG LƯỢNG (`src/nang_luong`).
//!
//! Mục đích: sửa hay thêm module khác (Bảo trì, Cài đặt, trang chủ...) không làm hỏng Năng Lượng, và ngược lại.
//! Test này chỉ đọc mã nguồn, không cần cơ sở dữ liệu. Test hỏng nghĩa là có chỗ đã với vào bên trong gói hoặc gói
//! đã bám thêm vào một module bên ngoài; hãy sửa cho đúng ranh giới, hoặc (nếu cố ý) cập nhật danh sách trắng dưới đây
//! và ghi lý do ở dòng thêm vào.
use std::fs;
use std::path::{Path, PathBuf};

/// Các "cửa" duy nhất mà module khác được dùng (khớp `src/nang_luong/mod.rs`).
const DOORS: [&str; 6] = ["api", "cot", "pages", "ui", "http", "sync"];

/// Phần còn lại của ứng dụng mà gói Năng Lượng được phép dùng (đường dẫn `crate::<nhóm>::<module>`).
/// Muốn bám thêm vào module khác phải thêm dòng ở đây, để việc đó là có chủ ý.
const ALLOWED_OUTWARD: [&str; 25] = [
    "api::equipment",      // kết quả một lần lưu (MutationResult)
    "components::modal",   // cửa sổ Thêm ngày / Sửa
    "components::toast",   // báo đã lưu
    "server::ghi_sheet",   // hàng chờ và lệnh ghi lên Google Sheet
    "state::FeaturesContext", // nút theo quyền
    "api::auth",           // người dùng của yêu cầu hiện tại
    "api::export",         // tham số ghi nhật ký tải file
    "api::import",         // một dòng lỗi của Sheet
    "api::sheet_sources",  // báo cáo khớp cột
    "api::sheet_sync",     // kết quả đồng bộ dùng chung với hộp thoại Đồng bộ app
    "components::format",  // số nguyên kiểu Việt Nam
    "components::ui",      // khung trang, ô chọn kỳ, nút Xuất
    "server::auth",        // phiên đăng nhập (tải file)
    "server::auto_plan",   // hôm nay theo giờ Việt Nam
    "server::databases",   // nhóm dữ liệu nằm ở database nào + quyền ghi
    "server::db",
    "server::export",      // ghi file Excel, CSV
    "server::import",      // mã lỗi, làm sạch chữ
    "server::sheet_sources",
    "server::sheet_sync",  // so tiêu đề, đọc ngày, mã lỗi
    "server::sheets",      // đọc Google Sheet
    "server::source_issues",
    "server::sync_lock",
    "server::sync_schedule",
    "state::UserContext",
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

/// Mọi tên đứng ngay sau `prefix` (ví dụ sau `nang_luong::`); hiểu cả dạng nhóm `{a, b::c}`.
fn names_after(line: &str, prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find(prefix) {
        // phải là đầu một đường dẫn, không phải đuôi của tên khác (vd `my_nang_luong::`)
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
fn the_package_exposes_only_its_doors() {
    let text = fs::read_to_string(root().join("src/nang_luong/mod.rs")).unwrap();
    let mut pub_mods: Vec<String> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub mod "))
        .map(|r| r.trim_end_matches([' ', '{', ';']).to_string())
        .collect();
    pub_mods.sort();
    let mut want: Vec<String> = DOORS.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(pub_mods, want, "src/nang_luong/mod.rs chỉ được có `pub mod` của các cửa");
}

#[test]
fn outside_code_only_uses_the_doors() {
    let mut files = Vec::new();
    rs_files(&root().join("src"), &mut files);
    rs_files(&root().join("tests"), &mut files);
    let inside = root().join("src").join("nang_luong");
    let me = root().join("tests").join("nang_luong_isolation.rs");
    let mut problems = Vec::new();
    for f in files.iter().filter(|f| !f.starts_with(&inside) && **f != me) {
        for (n, line) in code_lines(f) {
            for name in names_after(&line, "nang_luong::") {
                if !DOORS.contains(&name.as_str()) {
                    problems.push(format!(
                        "{}:{n}: dùng `nang_luong::{name}`, chỉ được dùng các cửa {DOORS:?}",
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
    rs_files(&root().join("src").join("nang_luong"), &mut files);
    assert!(files.len() >= 8, "đọc được quá ít file của gói: {}", files.len());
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
                if group == "nang_luong" || group.is_empty() {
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
