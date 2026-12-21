//! "Ngoại lệ N" button of a feature row and its dialog: list of people with "Luôn hiện" / "Luôn ẩn" + "Gỡ ngoại lệ",
//! and the "Thêm ngoại lệ" block. The exception beats role and department; Admin has none.

use leptos::prelude::*;

use super::chung::{ScopeData, CANCEL_CLASS, NETWORK_ERROR, SMALL_BUTTON_CLASS, SUBMIT_CLASS};
use crate::api::apps::{set_feature_override, FeatureAdminItem, OverrideItem};
use crate::api::settings::role_label;
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};

const ERROR_CLASS: &str = "rounded-lg border border-[#f0c4b4] bg-ui-late-bg px-3 py-2 text-sm text-ui-late-ink";
const SELECT_CLASS: &str = "min-h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink";

#[component]
pub(super) fn NgoaiLe(name: String, item: FeatureAdminItem, scope: ScopeData, on_changed: Callback<()>) -> impl IntoView {
    let open = RwSignal::new(false);
    let mine: Vec<OverrideItem> = scope.overrides.iter().filter(|o| o.feature_key == item.key).cloned().collect();
    let count = mine.len();
    let label = if count == 0 { "Ngoại lệ".to_string() } else { format!("Ngoại lệ {count}") };
    let class = if count == 0 {
        SMALL_BUTTON_CLASS.to_string()
    } else {
        format!("{SMALL_BUTTON_CLASS} !border-[#e8c98a] !bg-ui-warn-bg !font-semibold !text-ui-warn-ink")
    };
    view! {
        <button type="button" class=class on:click=move |_| open.set(true)>{label}</button>
        {move || {
            let (name, key, mine, scope) = (name.clone(), item.key.clone(), mine.clone(), scope.clone());
            open.get().then(move || view! {
                <Suspense fallback=|| ()>
                    <HopNgoaiLe
                        name=name
                        key=key
                        overrides=mine
                        scope=scope
                        on_close=Callback::new(move |_| open.set(false))
                        on_changed=on_changed
                    />
                </Suspense>
            })
        }}
    }
}

