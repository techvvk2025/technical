//! Giao diện theo mùa: hình rơi (`HinhRoi`, đặt một lần ở gốc app) và câu chúc (`LoiChuc`, nằm trong trang nên không che gì).
//! Hiện ở trang đăng nhập, Trang chủ, trang Tổng quan của từng ứng dụng, lúc chuyển trang và lúc chờ dữ liệu lâu.
//! Không chặn thao tác (`pointer-events: none`). Chuyển động nằm hết trong `style/tailwind.css` (`.mua`).

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::api::mua::SeasonNow;
use crate::state::UserContext;

#[derive(Clone, Copy)]
pub struct SeasonContext {
    pub now: Resource<Result<Option<SeasonNow>, ServerFnError>>,
    /// Admin bấm "Xem thử": hiện mùa này vài giây, bất kể ngày và công tắc
    pub preview: RwSignal<Option<SeasonNow>>,
}

const COUNT: usize = 18;

#[derive(Clone, Copy)]
enum Shape {
    Star(&'static str),
    Dot(&'static str),
    Paper(&'static str),
    /// Hoa năm cánh: màu cánh, màu nhụy
    Flower(&'static str, &'static str),
    Lantern,
}

/// Các hình của một kiểu (`api::mua::SHAPES`), dùng xoay vòng.
fn shapes(key: &str) -> &'static [Shape] {
    use Shape::*;
    match key {
        "tuyet" => &[Star("#dc3a34"), Dot("#b5d3ee"), Star("#fbcf1d"), Dot("#b5d3ee")],
        "phao_giay" => &[Paper("#dc3a34"), Paper("#fbcf1d"), Paper("#2f8fd6"), Paper("#2f9e5b"), Star("#fbcf1d")],
        "hoa" => &[Flower("#fbcf1d", "#d9822b"), Flower("#f19bb5", "#c93b63"), Flower("#fbcf1d", "#d9822b")],
        "long_den" => &[Lantern, Star("#fbcf1d"), Star("#ef7d22")],
        _ => &[Star("#fbcf1d"), Star("#dc3a34")],
    }
}

/// Mùa phải hiện cho người đang xem; `None` khi chưa tải xong, không có mùa, hoặc người này đã tắt.
fn visible(ctx: SeasonContext, user: UserContext) -> Option<SeasonNow> {
    // Đọc cả hai trước khi xét để Suspense chờ đủ
    let (now, me) = (ctx.now.get(), user.0.get());
    if matches!(me, None | Some(Ok(Some(crate::api::auth::CurrentUser { season_off: true, .. })))) {
        return None;
    }
    now?.ok().flatten()
}

/// "dang-nhap": rơi liên tục; "trang": rơi vài lượt rồi thôi để không rối mắt khi đọc số; "cho": chỉ hiện khi đang chờ.
fn mode(path: &str) -> &'static str {
    match path {
        "/login" => "mua dang-nhap",
        "/" => "mua trang",
        p if p.ends_with("/tong-quan") => "mua trang",
        _ => "mua cho",
    }
}

#[component]
pub fn HinhRoi(#[prop(into)] is_routing: Signal<bool>) -> impl IntoView {
    let ctx = expect_context::<SeasonContext>();
    let user = expect_context::<UserContext>();
    let path = use_location().pathname;
    view! {
        <Transition fallback=|| ()>
            {move || visible(ctx, user).map(|now| {
                let list = shapes(&now.shape);
                view! {
                    <div class=move || path.with(|p| mode(p)) class:dang-cho=move || is_routing.get() aria-hidden="true">
                        // Đổi trang thì rơi lại từ đầu
                        {move || { path.track(); fall(list) }}
                        <span class="mua-chuc mua-chuc-noi">{now.text}</span>
                    </div>
                }
            })}
        </Transition>
        {move || ctx.preview.get().map(|now| view! {
            <div class="mua dang-nhap xem-thu" aria-hidden="true">
                {fall(shapes(&now.shape))}
                <span class="mua-chuc mua-chuc-noi">{now.text}</span>
            </div>
        })}
    }
}

/// Câu chúc nằm trong trang.
#[component]
pub fn LoiChuc() -> impl IntoView {
    let ctx = expect_context::<SeasonContext>();
    let user = expect_context::<UserContext>();
    view! {
        <Transition fallback=|| ()>
            {move || visible(ctx, user).map(|now| view! { <p class="mua-chuc" data-testid="loi-chuc">{now.text}</p> })}
        </Transition>
    }
}

/// Vị trí, cỡ, tốc độ tính từ số thứ tự (không ngẫu nhiên) để máy chủ và trình duyệt ra cùng một HTML.
fn fall(list: &'static [Shape]) -> impl IntoView {
    (0..COUNT)
        .map(|i| {
            let left = (i * 37 + 5) % 100;
            let secs = 9 + (i * 5) % 7;
            let delay = (i * 7) % 13;
            let size = 10 + (i * 3) % 9;
            view! {
                <i style=format!("left:{left}%;width:{size}px;height:{size}px;animation-duration:{secs}s;animation-delay:-{delay}s")>
                    {draw(list[i % list.len()])}
                </i>
            }
        })
        .collect_view()
}

fn draw(shape: Shape) -> AnyView {
    match shape {
        Shape::Star(c) => view! { <svg viewBox="0 0 24 24"><path fill=c d="M12 1l3.2 7.3 7.8.7-5.9 5.2 1.8 7.8L12 17.900l-6.9 4.1 1.8-7.800L1 9l7.8-.7z"/></svg> }.into_any(),
        Shape::Dot(c) => view! { <svg viewBox="0 0 24 24"><circle fill=c cx="12" cy="12" r="9"/></svg> }.into_any(),
        Shape::Paper(c) => view! { <svg viewBox="0 0 24 24"><rect fill=c x="7" y="3" width="10" height="18" rx="2"/></svg> }.into_any(),
        Shape::Flower(c, core) => view! {
            <svg viewBox="0 0 24 24">
                <g fill=c>
                    <circle cx="12" cy="5.5" r="4.8"/><circle cx="18.2" cy="10" r="4.8"/><circle cx="15.8" cy="17.3" r="4.8"/>
                    <circle cx="8.2" cy="17.3" r="4.8"/><circle cx="5.8" cy="10" r="4.8"/>
                </g>
                <circle fill=core cx="12" cy="12" r="3"/>
            </svg>
        }
        .into_any(),
        Shape::Lantern => view! {
            <svg viewBox="0 0 24 24">
                <path fill="#fbcf1d" d="M8 3h8v3H8zM8 17h8v2H8zM11 19h2v5h-2z"/>
                <ellipse fill="#dc3a34" cx="12" cy="11.5" rx="9" ry="6.5"/>
                <path fill="#fbcf1d" d="M11.4 5h1.200v13h-1.200z"/>
            </svg>
        }
        .into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_hien_o_trang_da_chon() {
        assert_eq!(mode("/login"), "mua dang-nhap");
        for p in ["/", "/bao-tri/tong-quan", "/sua-chua/tong-quan", "/events/tong-quan", "/ho-so/tong-quan", "/nang-luong/tong-quan"] {
            assert_eq!(mode(p), "mua trang", "{p}");
        }
        for p in ["/equipment", "/events", "/settings", "/sua-chua"] {
            assert_eq!(mode(p), "mua cho", "{p}");
        }
    }

    #[test]
    fn hinh_nam_trong_man_hinh() {
        let mut lefts: Vec<_> = (0..COUNT).map(|i| (i * 37 + 5) % 100).collect();
        lefts.sort_unstable();
        lefts.dedup();
        assert_eq!(lefts.len(), COUNT, "không hình nào rơi trùng cột");
    }
}
