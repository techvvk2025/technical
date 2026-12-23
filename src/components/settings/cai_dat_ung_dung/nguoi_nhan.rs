//! "Thông báo": chọn tài khoản nhận bong bóng của một ứng dụng.

use leptos::prelude::*;

use super::chung::{Actions, ScopeData, CANCEL_CLASS, CHECK_CLASS, SMALL_BUTTON_CLASS, SUBMIT_CLASS};
use crate::api::bong_bong::{bong_bong_luu, NguoiNhan};
use crate::api::settings::role_label;
use crate::components::ui::{Dialog, DialogActions};

#[component]
pub(super) fn NutNguoiNhan(ten: &'static str, nhan: NguoiNhan, scope: ScopeData, busy: RwSignal<bool>, actions: Actions) -> impl IntoView {
    let mo = RwSignal::new(false);
    let so = nhan.nhan.len();
    let chu = if so == 0 { "Chưa chọn ▾".to_string() } else { format!("{so} người ▾") };
    view! {
        <button type="button" class=SMALL_BUTTON_CLASS data-testid="nut-nguoi-nhan" disabled=move || busy.get() on:click=move |_| mo.set(true)>{chu}</button>
        {move || {
            let (nhan, scope) = (nhan.clone(), scope.clone());
            mo.get().then(move || view! { <Hop ten=ten nhan=nhan scope=scope busy=busy actions=actions on_close=Callback::new(move |_| mo.set(false)) /> })
        }}
    }
}

#[component]
fn Hop(ten: &'static str, nhan: NguoiNhan, scope: ScopeData, busy: RwSignal<bool>, actions: Actions, on_close: Callback<()>) -> impl IntoView {
    let NguoiNhan { app, nhan, khong_quyen } = nhan;
    let xep = |mut v: Vec<String>| {
        v.sort();
        v
    };
    let goc = StoredValue::new(xep(nhan.clone()));
    let chon = RwSignal::new(nhan);
    let doi = Memo::new(move |_| xep(chon.get()) != goc.get_value());
    let nguoi: Vec<_> = scope.accounts.into_iter().filter(|a| a.is_active).collect();
    let duoc = StoredValue::new(nguoi.iter().filter(|a| !khong_quyen.contains(&a.id)).map(|a| a.id.clone()).collect::<Vec<_>>());
    let dong = nguoi
        .into_iter()
        .map(|a| {
            let chan = khong_quyen.contains(&a.id);
            let phu = if chan {
                "Không có quyền xem".to_string()
            } else {
                [a.department_name.as_str(), role_label(&a.role)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
            };
            let (id, id2) = (a.id.clone(), a.id);
            view! {
                <label class=format!("flex min-h-10 items-center gap-2.5 border-b border-ui-line-soft px-1 text-sm text-ui-ink {}", if chan { "opacity-60" } else { "cursor-pointer" })>
                    <input
                        type="checkbox"
                        class=CHECK_CLASS
                        // Người mất quyền sau khi được chọn: vẫn bỏ chọn được
                        disabled=move || chan && !chon.with(|c| c.contains(&id))
                        prop:checked={ let id = id2.clone(); move || chon.with(|c| c.contains(&id)) }
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            chon.update(|c| { c.retain(|x| *x != id2); if on { c.push(id2.clone()); } });
                        }
                    />
                    <span class="min-w-0 flex-1 [overflow-wrap:anywhere]">{a.full_name}</span>
                    <span class="shrink-0 text-xs text-ui-muted">{phu}</span>
                </label>
            }
        })
        .collect_view();
    view! {
        <Dialog title=format!("Người nhận thông báo: {ten}") on_close=on_close>
            <div class="px-5 pb-5 pt-4">
            <div class="mb-2 flex gap-2">
                <button type="button" class=SMALL_BUTTON_CLASS on:click=move |_| chon.set(duoc.get_value())>"Chọn hết"</button>
                <button type="button" class=SMALL_BUTTON_CLASS on:click=move |_| chon.set(Vec::new())>"Bỏ hết"</button>
            </div>
            <div class="mb-3 max-h-[50vh] overflow-y-auto" data-testid="ds-nguoi-nhan">{dong}</div>
            <DialogActions>
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button"
                    class=SUBMIT_CLASS
                    data-main=""
                    disabled=move || !doi.get() || busy.get()
                    on:click=move |_| {
                        let (app, ids) = (app.clone(), chon.get_untracked().join(","));
                        on_close.run(());
                        actions.run(busy, async move { bong_bong_luu(app, ids).await });
                    }
                >
                    "Lưu"
                </button>
            </DialogActions>
            </div>
        </Dialog>
    }
}
