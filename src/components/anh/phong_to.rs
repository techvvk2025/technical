//! Xem ảnh phóng to (cách làm: `docs/giao-dien/sua-chua.md` dòng CHỐT ảnh phóng to; điểm tự chọn `read.md` mục 9n).
//!
//! - Máy tính (`(hover: hover) and (pointer: fine)`): rê chuột vào ảnh nhỏ (giữ 0,25 giây) → ảnh lớn vừa màn hình.
//!   Rời chuột khỏi ảnh lớn, bấm ✕ hoặc Esc → ẩn. Bấm vào ảnh nhỏ (hoặc bấm khi ảnh lớn đang hiện) → ảnh lớn ở lại,
//!   chỉ ẩn khi bấm ✕ / Esc. Ảnh lớn hiện ra mà chuột không nằm trên nó: rời khỏi chỗ ảnh nhỏ cũng ẩn.
//!   Ẩn xong mà chuột còn nằm yên trên ảnh nhỏ thì không tự mở lại (phải di chuột ra rồi vào lại).
//! - Điện thoại (cảm ứng): chạm ảnh nhỏ → phóng to; chạm ✕ hoặc chạm ra ngoài ảnh → ẩn.
//! - Nhiều ảnh: nút ‹ › và phím ← → chuyển ảnh.

use std::time::Duration;
use leptos::prelude::*;
use super::AnhMuc;
use crate::components::ui::close_on_escape;

/// Thời gian giữ chuột trên ảnh nhỏ trước khi phóng to (lướt qua thì không mở).
const CHO_RE: Duration = Duration::from_millis(250);

/// Trạng thái phóng to của một nhóm ảnh nhỏ (một `AnhPhongTo` dùng chung cho cả nhóm).
#[derive(Clone, Copy)]
pub struct PhongTo {
    mo: RwSignal<Option<usize>>,
    giu: RwSignal<bool>,
    da_vao: StoredValue<bool>,
    /// Khung ảnh nhỏ vừa rê chuột vào: trái, trên, phải, dưới
    vung: StoredValue<Option<[f64; 4]>>,
    hen: StoredValue<Option<TimeoutHandle>>,
    /// Vị trí chuột gần nhất mà khung này biết
    cuoi: StoredValue<(i32, i32)>,
    /// Vị trí chuột lúc ảnh lớn vừa ẩn: trình duyệt báo "chuột vào ảnh nhỏ" ngay tại đó (chuột không di chuyển)
    /// thì không mở lại
    chan: StoredValue<Option<(i32, i32)>>,
}

impl Default for PhongTo {
    fn default() -> Self {
        Self::new()
    }
}

impl PhongTo {
    pub fn new() -> Self {
        Self {
            mo: RwSignal::new(None),
            giu: RwSignal::new(false),
            da_vao: StoredValue::new(false),
            vung: StoredValue::new(None),
            hen: StoredValue::new(None),
            cuoi: StoredValue::new((0, 0)),
            chan: StoredValue::new(None),
        }
    }

    fn huy_hen(self) {
        if let Some(h) = self.hen.try_update_value(|h| h.take()).flatten() {
            h.clear();
        }
    }

    fn mo_ra(self, i: usize, giu: bool) {
        self.huy_hen();
        let _ = self.da_vao.try_set_value(false);
        let _ = self.chan.try_set_value(None);
        let _ = self.giu.try_set(giu);
        let _ = self.mo.try_set(Some(i));
    }

    pub fn dong(self) {
        self.huy_hen();
        let _ = self.chan.try_set_value(self.cuoi.try_get_value());
        let _ = self.giu.try_set(false);
        let _ = self.mo.try_set(None);
    }

    fn chuot(self, e: &leptos::ev::MouseEvent) {
        let _ = self.cuoi.try_set_value((e.client_x(), e.client_y()));
    }