#[component]
fn HopNgoaiLe(
    name: String,
    key: String,
    overrides: Vec<OverrideItem>,
    scope: ScopeData,
    on_close: Callback<()>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let rows = RwSignal::new(overrides);
    let person = RwSignal::new(String::new());
    let mode = RwSignal::new("SHOW".to_string());
    let reason = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);

    let save = Action::new({
        let key = key.clone();
        move |input: &(String, String, String)| {
            let (user, mode, reason) = input.clone();
            let key = key.clone();
            async move { set_feature_override(key, user, mode, reason).await }
        }
    });
    let remove = Action::new({
        let key = key.clone();
        move |user: &String| {
            let (key, user) = (key.clone(), user.clone());
            async move { set_feature_override(key, user.clone(), String::new(), String::new()).await.map(|r| (user, r)) }
        }
    });
    let pending = move || save.pending().get() || remove.pending().get();
    Effect::new(move |_| match save.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_changed.run(());
            on_close.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    Effect::new(move |_| match remove.value().get() {
        Some(Ok((user, r))) if r.ok => {
            toasts.push(true, r.message.clone());
            rows.update(|v| v.retain(|o| o.user_id != user));
            on_changed.run(());
        }
        Some(Ok((_, r))) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    let accounts = scope.accounts.clone();
    let option_accounts = scope.accounts;
    // People who can still get an exception on this row: active, not Admin, none yet
    let options = move || {
        let taken = rows.get();
        option_accounts
            .iter()
            .filter(|a| a.is_active && a.role != "ADMIN" && !taken.iter().any(|o| o.user_id == a.id))
            .map(|a| view! { <option value=a.id.clone()>{format!("{} ({}) · {}", a.full_name, a.username, role_label(&a.role))}</option> })
            .collect_view()
    };
    let list = move || {
        rows.get()
            .into_iter()
            .map(|o| {
                let uid = o.user_id.clone();
                let badge = if o.mode == "SHOW" {
                    ("Luôn hiện", "rounded-full bg-[#e5f2ea] px-2 py-0.5 text-xs text-[#1d5e37]")
                } else {
                    ("Luôn ẩn", "rounded-full bg-ui-late-bg px-2 py-0.5 text-xs text-ui-late-ink")
                };
                view! {
                    <li class="flex flex-wrap items-center justify-between gap-2 rounded-[10px] border border-ui-line px-3 py-2">
                        <div class="min-w-0">
                            <p class="m-0 text-sm"><b>{o.full_name.clone()}</b></p>
                            <p class="m-0 text-xs text-ui-muted">
                                {format!("{} · {}", o.username, role_of(&accounts, &o.user_id))} " " <span class=badge.1>{badge.0}</span>
                            </p>
                            <p class="m-0 text-xs text-ui-ink-3">{format!("Lý do: {}", o.reason)}</p>
                        </div>
                        <button
                            type="button"
                            class=SMALL_BUTTON_CLASS
                            disabled=pending
                            on:click=move |_| { remove.dispatch(uid.clone()); }
                        >
                            "Gỡ ngoại lệ"
                        </button>
                    </li>
                }
            })
            .collect_view()
    };
    let mode_button = move |value: &'static str, text: &'static str| {
        view! {
            <button
                type="button"
                aria-pressed=move || (mode.get() == value).to_string()
                class=move || if mode.get() == value {
                    "min-h-9 flex-1 rounded-lg bg-ui-accent-2 px-3 text-sm font-semibold text-ui-surface"
                } else {
                    "min-h-9 flex-1 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink"
                }
                on:click=move |_| mode.set(value.to_string())
            >
                {text}
            </button>
        }
    };

    view! {
        <Dialog title=format!("Ngoại lệ: {name}") on_close=on_close>
            <form
                class="flex flex-col gap-3.5 px-5 pb-5 pt-4"
                on:submit=move |ev: leptos::ev::SubmitEvent| {
                    ev.prevent_default();
                    error.set(None);
                    if person.get().is_empty() {
                        error.set(Some("Chọn người cần đặt ngoại lệ.".to_string()));
                        return;
                    }
                    if reason.get().trim().is_empty() {
                        error.set(Some("Nhập lý do.".to_string()));
                        return;
                    }
                    save.dispatch((person.get(), mode.get(), reason.get()));
                }
            >
                <ul class="m-0 flex list-none flex-col gap-2 p-0">{list}</ul>
                <div class="flex flex-col gap-2.5 rounded-[10px] border border-ui-line bg-ui-chip-soft p-3.5">
                    <p class="m-0 text-xs font-semibold text-ui-muted">"Thêm ngoại lệ"</p>
                    <select
                        class=SELECT_CLASS
                        aria-label="Chọn người"
                        prop:value=move || person.get()
                        on:change=move |ev| person.set(event_target_value(&ev))
                    >
                        <option value="">"Chọn người"</option>
                        {options}
                    </select>
                    <div class="flex gap-2">{mode_button("SHOW", "Luôn hiện")} {mode_button("HIDE", "Luôn ẩn")}</div>
                    <input
                        type="text"
                        maxlength="200"
                        placeholder="Lý do (bắt buộc, tối đa 200 ký tự)"
                        aria-label="Lý do"
                        class=SELECT_CLASS
                        prop:value=move || reason.get()
                        on:input=move |ev| reason.set(event_target_value(&ev))
                    />
                </div>
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Đóng"</button>
                    <button type="submit" data-main="" class=SUBMIT_CLASS disabled=move || pending() || person.get().is_empty()>
                        {move || if save.pending().get() { "Đang lưu..." } else { "Lưu ngoại lệ" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}

fn role_of(accounts: &[crate::api::settings::AccountItem], user_id: &str) -> &'static str {
    accounts.iter().find(|a| a.id == user_id).map(|a| role_label(&a.role)).unwrap_or("")
}
