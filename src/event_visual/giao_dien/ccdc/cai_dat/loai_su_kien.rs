//! Khung "Loại sự kiện" (3.1, task-ccdc-cai-dat.md 21/12/2026): một danh sách chung cho mọi bộ phận; bộ phận thêm được
//! loại riêng, loại riêng chỉ bộ phận đó thấy. Loại chung chỉ quản trị viên thêm / sửa / xóa; loại riêng thì người sửa
//! được bộ phận. Cột: Loại sự kiện · Phạm vi (Chung / Riêng của bộ phận) · Xóa. Lưu chỉ sáng khi có thay đổi.

use super::super::chung::*;
use super::{luu_khung, LocBoPhan};
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;

#[component]
pub fn LoaiSuKien(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    let goc = s.loai_su_kien.clone();
    let dong = RwSignal::new(goc.clone());
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let mo = expect_context::<super::MoKhung>().loai;
    let sua_chung = s.sua_loai_chung;
    let sua_rieng = s.sua_tc;
    let bp = s.bo_phan_tc.clone();
    let ten_bp = s.bo_phan_chon.iter().find(|b| b.ma == bp).map(|b| b.ten.clone()).unwrap_or_else(|| bp.clone());
    let doi = Memo::new(move |_| dong.with(|d| *d != goc));
    let them = move |rieng: bool| {
        mo.set(true);
        dong.update(|d| d.push(LoaiSuKienCcdc { id: String::new(), ten: String::new(), rieng }));
    };
    let luu = {
        let bp = bp.clone();
        move |_| {
            let (rows, bp) = (dong.get_untracked(), bp.clone());
            luu_khung(dang, msg, tai_lai, move || ccdc_luu_loai_su_kien(bp, rows));
        }
    };
    let hang = move || {
        let ten_bp = ten_bp.clone();
        dong.get()
            .into_iter()
            .enumerate()
            .map(|(i, x)| {
                let sua = if x.rieng { sua_rieng } else { sua_chung };
                let nhan = if x.rieng { format!("Riêng · {ten_bp}") } else { "Chung".to_string() };
                view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="px-2 py-1.5">
                            <input
                                class=format!("{O_CHU} font-semibold")
                                placeholder="Loại sự kiện"
                                disabled=!sua
                                prop:value=x.ten.clone()
                                on:input=move |ev| { let v = event_target_value(&ev); dong.update(|d| if let Some(r) = d.get_mut(i) { r.ten = v }) }
                            />
                        </td>
                        <td class="px-2 py-1.5">
                            <span class=if x.rieng { "rounded-md bg-[#e8eefb] px-2 py-0.5 text-xs font-semibold text-[#2f4f9a]" } else { "rounded-md bg-ui-chip px-2 py-0.5 text-xs font-semibold text-ui-ink-2" }>{nhan}</span>
                        </td>
                        <td class="px-2 py-1.5 text-center">
                            <button type="button" class=NUT_XOA aria-label="Xóa" disabled=!sua on:click=move |_| dong.update(|d| { if i < d.len() { d.remove(i); } })>"🗑"</button>
                        </td>
                    </tr>
                }
            })
            .collect_view()
    };
    let co_sua = sua_chung || sua_rieng;
    view! {
        <section class=format!("{KHUNG} max-w-[45rem]")>
            <div class="flex flex-wrap items-center gap-2 border-b border-ui-line px-4 py-2.5">
                <h2 class="m-0 text-base font-bold">"Loại sự kiện"</h2>
                <NutAnHien mo/>
                <LocBoPhan s=s.clone()/>
                <span class="ml-auto"><LoiNhan msg/></span>
                {sua_chung.then(|| view! { <button type="button" class=NUT on:click=move |_| them(false)>"+ Thêm loại chung"</button> })}
                {sua_rieng.then(|| view! { <button type="button" class=NUT on:click=move |_| them(true)>"+ Thêm loại riêng"</button> })}
                {co_sua.then(|| view! { <button type="button" class=NUT_CHINH on:click=luu.clone() disabled=move || dang.get() || !doi.get()>"Lưu"</button> })}
            </div>
            <Show when=move || mo.get()>
                <table class="w-full border-collapse text-sm">
                    <thead>
                        <tr>
                            <th class=TH>"Loại sự kiện"</th>
                            <th class=format!("{TH} w-48")>"Phạm vi"</th>
                            <th class=format!("{TH} w-16 text-center!")>"Xóa"</th>
                        </tr>
                    </thead>
                    <tbody>{hang.clone()}</tbody>
                </table>
            </Show>
        </section>
    }
}
