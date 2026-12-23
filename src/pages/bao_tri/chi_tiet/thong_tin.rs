//! "Thông tin" block: Nhóm, Loại, Vị trí, Mã tài sản, Tần suất (empty value shows "—").

use leptos::prelude::*;

#[component]
fn Dong(label: &'static str, value: Option<String>) -> impl IntoView {
    let value = value.filter(|v| !v.trim().is_empty()).unwrap_or_else(|| "—".to_string());
    view! {
        <div class="flex items-start justify-between gap-4 border-t border-ui-line-soft py-1.5 text-sm md:py-[0.5625rem]">
            <dt class="shrink-0 whitespace-nowrap text-ui-muted">{label}</dt>
            <dd class="m-0 break-words text-right font-semibold">{value}</dd>
        </div>
    }
}

/// Plain component (values only). Frame, header and rows are this file's own.
#[component]
pub fn ThongTin(
    group_name: String,
    type_label: Option<String>,
    location: Option<String>,
    model_code: Option<String>,
    frequency_label: String,
) -> impl IntoView {
    view! {
        <section class="min-w-0 rounded-xl border border-ui-line bg-ui-surface">
            <h2 class="m-0 px-3 pb-1.5 pt-2.5 text-base font-bold md:px-[1.125rem] md:pt-3.5">"Thông tin"</h2>
            <dl class="m-0 px-3 pb-2.5 pt-1 md:px-[1.125rem] md:pb-4">
                <Dong label="Nhóm" value=Some(group_name) />
                <Dong label="Loại" value=type_label />
                <Dong label="Vị trí" value=location />
                <Dong label="Mã tài sản" value=model_code />
                <Dong label="Tần suất" value=Some(frequency_label) />
            </dl>
        </section>
    }
}
