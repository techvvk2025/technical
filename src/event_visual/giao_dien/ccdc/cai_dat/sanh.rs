//! Ô 14: Sảnh – số line. GRAND FELIX = 9 (Cố định); sảnh khác nhập tay (Nhập tay), "+ Thêm sảnh", "Lưu", Xóa từng dòng.
//! Bấm Xóa chỉ bỏ dòng trên màn hình; bấm Lưu mới ghi.

use super::super::chung::*;
use super::loi;
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;

#[component]
pub fn Sanh(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    let goc = s.sanh.clone();
    let dong = RwSignal::new(goc.clone());
    let doi = Memo::new(move |_| dong.with(|d| *d != goc));
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let mo = expect_context::<super::MoKhung>().sanh;
    let sua = s.sua_sanh;
    let them = move |_| { mo.set(true); dong.update(|d| d.push(SanhCcdc { id: String::new(), ten: String::new(), so_line: None })) };
    let luu = move |_| {
        dang.set(true);
        msg.set(None);
        let rows = dong.get_untracked();
        leptos::task::spawn_local(async move {
            match ccdc_luu_sanh(rows).await {
                Ok(m) => {
                    msg.set(Some(Ok(m)));
                    tai_lai.run(());
                }
                Err(e) => msg.set(Some(Err(loi(&e)))),
            }
            dang.set(false);
        });
    };
    let sanh_co_dinh = s.sanh_co_dinh.clone();
    let co_dinh = move || sanh_co_dinh
        .iter()
        .map(|(t, n)| {
            view! {
                <tr class="border-t border-ui-line-soft">
                    <td class="px-2 py-1.5 font-semibold">{t.clone()}</td>
                    <td class="px-2 py-1.5 text-center font-semibold">{*n}</td>
                    <td class="px-2 py-1.5"><span class="rounded-md bg-ui-chip px-2 py-0.5 text-xs font-semibold text-ui-ink-2">"Cố định"</span></td>
                    <td></td>
                </tr>
            }
        })
        .collect_view();
    let hang = move || {
        dong.get()
            .into_iter()
            .enumerate()
            .map(|(i, x)| {
                view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="px-2 py-1.5">
                            <input
                                class=O_CHU
                                disabled=!sua
                                prop:value=x.ten.clone()
                                on:input=move |ev| { let v = event_target_value(&ev); dong.update(|d| if let Some(r) = d.get_mut(i) { r.ten = v }) }
                            />
                        </td>
                        <td class="px-2 py-1.5 text-center">
                            <input
                                type="number"
                                min="1"
                                class=O_SO
                                disabled=!sua
                                prop:value=x.so_line.map(|n| n.to_string()).unwrap_or_default()
                                on:input=move |ev| { let v = so_nhap(&event_target_value(&ev)); dong.update(|d| if let Some(r) = d.get_mut(i) { r.so_line = v }) }
                            />
                        </td>
                        <td class="px-2 py-1.5"><span class="rounded-md bg-[#e8eefb] px-2 py-0.5 text-xs font-semibold text-[#2f4f9a]">"Nhập tay"</span></td>
                        <td class="px-2 py-1.5 text-center">
                            <button type="button" class=NUT_XOA aria-label="Xóa" disabled=!sua on:click=move |_| dong.update(|d| { if i < d.len() { d.remove(i); } })>"🗑"</button>
                        </td>
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <section class=format!("{KHUNG} max-w-[640px]")>
            <div class="flex flex-wrap items-center gap-2 border-b border-ui-line px-4 py-2.5">
                <h2 class="m-0 text-base font-bold">"Sảnh – số line"</h2>
                <NutAnHien mo/>
                <span class="ml-auto"><LoiNhan msg/></span>
                {sua.then(|| view! {
                    <button type="button" class=NUT on:click=them>"+ Thêm sảnh"</button>
                    <button type="button" class=NUT_CHINH on:click=luu disabled=move || dang.get() || !doi.get()>"Lưu"</button>
                })}
            </div>
            <Show when=move || mo.get()>
            <table class="w-full border-collapse text-sm">
                <thead>
                    <tr>
                        <th class=TH>"Sảnh"</th>
                        <th class=format!("{TH} w-24 text-center!")>"Số line"</th>
                        <th class=format!("{TH} w-28")>"Nguồn"</th>
                        <th class=format!("{TH} w-16 text-center!")>"Xóa"</th>
                    </tr>
                </thead>
                <tbody>{co_dinh.clone()}{hang}</tbody>
            </table>
            </Show>
        </section>
    }
}
