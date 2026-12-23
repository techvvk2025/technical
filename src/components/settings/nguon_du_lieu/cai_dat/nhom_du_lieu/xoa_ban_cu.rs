//! "Xóa bản cũ" (mockup `…_XoaBanCu`): numbers of the old and the new copy, the tick "Tôi đã kiểm tra…", then the old
//! copy is removed for good (written to the change log).

use leptos::prelude::*;

use crate::api::databases::{count_text, delete_old_copy, old_copy_info, percent, size_text, DataGroupItem};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::super::chung::{CANCEL_BTN, DANGER_BTN, ERROR_BOX, NETWORK_ERROR};
use super::super::database::DbCtx;
use super::GroupsCtx;

const ROW: &str = "grid grid-cols-1 gap-0.5 border-b border-ui-line-soft py-2 last:border-b-0 md:grid-cols-[8.125rem_minmax(0,1fr)] md:gap-3";

#[component]
pub(in super::super) fn XoaBanCu(item: DataGroupItem, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let groups = expect_context::<GroupsCtx>();
    let dbs = expect_context::<DbCtx>();
    let checked = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let code = item.code.clone();
    let info = Action::new(move |_: &()| {
        let code = code.clone();
        async move { old_copy_info(code).await }
    });
    Effect::new(move |_| {
        info.dispatch(());
    });
    let code = item.code.clone();
    let remove = Action::new(move |ok: &bool| {
        let (code, ok) = (code.clone(), *ok);
        async move { delete_old_copy(code, ok).await }
    });
    let pending = remove.pending();
    Effect::new(move |_| match remove.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            groups.rev.update(|n| *n += 1);
            dbs.rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let app = item.app.clone();
    view! {
        <Dialog title=format!("Xóa bản cũ của \"{}\"?", item.name) on_close=on_close narrow=true>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4 text-sm" data-testid="hop-xoa-ban-cu">
                {move || match info.value().get() {
                    None => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Đang đếm dữ liệu hai bên…"</p> }.into_any(),
                    Some(Err(_)) => view! { <p class=ERROR_BOX role="alert">{NETWORK_ERROR}</p> }.into_any(),
                    Some(Ok(Err(m))) => view! { <p class=ERROR_BOX role="alert">{m}</p> }.into_any(),
                    Some(Ok(Ok(o))) => {
                        let after = match (o.used_after, o.limit) {
                            (Some(u), Some(l)) => format!("{} dùng {} / {} · {}%", o.old_name, size_text(u), size_text(l), percent(u, Some(l)).unwrap_or(0)),
                            (Some(u), None) => format!("{} dùng khoảng {} · Không rõ giới hạn", o.old_name, size_text(u)),
                            _ => format!("{}: chưa đọc được dung lượng", o.old_name),
                        };
                        let label = format!("Tôi đã kiểm tra {} trên {}, dữ liệu đủ và đúng.", app, o.new_name);
                        view! {
                            <div class="flex flex-col" data-testid="so-lieu-ban-cu">
                                <div class=ROW>
                                    <span class="text-[0.8125rem] text-ui-muted">"Bản cũ sẽ xóa"</span>
                                    <span><b>{o.old_name.clone()}</b>{format!(" · {} · {} dòng", size_text(o.old_bytes), count_text(o.old_rows))}</span>
                                </div>
                                <div class=ROW>
                                    <span class="text-[0.8125rem] text-ui-muted">"Đang dùng"</span>
                                    <span><b>{o.new_name.clone()}</b>{format!(" · {} dòng · chuyển lúc {}", count_text(o.new_rows), o.moved_at)}</span>
                                </div>
                                <div class=ROW>
                                    <span class="text-[0.8125rem] text-ui-muted">"Sau khi xóa"</span>
                                    <span>{after}</span>
                                </div>
                            </div>
                            <label class="flex cursor-pointer items-start gap-2 text-[0.8125rem]">
                                <input type="checkbox" class="mt-0.5 size-4" data-testid="da-kiem-tra"
                                    prop:checked=move || checked.get() on:change=move |ev| checked.set(event_target_checked(&ev)) />
                                <span>{label}</span>
                            </label>
                            <div class="rounded-[10px] bg-ui-late-bg px-3 py-2.5 text-[0.8125rem] text-ui-late-ink">
                                {format!("Bản cũ bị xóa khỏi {}, ", o.old_name)} <b>"không lấy lại được"</b> ". Việc xóa được ghi vào Nhật ký thay đổi."
                            </div>
                        }.into_any()
                    }
                }}
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" data-main="" class=DANGER_BTN
                        disabled=move || !checked.get() || pending.get() || !matches!(info.value().get(), Some(Ok(Ok(_))))
                        on:click=move |_| { error.set(None); remove.dispatch(checked.get_untracked()); }>
                        {move || if pending.get() { "Đang xóa…" } else { "Xóa bản cũ" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
