//! Section B of the Cài đặt tab: which key each app uses. One `<select>` per app; a change is saved at once.

use leptos::prelude::*;

use crate::api::google_keys::{set_app_google_key, AppKeyItem, GoogleKeyItem};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use super::chung::{KeysCtx, NETWORK_ERROR, app_label, present_apps};

/// One app row: name + the key `<select>` ("Mặc định (<name>)" first, then every key by name).
#[component]
fn DongUngDung(code: &'static str, label: &'static str, picked: Option<String>, keys: Vec<GoogleKeyItem>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<KeysCtx>();
    let default_name = keys.iter().find(|k| k.is_default).map(|k| k.name.clone()).unwrap_or_default();
    let action = Action::new(move |key_id: &Option<String>| {
        let key_id = key_id.clone();
        async move { set_app_google_key(code.to_string(), key_id).await }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, format!("Đã đổi khóa cho {label}"));
            ctx.keys_rev.update(|n| *n += 1);
        }
        Some(Ok(r)) => {
            toasts.push(false, r.message);
            // Show the real choice again
            ctx.keys_rev.update(|n| *n += 1);
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });
    let picked_known = picked.as_ref().is_some_and(|p| keys.iter().any(|k| &k.id == p));
    view! {
        <div class="flex flex-col gap-1 md:grid md:grid-cols-[13.75rem_minmax(0,1fr)] md:items-center md:gap-3" data-app-row=code>
            <span class="text-[0.8125rem] font-semibold md:font-medium">{label}</span>
            <select
                class="box-border min-h-11 w-full max-w-[26.25rem] rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink focus:border-ui-accent-2 focus:outline-none disabled:opacity-60 md:min-h-9"
                aria-label=format!("Khóa cho {label}")
                disabled=move || pending.get()
                on:change=move |ev| {
                    let v = event_target_value(&ev);
                    action.dispatch((!v.is_empty()).then_some(v));
                }
            >
                <option value="" selected=!picked_known>{format!("Mặc định ({default_name})")}</option>
                {keys
                    .iter()
                    .map(|k| {
                        let on = picked.as_deref() == Some(k.id.as_str());
                        view! { <option value=k.id.clone() selected=on>{k.name.clone()}</option> }
                    })
                    .collect_view()}
            </select>
        </div>
    }
}

#[component]
pub(super) fn UngDungKhoa() -> impl IntoView {
    let ctx = expect_context::<KeysCtx>();
    let (keys, app_keys) = (ctx.keys, ctx.app_keys);
    view! {
        <p class="m-0 mb-3 text-xs text-ui-muted">
            "Mọi nguồn trong một ứng dụng dùng chung khóa đã chọn. Xóa một khóa thì các ứng dụng đang dùng nó tự chuyển về khóa Mặc định."
        </p>
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || Suspend::new(async move {
                let list = keys.await;
                let picks = app_keys.await;
                match (list, picks) {
                    (Ok(list), Ok(_)) if list.is_empty() => view! {
                        <p class="m-0 text-[0.8125rem] text-ui-muted" data-testid="b-chua-co-khoa">"Chưa có khóa nào. Thêm khóa ở mục A trước, rồi chọn khóa cho từng ứng dụng ở đây."</p>
                    }
                    .into_any(),
                    (Ok(list), Ok(picks)) => {
                        let rows = present_apps()
                            .map(|(code, _)| {
                                let picked = picks.iter().find(|p: &&AppKeyItem| p.app == code).and_then(|p| p.key_id.clone());
                                view! { <DongUngDung code=code label=app_label(code) picked=picked keys=list.clone() /> }
                            })
                            .collect_view();
                        view! { <div class="flex flex-col gap-3" data-testid="bang-ung-dung">{rows}</div> }.into_any()
                    }
                    (Err(_), _) | (_, Err(_)) => view! { <ErrorNotice title="Không tải được cài đặt khóa." message=super::khoa_google::LOAD_ERROR_TEXT.to_string() /> }.into_any(),
                }
            })}
        </Transition>
    }
}
