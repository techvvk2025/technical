//! Danh sách vật tư / thiết bị cần mua: dùng chung cho Kết quả sửa chữa (Thiếu vật tư) và cửa sổ Thêm vật tư (thêm ô "Đã có").

use leptos::prelude::*;
use crate::sua_chua::api::*;

pub(super) fn dong_trong() -> PartInput {
    PartInput { kind: "VAT_TU".into(), name: String::new(), quantity: 1, have: false }
}

/// Dòng đã lưu của phiếu; chưa có thì một dòng trống.
pub(super) fn tu_phieu(parts: &[PartItem]) -> Vec<PartInput> {
    if parts.is_empty() {
        return vec![dong_trong()];
    }
    parts.iter().map(|p| PartInput { kind: p.kind.clone(), name: p.name.clone(), quantity: p.quantity as i64, have: p.have }).collect()
}

#[component]
pub(super) fn PartsRows(parts: RwSignal<Vec<PartInput>>, #[prop(into)] title: String, #[prop(optional)] with_have: bool) -> impl IntoView {
    let set = move |i: usize, f: Box<dyn FnOnce(&mut PartInput)>| parts.update(|v| if let Some(x) = v.get_mut(i) { f(x) });
    // Điện thoại: Loại 88px · Tên co giãn · Số lượng 52px · ×; có ô "Đã có" thì ô này xuống dòng dưới tên
    let grid = if with_have {
        "grid grid-cols-[5.5rem_minmax(0,1fr)_3.25rem_2rem] items-center gap-1.5 sm:grid-cols-[6.875rem_minmax(0,1fr)_5rem_5rem_2rem] sm:gap-2"
    } else {
        "grid grid-cols-[5.5rem_minmax(0,1fr)_3.25rem_2rem] items-center gap-1.5 sm:grid-cols-[6.875rem_minmax(0,1fr)_5rem_2rem] sm:gap-2"
    };
    view! {
        <div class="space-y-2 rounded-xl border border-white/10 bg-slate-950/40 p-3">
            <p class="text-xs font-medium text-slate-400">{title}</p>
            {move || parts.get().into_iter().enumerate().map(|(i, p)| view! {
                <div class=grid>
                    <select aria-label="Loại" class="h-10 w-full rounded-xl border border-white/10 bg-slate-900/70 px-2 text-sm text-white" prop:value=p.kind.clone()
                        on:change=move |ev| { let v = event_target_value(&ev); set(i, Box::new(move |x| x.kind = v)) }>
                        <option class="bg-slate-900" value="VAT_TU" selected=p.kind == "VAT_TU">"Vật tư"</option>
                        <option class="bg-slate-900" value="THIET_BI" selected=p.kind == "THIET_BI">"Thiết bị"</option>
                    </select>
                    <input aria-label="Tên" class="h-10 w-full min-w-0 rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white" placeholder="Tên vật tư / thiết bị" maxlength="120" prop:value=p.name.clone()
                        on:input=move |ev| { let v = event_target_value(&ev); set(i, Box::new(move |x| x.name = v)) } />
                    <input aria-label="Số lượng" class="h-10 w-full rounded-xl border border-white/10 bg-slate-900/70 px-2 text-sm text-white" type="number" min="1" prop:value=p.quantity.to_string()
                        on:change=move |ev| { let v = event_target_value(&ev).trim().parse().unwrap_or(1); set(i, Box::new(move |x| x.quantity = v)) } />
                    {with_have.then(|| view! {
                        <label class="order-last col-span-4 flex items-center gap-1.5 text-xs text-slate-200 sm:order-none sm:col-span-1">
                            <input type="checkbox" class="size-4" prop:checked=p.have on:change=move |ev| { let v = event_target_checked(&ev); set(i, Box::new(move |x| x.have = v)) } />
                            "Đã có"
                        </label>
                    })}
                    <button type="button" aria-label="Xóa dòng" class="size-8 rounded-full text-slate-400 hover:bg-white/10 hover:text-white" on:click=move |_| parts.update(|v| { if v.len() > 1 { v.remove(i); } else { v[0] = dong_trong(); } })>"×"</button>
                </div>
            }).collect_view()}
            <button type="button" class="text-xs text-cyan-300 underline" on:click=move |_| parts.update(|v| if v.len() < 30 { v.push(dong_trong()) })>"+ Thêm dòng"</button>
        </div>
    }
}
