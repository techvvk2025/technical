use leptos::prelude::*;

/// Khung chờ khi đang tải dữ liệu.
#[component]
pub fn TableSkeleton() -> impl IntoView {
    let rows = (0..8)
        .map(|_| view! { <div class="h-11 animate-pulse rounded-lg bg-white/5"></div> })
        .collect_view();
    view! {
        <div class="space-y-2 rounded-none border-y border-white/10 bg-slate-900/60 p-3 sm:rounded-2xl sm:border sm:p-4" aria-busy="true" data-slow-hint="">
            {rows}
        </div>
    }
}

#[component]
pub fn ErrorNotice(
    message: String,
    #[prop(default = "Không tải được dữ liệu.")] title: &'static str,
) -> impl IntoView {
    view! {
        <div class="rounded-2xl border border-rose-400/30 bg-rose-400/10 p-5" role="alert">
            <p class="text-sm font-medium text-rose-200">{title}</p>
            <p class="mt-1 text-xs text-rose-200/80">{message}</p>
        </div>
    }
}
