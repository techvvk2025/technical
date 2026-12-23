use leptos::prelude::*;
use leptos_router::components::Outlet;

use super::app_header::AppShell;
use crate::browser::hard_navigate;
use crate::state::UserContext;
use super::toast::ToastHost;
/// Khung giao diện chung: nền, thanh tiêu đề chung và vùng nội dung.
#[component]
pub fn Frame(children: Children) -> impl IntoView {
    let user = expect_context::<UserContext>();

    // Lớp bảo vệ chính nằm ở server. Đây chỉ là lớp phụ cho trường hợp phiên hết hạn
    // trong lúc trình duyệt đang mở sẵn.
    Effect::new(move |_| {
        if let Some(Ok(None)) = user.0.get() {
            hard_navigate("/login");
        }
    });

    view! {
        <AppShell>
            // Khung sáng: bảng màu đảo `.theme-warm` (style/tailwind.css); text-slate-100 ở đây = chữ đậm
            <div class="theme-warm relative overflow-x-hidden text-slate-100">
                <ToastHost />

                // KHÔNG thêm `backdrop-blur`/`transform`/`filter` vào khung này: chúng làm `position: fixed`
                // bên trong (hộp thoại, thanh nổi, vòng tải) tính theo khung thay vì theo màn hình.
                <main class="relative px-3 pb-3 pt-2 md:px-8 md:pb-10 md:pt-2.5">
                    <div class="khung-trang mx-auto max-w-7xl animate-fade-up">
                        {children()}
                    </div>
                </main>
            </div>
        </AppShell>
    }
}

/// Khung dùng cho các trang có route; nội dung từng trang chèn vào Outlet.
#[component]
pub fn AppLayout() -> impl IntoView {
    view! {
        <Frame>
            <Outlet />
        </Frame>
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    fn quet(dir: &Path, loi: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                quet(&p, loi);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let s = std::fs::read_to_string(&p).unwrap();
                for (n, dong) in s.lines().enumerate() {
                    let px = dong.split("text-[").skip(1).any(|t| t.split(']').next().is_some_and(|v| v.strip_suffix("px").is_some_and(|v| v.parse::<f64>().is_ok())));
                    if px {
                        loi.push(format!("{}:{}", p.display(), n + 1));
                    }
                }
            }
        }
    }

    /// Chữ viết bằng px không to theo màn hình lớn (người dùng chốt 23/12/2026): dùng rem, 13px = 0.8125rem.
    #[test]
    fn co_chu_viet_bang_rem() {
        let mut loi = Vec::new();
        quet(&Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join("src"), &mut loi);
        assert!(loi.is_empty(), "cỡ chữ viết bằng px: {loi:?}");
    }

    #[test]
    fn he_so_chu_theo_man_hinh() {
        use crate::browser::he_so_chu;
        assert_eq!([1366.0, 1600.0, 1920.0, 2560.0, 5120.0].map(|w| (he_so_chu(w) * 16.0 * 10.0).round() / 10.0), [16.0, 16.0, 18.0, 22.0, 26.0]);
    }
}
