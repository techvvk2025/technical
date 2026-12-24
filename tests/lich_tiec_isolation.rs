//! Canh ranh giới của gói LỊCH TIỆC (`src/event_visual`).
//!
//! Mục đích: sửa hay thêm module khác (Bảo trì, Cài đặt, trang chủ...) không làm hỏng Lịch tiệc, và ngược lại.
//! Test này chỉ đọc mã nguồn, không cần cơ sở dữ liệu. Test hỏng nghĩa là có chỗ đã với vào bên trong gói hoặc gói
//! đã bám thêm vào một module bên ngoài; hãy sửa cho đúng ranh giới, hoặc (nếu cố ý) cập nhật danh sách trắng dưới đây
//! và ghi lý do vào `read.md` mục "Gói LỊCH TIỆC".
use std::fs;
use std::path::{Path, PathBuf};

/// Sáu "cửa" duy nhất mà module khác được dùng (khớp `src/event_visual/mod.rs`).
const DOORS: [&str; 6] = ["api", "pages", "ui", "http", "sync", "khoi_dong"];

/// Phần còn lại của ứng dụng mà gói Lịch tiệc được phép dùng (đường dẫn `crate::<nhóm>::<module>`).
/// Muốn bám thêm vào module khác phải thêm dòng ở đây, để việc đó là có chủ ý.
const ALLOWED_OUTWARD: [&str; 19] = [
    "server::ma_thiet_bi", // cách viết tắt tên thành ID, đánh số tiếp
    "server::databases", // nhóm dữ liệu nằm ở database nào + quyền ghi (chỉ xem khi đang chuyển dữ liệu, Cài đặt › D)
    "api::auth",         // người dùng của yêu cầu hiện tại
    "api::sheet_sync",   // kiểu kết quả xem trước đồng bộ Google Sheet
    "components::app_header",
    "components::cards",
    "components::format",
    "components::ui",    // viên gạch dùng chung: LoadError/errors_visible (lỗi tải chỉ Admin thấy, TASK-132)
    "state::UserContext", // người dùng hiện tại để quyết định có hiện lỗi tải không (TASK-132)
    "api::export",       // định dạng file xuất dùng chung (Xuất Excel · CSV)
    "server::export",    // tạo file Excel / CSV và ghi nhật ký xuất
    "server::auth",      // đọc phiên đăng nhập cho đường dẫn PDF
    "server::db",        // kết nối cơ sở dữ liệu
    "server::sheet_sources", // khai báo nguồn Google Sheet
    "server::sheet_sync",    // khung đồng bộ dùng chung
    "server::source_issues", // lưu lỗi lượt đồng bộ của nguồn để hiện "Chi tiết lỗi" (TASK-182)
    "server::sync_lock",     // khoá đồng bộ dùng chung (số 5 = Banquet, TASK-148)
    "server::sync_schedule", // ghi nhận lần đồng bộ thủ công để lịch tự động tính tiếp
    "components::trinh_xem", // trình xem file trong app (xem phiếu BEO / layout toàn màn hình)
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

/// Mọi tên đứng ngay sau `prefix` (ví dụ sau `event_visual::`); hiểu cả dạng nhóm `{a, b::c}`.
fn names_after(line: &str, prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find(prefix) {
        // phải là đầu một đường dẫn, không phải đuôi của tên khác (vd `my_event_visual::`)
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
fn the_package_exposes_only_its_five_doors() {
    let text = fs::read_to_string(root().join("src/event_visual/mod.rs")).unwrap();
    let mut pub_mods: Vec<String> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub mod "))
        .map(|r| r.trim_end_matches([' ', '{', ';']).to_string())
        .collect();
    pub_mods.sort();
    let mut want: Vec<String> = DOORS.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(pub_mods, want, "src/event_visual/mod.rs chỉ được có `pub mod` của sáu cửa");
}

#[test]
fn outside_code_only_uses_the_doors() {
    let mut files = Vec::new();
    rs_files(&root().join("src"), &mut files);
    rs_files(&root().join("tests"), &mut files);
    let inside = root().join("src").join("event_visual");
    let me = root().join("tests").join("lich_tiec_isolation.rs");
    let mut problems = Vec::new();
    for f in files.iter().filter(|f| !f.starts_with(&inside) && **f != me) {
        for (n, line) in code_lines(f) {
            for name in names_after(&line, "event_visual::") {
                if !DOORS.contains(&name.as_str()) {
                    problems.push(format!(
                        "{}:{n}: dùng `event_visual::{name}`, chỉ được dùng các cửa {DOORS:?}",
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
    rs_files(&root().join("src").join("event_visual"), &mut files);
    assert!(files.len() >= 10, "đọc được quá ít file của gói: {}", files.len());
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
                if group == "event_visual" || group.is_empty() {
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

/// Mọi bộ chọn trong `public/event-visual.css` phải nằm trong `.event-visual`, vì file này nạp cho TOÀN ứng dụng:
/// một quy tắc trần như `h1 {}` hay `.btn {}` sẽ làm đổi giao diện Bảo trì.
#[test]
fn event_css_is_scoped_to_the_package() {
    let css = fs::read_to_string(root().join("public/event-visual.css")).unwrap();
    let mut clean = String::new();
    let mut rest = css.as_str();
    while let Some(i) = rest.find("/*") {
        clean.push_str(&rest[..i]);
        rest = match rest[i..].find("*/") {
            Some(j) => &rest[i + j + 2..],
            None => "",
        };
    }
    clean.push_str(rest);
    let mut stack: Vec<String> = Vec::new();
    let mut buf = String::new();
    let mut bad = Vec::new();
    let mut count = 0;
    for ch in clean.chars() {
        match ch {
            '{' => {
                let head = buf.trim().to_string();
                buf.clear();
                let in_frames = stack.iter().any(|h| h.starts_with("@keyframes") || h.starts_with("@font-face"));
                if !head.starts_with('@') && !in_frames {
                    for part in head.split(',') {
                        count += 1;
                        if !part.trim().starts_with(".event-visual") {
                            bad.push(part.trim().to_string());
                        }
                    }
                }
                stack.push(head);
            }
            '}' => {
                stack.pop();
                buf.clear();
            }
            ';' if stack.last().map_or(true, |h| h.starts_with('@')) => buf.clear(),
            _ => buf.push(ch),
        }
    }
    assert!(count > 100, "đọc được quá ít bộ chọn CSS: {count}");
    assert!(bad.is_empty(), "bộ chọn CSS không nằm trong .event-visual: {bad:?}");
}

/// Chiều ngược lại: CSS chung của ứng dụng (Tailwind) không được đụng vào lớp của Lịch tiệc.
#[test]
fn app_css_does_not_touch_the_package_classes() {
    let css = fs::read_to_string(root().join("style/tailwind.css")).unwrap();
    for marker in [".event-visual", ".lt-"] {
        assert!(!css.contains(marker), "style/tailwind.css không được nhắc tới `{marker}` (của gói Lịch tiệc)");
    }
}