    fn hen_mo(self, i: usize, e: &leptos::ev::MouseEvent, vung: Option<[f64; 4]>) {
        let p = (e.client_x(), e.client_y());
        if self.chan.try_update_value(|c| c.take()).flatten() == Some(p) {
            let _ = self.chan.try_set_value(Some(p));
            return;
        }
        self.chuot(e);
        self.huy_hen();
        let _ = self.vung.try_set_value(vung);
        let h = set_timeout_with_handle(
            move || {
                if self.mo.try_get_untracked() == Some(None) {
                    self.mo_ra(i, false);
                }
            },
            CHO_RE,
        )
        .ok();
        let _ = self.hen.try_set_value(h);
    }

    /// Ảnh lớn đang hiện do rê chuột (chưa bấm giữ), chuột chưa vào ảnh lớn và đã rời chỗ ảnh nhỏ.
    fn roi_cho_anh_nho(self, x: f64, y: f64) -> bool {
        !self.giu.get_untracked()
            && !self.da_vao.get_value()
            && self.vung.get_value().map_or(true, |[l, t, r, b]| x < l || x > r || y < t || y > b)
    }
}

/// Thiết bị có chuột (máy tính); điện thoại/máy tính bảng cảm ứng trả `false`.
fn may_tinh() -> bool {
    #[cfg(feature = "hydrate")]
    {
        web_sys::window()
            .and_then(|w| w.match_media("(hover: hover) and (pointer: fine)").ok().flatten())
            .is_some_and(|m| m.matches())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        false
    }
}

#[allow(unused_variables)]
fn khung(nut: NodeRef<leptos::html::Button>) -> Option<[f64; 4]> {
    #[cfg(feature = "hydrate")]
    {
        nut.get_untracked().map(|b| {
            let r = b.get_bounding_client_rect();
            [r.left(), r.top(), r.right(), r.bottom()]
        })
    }
    #[cfg(not(feature = "hydrate"))]
    {
        None
    }
}

/// Một ảnh nhỏ bấm/rê chuột để phóng to (ảnh thứ `i` trong danh sách của `AnhPhongTo` cùng `pt`).
#[component]
pub fn AnhNho(
    pt: PhongTo,
    i: usize,
    #[prop(into)] src: String,
    #[prop(into)] ten: String,
    #[prop(default = None)] nhan: Option<String>,
    #[prop(default = "size-24")] co: &'static str,
) -> impl IntoView {
    let nut = NodeRef::<leptos::html::Button>::new();
    let goi_y = format!("Phóng to ảnh {ten}");
    let tieu_de = ten.clone();
    view! {
        <button
            type="button"
            node_ref=nut
            title=tieu_de
            aria-label=goi_y
            class="relative block shrink-0 cursor-zoom-in rounded-lg focus:outline-none focus-visible:ring-2 focus-visible:ring-cyan-400"
            on:mouseenter=move |e| if may_tinh() { pt.hen_mo(i, &e, khung(nut)) }
            on:mouseleave=move |_| { pt.huy_hen(); let _ = pt.chan.try_set_value(None); }
            on:click=move |e| { pt.chuot(&e); pt.mo_ra(i, true) }
        >
            <img src=src alt=ten loading="lazy" class=format!("{co} rounded-lg border border-white/10 object-cover") />
            {nhan.map(|n| view! { <span class="absolute bottom-0 left-0 right-0 rounded-b-lg bg-slate-950/80 px-1 text-center text-[0.625rem] text-amber-300">{n}</span> })}
        </button>
    }
}

/// Lớp phóng to của nhóm `pt`; chỉ dựng khi đang mở.
#[component]
pub fn AnhPhongTo(pt: PhongTo, #[prop(into)] anh: Signal<Vec<AnhMuc>>) -> impl IntoView {
    let dang_mo = Memo::new(move |_| pt.mo.get().is_some());
    move || dang_mo.get().then(|| view! { <LopPhongTo pt anh /> })
}

