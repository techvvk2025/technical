//! "Tạo danh sách" / "Cột": tên và bộ cột. 9 cột gốc không xóa được; Admin thêm cột riêng. Bản vẽ: NguonDuLieu_DLC_TaoDanhSach.

use leptos::prelude::*;

use super::super::chung::{CANCEL_CLASS, ERROR_CLASS, INPUT_CLASS, LABEL_CLASS, NETWORK_ERROR, SMALL_BTN_CLASS, SUBMIT_CLASS};
use super::{CHIP_TIN, TD, TH};
use crate::api::du_lieu_chung::{cot_goc, dlc_luu_danh_sach, Cot, DanhSach, Kieu, COT_THEM_TOI_DA};
use crate::components::modal::Modal;
use crate::components::toast::Toasts;

const TICK: &str = "size-4 accent-ui-accent-2";
const O_NHO: &str = "h-9 w-full min-w-[6.875rem] rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink";

/// Một hàng cột đang sửa; `stt` không đổi trong lúc cửa sổ mở (thêm / xóa hàng không làm mất chữ đang gõ).
#[derive(Clone, Copy)]
struct Hang {
    stt: usize,
    /// Cột đã lưu: không đổi kiểu
    da_luu: bool,
    cot: RwSignal<Cot>,
}

#[component]
pub(super) fn FormDanhSach(dang: Option<DanhSach>, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let sua = dang.is_some();
    let id = dang.as_ref().map(|d| d.id.clone()).unwrap_or_default();
    let ten = RwSignal::new(dang.as_ref().map(|d| d.ten.clone()).unwrap_or_default());
    let dau = dang.map(|d| d.cot).unwrap_or_else(|| cot_goc(None));
    let stt = StoredValue::new(dau.len());
    let hang = RwSignal::new(dau.into_iter().enumerate().map(|(i, c)| Hang { stt: i, da_luu: true, cot: RwSignal::new(c) }).collect::<Vec<_>>());
    // Ô mới tạo khi bấm nút vẫn thuộc cửa sổ này (đóng cửa sổ là bỏ hết)
    let chu = Owner::current();
    let them = move |_: leptos::ev::MouseEvent| {
        let c = Cot::default();
        let cot = match &chu {
            Some(o) => o.with(|| RwSignal::new(c)),
            None => RwSignal::new(c),
        };
        let i = stt.get_value();
        stt.set_value(i + 1);
        hang.update(|h| h.push(Hang { stt: i, da_luu: false, cot }));
    };
    let gom = move || (ten.get(), hang.with(|h| h.iter().map(|x| x.cot.get()).collect::<Vec<_>>()));
    let goc = untrack(gom);
    // Lưu chỉ sáng khi có thay đổi
    let doi = Memo::new(move |_| {
        let n = gom();
        n != goc && !n.0.trim().is_empty()
    });
    let so_them = Memo::new(move |_| hang.with(|h| h.iter().filter(|x| !x.cot.with(|c| c.goc)).count()));
    let du_cot = Signal::derive(move || so_them.get() >= COT_THEM_TOI_DA);
    let error = RwSignal::new(None::<String>);
    let save = Action::new(move |v: &(String, Vec<Cot>)| {
        let (id, (ten, cot)) = (id.clone(), v.clone());
        async move { dlc_luu_danh_sach(id, ten, cot).await }
    });
    let pending = save.pending();
    Effect::new(move |_| match save.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            on_saved.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.into())),
        None => {}
    });
    let ten_nut = if sua { "Lưu" } else { "Tạo danh sách" };

    view! {
        <Modal title=if sua { "Cột của danh sách" } else { "Tạo danh sách" } on_close=on_close wide=true>
            <label class="block">
                <span class=LABEL_CLASS>"Tên danh sách *"</span>
                <input
                    type="text" class=INPUT_CLASS maxlength="60" placeholder="Ví dụ: Vật tư"
                    prop:value=move || ten.get()
                    on:input=move |ev| ten.set(event_target_value(&ev))
                />
            </label>
            <p class="mb-1 mt-4 text-sm font-semibold text-white">
                "Cột " <span class="text-xs font-normal text-slate-400">{move || match so_them.get() { 0 => "9 cột gốc".to_string(), n => format!("9 cột gốc + {n} cột thêm") }}</span>
            </p>
            <p class="mb-2 text-xs text-slate-400">"Cột gốc: có ở mọi danh sách, không xóa được · Bắt buộc ghép: nguồn nào cũng phải có cột này · Dùng để tìm: có trong ô tìm kiếm"</p>
            <div class="overflow-x-auto">
                <table class="w-full border-separate border-spacing-0" data-testid="bang-cot">
                    <thead>
                        <tr>
                            <th class=TH>"Tên cột"</th>
                            <th class=TH>"Kiểu"</th>
                            <th class=TH>"Bắt buộc ghép"</th>
                            <th class=TH>"Dùng để tìm"</th>
                            <th class=TH></th>
                        </tr>
                    </thead>
                    <tbody>
                        <For each=move || hang.get() key=|h| h.stt let:h>
                            <HangCot h=h on_bo=Callback::new(move |_| hang.update(|v| v.retain(|x| x.stt != h.stt))) />
                        </For>
                    </tbody>
                </table>
            </div>
            <button type="button" class=format!("{SMALL_BTN_CLASS} mt-3") disabled=move || du_cot.get() on:click=them>"+ Thêm cột"</button>
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
            <div class="mt-6 flex flex-wrap justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button" class=SUBMIT_CLASS
                    disabled=move || pending.get() || !doi.get()
                    on:click=move |_| { error.set(None); save.dispatch(untrack(gom)); }
                >
                    {move || if pending.get() { "Đang lưu..." } else { ten_nut }}
                </button>
            </div>
        </Modal>
    }
}

