//! Khung "Giao diện theo mùa" ở Cài đặt ứng dụng (chỉ Admin): công tắc cho cả app, từng ngày lễ, thêm ngày lễ mới.
//! Mở trang thì thu gọn. Công tắc lưu ngay; sửa một dòng thì bấm Lưu của dòng đó (chỉ sáng khi có thay đổi).

use leptos::prelude::*;

use crate::api::mua::{clean, md_from_text, md_to_text, mua_bat_chung, mua_cai_dat, mua_luu, mua_xoa, SeasonNow, SeasonSetting, SeasonSettings, SHAPES, TEXT_MAX};
use crate::components::mua::SeasonContext;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, CongTac, NutAnHien};

const FIELD: &str = "h-11 w-full min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-base text-ui-ink md:h-9 md:text-sm";
const LABEL: &str = "flex min-w-0 flex-col gap-1 text-xs text-ui-ink-3";
pub(super) const BTN: &str = "h-11 cursor-pointer whitespace-nowrap rounded-lg px-3 text-sm font-semibold disabled:cursor-not-allowed md:h-9";
pub(super) const BTN_MAIN: &str = "border-0 bg-ui-accent-2 text-ui-surface disabled:bg-ui-chip disabled:text-ui-faint";
const BTN_PLAIN: &str = "border border-ui-line-strong bg-ui-surface text-ui-ink";
const PREVIEW_SECS: u64 = 8;

#[component]
pub(super) fn TheoMua() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let data = Resource::new(move || version.get(), |_| mua_cai_dat());
    let open = RwSignal::new(false);
    view! {
        <section class="rounded-xl border border-ui-line bg-ui-surface px-4 py-3" data-testid="theo-mua">
            <Transition fallback=|| view! { <p class="m-0 text-sm text-ui-muted">"Đang tải…"</p> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(s) => view! { <Khung s=s open=open version=version /> }.into_any(),
                        Err(e) => view! { <p class="m-0 text-sm text-ui-danger">{format!("Không tải được giao diện theo mùa. {}", err_text(&e))}</p> }.into_any(),
                    }
                })}
            </Transition>
        </section>
    }
}

#[component]
fn Khung(s: SeasonSettings, open: RwSignal<bool>, version: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<SeasonContext>();
    let on = RwSignal::new(s.on);
    let busy = RwSignal::new(false);
    let adding = RwSignal::new(false);
    let changed = Callback::new(move |_: ()| {
        version.update(|v| *v += 1);
        ctx.now.refetch();
    });
    let flip = Callback::new(move |_: ()| {
        let next = !on.get_untracked();
        busy.set(true);
        leptos::task::spawn_local(async move {
            match mua_bat_chung(next).await {
                Ok(()) => {
                    toasts.push(true, if next { "Đã bật giao diện theo mùa cho mọi người." } else { "Đã tắt giao diện theo mùa cho mọi người." });
                    let _ = on.try_set(next);
                    ctx.now.refetch();
                }
                Err(e) => toasts.push(false, err_text(&e)),
            }
            let _ = busy.try_set(false);
        });
    });
    let rows = StoredValue::new(s.list);
    let blank = SeasonSetting { key: String::new(), name: String::new(), yearly: true, shape: "sao".into(), on: true, from: String::new(), to: String::new(), text: String::new() };
    view! {
        <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
            <div class="min-w-0">
                <h2 class="m-0 text-base font-bold">"Giao diện theo mùa"</h2>
                <p class="m-0 mt-0.5 text-[0.8125rem] text-ui-muted">"Hình rơi và câu chúc ở trang đăng nhập, Trang chủ, Tổng quan"</p>
            </div>
            <div class="flex items-center gap-3">
                <span class="text-[0.8125rem] text-ui-ink-3">{move || if on.get() { "Đang bật" } else { "Đang tắt" }}</span>
                <CongTac on=on busy=busy on_click=flip label="Giao diện theo mùa cho cả app" />
                <NutAnHien mo=open />
            </div>
        </div>
        {move || open.get().then(|| view! {
            <div class="mt-3 flex flex-col gap-2 border-t border-ui-line-soft pt-3">
                {rows.get_value().into_iter().map(|r| view! { <Dong saved=r changed=changed on_cancel=None /> }).collect_view()}
                {
                    let blank = blank.clone();
                    move || if adding.get() {
                        view! { <Dong saved=blank.clone() changed=changed on_cancel=Some(Callback::new(move |_| adding.set(false))) /> }.into_any()
                    } else {
                        view! {
                            <button type="button" class=format!("{BTN} {BTN_PLAIN} w-full md:w-fit") on:click=move |_| adding.set(true)>"+ Thêm ngày lễ"</button>
                        }
                        .into_any()
                    }
                }
            </div>
        })}
    }
}

