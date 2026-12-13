use leptos::prelude::*;

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";

/// Ô nhập có nhãn, gắn với một signal.
/// `name` (nếu có) đặt cả `name` và `id` cho ô để trình duyệt nhận ra ô tên đăng nhập / mật khẩu và đề nghị lưu.
/// Ô mật khẩu (`kind="password"`) có nút mắt hiện/ẩn chữ; tự ẩn lại khi rời ô nhập.
#[component]
pub fn TextField(
    label: &'static str,
    value: RwSignal<String>,
    #[prop(default = "text")] kind: &'static str,
    #[prop(default = "off")] autocomplete: &'static str,
    #[prop(optional)] name: Option<&'static str>,
) -> impl IntoView {
    if kind != "password" {
        return view! {
            <label class="block">
                <span class="mb-1.5 block text-xs font-medium text-slate-300">{label}</span>
                <input
                    type=kind
                    id=name
                    name=name
                    autocomplete=autocomplete
                    class=INPUT_CLASS
                    prop:value=move || value.get()
                    on:input=move |ev| value.set(event_target_value(&ev))
                />
            </label>
        }
        .into_any();
    }
    let shown = RwSignal::new(false);
    view! {
        <label class="block">
            <span class="mb-1.5 block text-xs font-medium text-slate-300">{label}</span>
            <span class="relative block">
                <input
                    type=move || if shown.get() { "text" } else { "password" }
                    id=name
                    name=name
                    autocomplete=autocomplete
                    class=format!("{INPUT_CLASS} pr-12")
                    prop:value=move || value.get()
                    on:input=move |ev| value.set(event_target_value(&ev))
                    on:blur=move |_| shown.set(false)
                />
                // mousedown bị chặn để bấm mắt không làm ô nhập mất tiêu điểm (nếu không sẽ tự ẩn ngay)
                <button
                    type="button"
                    class="absolute inset-y-0 right-0 flex w-11 items-center justify-center rounded-r-xl text-lg text-cyan-300 hover:text-cyan-200 focus:outline-none focus-visible:ring-2 focus-visible:ring-cyan-400/60"
                    aria-label=move || if shown.get() { "Ẩn mật khẩu" } else { "Hiện mật khẩu" }
                    aria-pressed=move || if shown.get() { "true" } else { "false" }
                    on:mousedown=move |ev| ev.prevent_default()
                    on:click=move |_| shown.update(|s| *s = !*s)
                    on:blur=move |_| shown.set(false)
                >
                    {move || if shown.get() { "🙈" } else { "👁" }}
                </button>
            </span>
        </label>
    }
    .into_any()
}

const FILTER_SELECT_CLASS: &str = "h-10 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-slate-100 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";

/// Ô chọn lọc có nhãn. Lựa chọn đầu tiên luôn là "Tất cả".
#[component]
pub fn FilterSelect(
    label: &'static str,
    all_label: &'static str,
    value: Signal<String>,
    options: Signal<Vec<String>>,
    on_change: Callback<String>,
) -> impl IntoView {
    view! {
        <label class="block">
            <span class="mb-1 block text-[11px] font-medium uppercase tracking-wide text-slate-400">{label}</span>
            // Danh sách option lấy từ Resource: phải bọc CẢ <select> trong Suspense (không bọc riêng <option>)
            <Suspense fallback=move || view! {
                <select disabled class=FILTER_SELECT_CLASS>
                    <option value="">{all_label}</option>
                </select>
            }>
                <select
                    class=FILTER_SELECT_CLASS
                    prop:value=move || value.get()
                    on:change=move |ev| on_change.run(event_target_value(&ev))
                >
                    <option value="">{all_label}</option>
                    {move || {
                        options
                            .get()
                            .into_iter()
                            .map(|o| view! { <option class="bg-slate-900" value=o.clone()>{o.clone()}</option> })
                            .collect_view()
                    }}
                </select>
            </Suspense>
        </label>
    }
}