/// Màu viết thẳng mã màu: lớp phủ luôn tối, không theo bảng màu sáng của app (`style/tailwind.css` đổi `white`, `slate-*`).
const NUT: &str = "absolute flex items-center justify-center rounded-full bg-black/60 text-[#fff] transition hover:bg-[#ffffff40]";

#[component]
fn LopPhongTo(pt: PhongTo, anh: Signal<Vec<AnhMuc>>) -> impl IntoView {
    // Esc đóng ảnh trước, hộp thoại bên dưới (nếu có) giữ nguyên
    close_on_escape(Callback::new(move |_| pt.dong()));
    let so = move || anh.with(|v| v.len());
    let chi_so = move || pt.mo.get().unwrap_or(0).min(so().saturating_sub(1));
    let buoc = move |d: isize| {
        let n = so() as isize;
        if n > 1 {
            let i = (pt.mo.get_untracked().unwrap_or(0) as isize + d).rem_euclid(n);
            let _ = pt.mo.try_set(Some(i as usize));
        }
    };
    let phim = window_event_listener(leptos::ev::keydown, move |e| match e.key().as_str() {
        "ArrowLeft" => buoc(-1),
        "ArrowRight" => buoc(1),
        _ => {}
    });
    on_cleanup(move || phim.remove());

    view! {
        <div
            class="fixed inset-0 z-[70] flex items-center justify-center bg-black/80 p-4 sm:px-16 sm:py-12"
            role="dialog"
            aria-modal="true"
            aria-label="Ảnh phóng to"
            data-anh-phong-to=""
            // Máy tính: bấm = giữ ảnh lại. Cảm ứng: chạm ra ngoài ảnh = đóng.
            on:click=move |_| if may_tinh() { let _ = pt.giu.try_set(true); } else { pt.dong() }
            on:mousemove=move |e| {
                pt.chuot(&e);
                if may_tinh() && pt.roi_cho_anh_nho(e.client_x() as f64, e.client_y() as f64) { pt.dong() }
            }
        >
            {move || anh.with(|v| v.get(chi_so()).cloned()).map(|a| view! {
                <figure class="flex max-h-full max-w-full flex-col items-center gap-2">
                    <img
                        src=a.url
                        alt=a.ten.clone()
                        class="max-h-[calc(100dvh-5.5rem)] max-w-full rounded-lg object-contain shadow-2xl sm:max-h-[calc(100dvh-7.5rem)]"
                        on:click=move |e| { e.stop_propagation(); if may_tinh() { let _ = pt.giu.try_set(true); } }
                        on:mouseenter=move |_| { pt.da_vao.try_set_value(true); }
                        on:mouseleave=move |e| { pt.chuot(&e); if !pt.giu.get_untracked() { pt.dong() } }
                    />
                    <figcaption class="max-w-full truncate text-center text-xs text-[#e5e7eb]">
                        {a.ten}
                        {a.nhan.map(|n| view! { <span class="text-[#fcd34d]">{format!(" · {n}")}</span> })}
                        {move || (so() > 1).then(|| format!(" · {}/{}", chi_so() + 1, so()))}
                    </figcaption>
                </figure>
            })}
            <button type="button" aria-label="Đóng ảnh" class=format!("{NUT} right-3 top-3 size-10 text-xl") on:click=move |e| { e.stop_propagation(); pt.dong(); }>"✕"</button>
            {move || (so() > 1).then(|| view! {
                <button type="button" aria-label="Ảnh trước" class=format!("{NUT} left-2 top-1/2 size-11 -translate-y-1/2 text-3xl") on:click=move |e| { e.stop_propagation(); buoc(-1); }>"‹"</button>
                <button type="button" aria-label="Ảnh sau" class=format!("{NUT} right-2 top-1/2 size-11 -translate-y-1/2 text-3xl") on:click=move |e| { e.stop_propagation(); buoc(1); }>"›"</button>
            })}
        </div>
    }
}
