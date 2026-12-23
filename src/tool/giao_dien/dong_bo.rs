//! "Đồng bộ lại": sửa xong trên Google Sheet thì đọc lại nguồn một lần. Xem trước rồi mới lưu.

use leptos::prelude::*;

use super::super::api::tool_dlc_dong_bo;
use super::{NUT_CHINH, NUT_PHU};
use crate::api::du_lieu_chung::NguonTom;
use crate::components::format::fmt_int;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::components::ui::err_text;

#[component]
pub(super) fn DongBoLai(nguon: NguonTom, on_close: Callback<()>, on_xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let id = StoredValue::new(nguon.id);
    let dong_y = RwSignal::new(false);
    let xem = LocalResource::new(move || tool_dlc_dong_bo(id.get_value(), false, false));
    let luu = Action::new(move |_: &()| tool_dlc_dong_bo(id.get_value(), true, dong_y.get_untracked()));
    let ban = luu.pending();
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(p)) => {
            toasts.push(p.ok, p.message.clone());
            if p.ok {
                on_xong.run(());
            }
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    view! {
        <Modal title=format!("Đồng bộ lại: {}", nguon.ten) on_close=on_close>
            <Suspense fallback=|| view! { <p class="m-0 text-sm text-ui-muted">"Đang đọc Google Sheet…"</p> }>
                {move || Suspend::new(async move {
                    match xem.await {
                        Ok(p) if p.ok || !p.confirm_reason.is_empty() => {
                            let doi = p.new_rows + p.updated_rows + p.not_in_sheet_total;
                            let can = !p.confirm_reason.is_empty();
                            let so = [("Thêm mới", p.new_rows), ("Cập nhật", p.updated_rows), ("Ngừng", p.not_in_sheet_total), ("Không đổi", p.unchanged_rows), ("Lỗi", p.error_rows)]
                                .map(|(t, n)| view! { <div class="rounded-lg border border-ui-line px-2.5 py-1.5"><div class="text-xs text-ui-ink">{t}</div><div class="text-lg font-bold text-ui-ink">{fmt_int(n as i64)}</div></div> })
                                .collect_view();
                            view! {
                                <div class="grid grid-cols-5 gap-2" data-testid="so-dong-bo-lai">{so}</div>
                                {(doi == 0).then(|| view! { <p class="mb-0 mt-3 text-sm text-ui-muted">"Google Sheet không có gì mới so với app."</p> })}
                                {can.then(|| view! {
                                    <label class="mt-3 flex items-start gap-2 text-sm text-ui-late-ink">
                                        <input type="checkbox" class="mt-0.5 size-4 accent-ui-accent-2" prop:checked=move || dong_y.get() on:change=move |ev| dong_y.set(event_target_checked(&ev)) />
                                        {p.confirm_reason.clone()}
                                    </label>
                                })}
                                <div class="mt-4 flex justify-end gap-2">
                                    <button type="button" class=NUT_PHU on:click=move |_| on_close.run(())>"Đóng"</button>
                                    <button type="button" class=NUT_CHINH data-testid="nut-luu-dong-bo" disabled=move || doi == 0 || ban.get() || (can && !dong_y.get()) on:click=move |_| { luu.dispatch(()); }>
                                        {move || if ban.get() { "Đang đồng bộ…" } else { "Đồng bộ" }}
                                    </button>
                                </div>
                            }.into_any()
                        }
                        Ok(p) => view! { <p class="m-0 text-sm text-ui-late-ink">{p.message}</p> }.into_any(),
                        Err(e) => view! { <p class="m-0 text-sm text-ui-late-ink">{err_text(&e)}</p> }.into_any(),
                    }
                })}
            </Suspense>
        </Modal>
    }
}
