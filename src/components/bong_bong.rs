//! Bong bóng thông báo: số đỏ trên thẻ Trang chủ và menu (chỉ phần vẽ; phần hỏi số mới ở `theo_doi_bong_bong.rs`).

use leptos::prelude::*;

/// Chữ trên bong bóng.
pub fn chu(so: i64) -> String {
    if so > 99 { "99+".into() } else { so.to_string() }
}

#[derive(Clone, Copy)]
pub struct BongBongContext(pub RwSignal<Vec<(String, i64)>>);

impl BongBongContext {
    pub fn new() -> Self {
        Self(RwSignal::new(Vec::new()))
    }

    fn so(self, app: &str) -> i64 {
        self.0.with(|l| l.iter().find(|(a, _)| a == app).map_or(0, |(_, n)| *n))
    }
}

/// Số đỏ của một ứng dụng; không có gì mới thì không vẽ.
#[component]
pub fn BongBong(#[prop(into)] app: String, #[prop(optional)] class: &'static str) -> impl IntoView {
    let ctx = use_context::<BongBongContext>();
    move || {
        let n = ctx.map_or(0, |c| c.so(&app));
        (n > 0).then(|| view! {
            <span
                class=format!("inline-flex h-5 min-w-5 shrink-0 items-center justify-center rounded-full bg-ui-bar-late px-1.5 text-xs font-bold leading-none tracking-normal text-ui-surface ring-2 ring-ui-surface {class}")
                role="status"
                aria-label=format!("{n} thay đổi mới")
                data-testid=format!("bong-bong-{app}")
            >
                {chu(n)}
            </span>
        })
    }
}

/// Chấm đỏ trên nút mở menu ở điện thoại: có ứng dụng nào đó có thay đổi mới.
#[component]
pub fn ChamDo() -> impl IntoView {
    let ctx = use_context::<BongBongContext>();
    move || {
        ctx.is_some_and(|c| c.0.with(|l| !l.is_empty())).then(|| view! {
            <span class="size-2.5 shrink-0 rounded-full bg-ui-bar-late" role="status" aria-label="Có thay đổi mới" data-testid="cham-do"></span>
        })
    }
}