#[component]
fn HangCot(h: Hang, on_bo: Callback<()>) -> impl IntoView {
    let c = h.cot.get_untracked();
    let cot = h.cot;
    let ten_hien = c.ten.clone();
    let tick_tim = view! {
        <input
            type="checkbox" class=TICK aria-label="Dùng để tìm"
            prop:checked=move || cot.with(|c| c.tim)
            on:change=move |ev| { let b = event_target_checked(&ev); cot.update(|c| c.tim = b); }
        />
    };
    if c.goc {
        return view! {
            <tr>
                <td class=format!("{TD} font-semibold")>{ten_hien}</td>
                <td class=TD>{c.kieu.ten()}</td>
                <td class=TD>{if c.bat_buoc { view! { <span class=CHIP_TIN>"Bắt buộc ghép"</span> }.into_any() } else { "—".into_any() }}</td>
                <td class=TD>{tick_tim}</td>
                <td class=format!("{TD} text-xs text-ui-muted")>"Cột gốc"</td>
            </tr>
        }
        .into_any();
    }
    let kieu = Kieu::ALL
        .into_iter()
        .enumerate()
        .map(|(i, k)| view! { <option value=i.to_string() selected=k == c.kieu>{k.ten()}</option> })
        .collect_view();
    view! {
        <tr data-testid="cot-them">
            <td class=TD>
                <input
                    type="text" class=O_NHO maxlength="60" aria-label="Tên cột" placeholder="Tên cột"
                    prop:value=move || cot.with(|c| c.ten.clone())
                    on:input=move |ev| { let v = event_target_value(&ev); cot.update(|c| c.ten = v); }
                />
            </td>
            <td class=TD>
                <select
                    class=O_NHO aria-label="Kiểu" disabled=h.da_luu
                    title=h.da_luu.then_some("Cột đã tạo thì không đổi kiểu được")
                    on:change=move |ev| {
                        let k = event_target_value(&ev).parse::<usize>().ok().and_then(|i| Kieu::ALL.get(i).copied()).unwrap_or_default();
                        cot.update(|c| c.kieu = k);
                    }
                >
                    {kieu}
                </select>
            </td>
            <td class=TD>
                <input
                    type="checkbox" class=TICK aria-label="Bắt buộc ghép"
                    prop:checked=move || cot.with(|c| c.bat_buoc)
                    on:change=move |ev| { let b = event_target_checked(&ev); cot.update(|c| c.bat_buoc = b); }
                />
            </td>
            <td class=TD>{tick_tim}</td>
            <td class=TD>
                <button type="button" class=SMALL_BTN_CLASS aria-label="Xóa cột" title="Xóa cột" on:click=move |_| on_bo.run(())>"×"</button>
            </td>
        </tr>
    }
    .into_any()
}