/// Một ngày lễ. `on_cancel` có giá trị = đang thêm ngày mới.
#[component]
fn Dong(saved: SeasonSetting, changed: Callback<()>, on_cancel: Option<Callback<()>>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<SeasonContext>();
    let is_new = on_cancel.is_some();
    let own = is_new || saved.is_own();
    let show = |yearly: bool, d: &str| if yearly { md_to_text(d) } else { d.to_string() };
    let name = RwSignal::new(saved.name.clone());
    let yearly = RwSignal::new(saved.yearly);
    let on = RwSignal::new(saved.on);
    let from = RwSignal::new(show(saved.yearly, &saved.from));
    let to = RwSignal::new(show(saved.yearly, &saved.to));
    let shape = RwSignal::new(saved.shape.clone());
    let text = RwSignal::new(saved.text.clone());
    let busy = RwSignal::new(false);
    let asking = RwSignal::new(false);
    let saved = StoredValue::new(saved);
    // Ngày gõ sai thì để rỗng: `clean` báo lỗi
    let current = move || {
        let day = |s: RwSignal<String>| if yearly.get() { md_from_text(&s.get()).unwrap_or_default() } else { s.get() };
        SeasonSetting { key: saved.with_value(|s| s.key.clone()), name: name.get(), yearly: yearly.get(), shape: shape.get(), on: on.get(), from: day(from), to: day(to), text: text.get() }
    };
    let dirty = move || is_new || saved.with_value(|s| *s != current());
    let done = move |ok: Result<(), ServerFnError>, msg: String| {
        match ok {
            Ok(()) => {
                toasts.push(true, msg);
                changed.run(());
                if let Some(cb) = on_cancel {
                    cb.run(());
                }
            }
            Err(e) => toasts.push(false, err_text(&e)),
        }
        let _ = busy.try_set(false);
    };
    let save = move |_| match clean(&untrack(current)) {
        Err(m) => toasts.push(false, m),
        Ok(row) => {
            busy.set(true);
            leptos::task::spawn_local(async move {
                let msg = format!("Đã lưu: {}.", row.name);
                done(mua_luu(row).await, msg);
            });
        }
    };
    let remove = move |_| {
        busy.set(true);
        leptos::task::spawn_local(async move {
            let (key, name) = saved.with_value(|s| (s.key.clone(), s.name.clone()));
            done(mua_xoa(key).await, format!("Đã xóa: {name}."));
        });
    };
    let try_it = move |_| {
        ctx.preview.set(Some(SeasonNow { shape: shape.get_untracked(), text: text.get_untracked() }));
        set_timeout(move || ctx.preview.set(None), std::time::Duration::from_secs(PREVIEW_SECS));
    };
    let date = move |label: &'static str, value: RwSignal<String>| {
        view! {
            <label class=LABEL>
                {label}
                {move || {
                    let every = yearly.get();
                    view! {
                        <input
                            type=if every { "text" } else { "date" }
                            placeholder=if every { "ngày/tháng" } else { "" }
                            class=FIELD
                            prop:value=move || value.get()
                            on:input=move |ev| value.set(event_target_value(&ev))
                        />
                    }
                }}
            </label>
        }
    };
    view! {
        <div
            class="grid grid-cols-2 items-end gap-2 rounded-[10px] border border-ui-line px-3 py-2.5 lg:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)_minmax(0,1fr)_minmax(0,1.2fr)_minmax(0,1.8fr)_auto]"
            data-testid="dong-mua"
        >
            <div class="col-span-2 flex min-w-0 flex-col gap-1 lg:col-span-1">
                <div class="flex items-center gap-2">
                    <CongTac on=on busy=busy on_click=Callback::new(move |_| on.update(|o| *o = !*o)) label="Bật ngày lễ này" />
                    {if own {
                        view! { <input type="text" aria-label="Tên ngày lễ" placeholder="Tên ngày lễ" maxlength=TEXT_MAX class=FIELD prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) /> }.into_any()
                    } else {
                        view! { <b class="min-w-0 text-sm">{name.get_untracked()}</b> }.into_any()
                    }}
                </div>
                {if own {
                    view! {
                        <label class="inline-flex min-h-8 items-center gap-1.5 text-xs text-ui-ink-3 lg:min-h-0">
                            <input
                                type="checkbox"
                                class="m-0 size-4 accent-ui-accent-2"
                                checked=yearly.get_untracked()
                                prop:checked=move || yearly.get()
                                on:change=move |ev| {
                                    // Hai kiểu ghi ngày khác nhau nên phải nhập lại
                                    from.set(String::new());
                                    to.set(String::new());
                                    yearly.set(event_target_checked(&ev));
                                }
                            />
                            "Lặp hằng năm"
                        </label>
                    }
                    .into_any()
                } else {
                    let note = move || if yearly.get() { "Lặp hằng năm" } else if from.with(|f| f.is_empty()) { "Theo âm lịch: chọn ngày thì mới hiện" } else { "Theo âm lịch: chọn lại mỗi năm" };
                    view! { <span class="text-xs text-ui-muted">{note}</span> }.into_any()
                }}
            </div>
            {date("Từ ngày", from)}
            {date("Đến ngày", to)}
            <label class=format!("{LABEL} col-span-2 lg:col-span-1")>
                "Hình rơi"
                <select class=FIELD on:change=move |ev| shape.set(event_target_value(&ev))>
                    {SHAPES.iter().map(|&(key, label)| view! { <option value=key selected=move || shape.with(|s| s == key)>{label}</option> }).collect_view()}
                </select>
            </label>
            <label class=format!("{LABEL} col-span-2 lg:col-span-1")>
                "Câu chúc"
                <input type="text" maxlength=TEXT_MAX class=FIELD prop:value=move || text.get() on:input=move |ev| text.set(event_target_value(&ev)) />
            </label>
            <div class="col-span-2 flex flex-wrap justify-end gap-1.5 lg:col-span-1 lg:flex-nowrap">
                <button type="button" class=format!("{BTN} {BTN_PLAIN}") on:click=try_it>"Xem thử"</button>
                {match on_cancel {
                    Some(cb) => view! { <button type="button" class=format!("{BTN} {BTN_PLAIN}") on:click=move |_| cb.run(())>"Hủy"</button> }.into_any(),
                    None if own => view! {
                        {move || if asking.get() {
                            view! { <button type="button" class=format!("{BTN} border-0 bg-[#c62828] text-white") disabled=move || busy.get() on:click=remove>"Xóa thật?"</button> }.into_any()
                        } else {
                            view! { <button type="button" class=format!("{BTN} border border-ui-line-strong bg-ui-surface text-[#c62828]") on:click=move |_| asking.set(true)>"Xóa"</button> }.into_any()
                        }}
                    }
                    .into_any(),
                    None => ().into_any(),
                }}
                <button type="button" class=format!("{BTN} {BTN_MAIN}") disabled=move || busy.get() || !dirty() on:click=save>"Lưu"</button>
            </div>
        </div>
    }
}
