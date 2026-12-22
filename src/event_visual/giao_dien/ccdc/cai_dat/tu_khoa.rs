//! Khung "Bảng từ khóa món" (4a: ô 14 Thực đơn của BEO) và "Bảng từ khóa thức uống" (ô 16 Thức uống; người dùng đồng ý
//! 21/12/2026: nhập trong app, giống bảng từ khóa món). Mỗi từ khóa gắn một hoặc nhiều dụng cụ và số lượng; món trong
//! thực đơn (hoặc chữ ô Thức uống) chứa từ khóa thì cộng dụng cụ tương ứng.
//! - Số lượng là số cho mỗi khách. Ô "Món chia" (thực đơn): khi BEO ghi "chia món tại bàn" thì dụng cụ đó tính theo bàn
//!   (5a); "Portion" vẫn theo khách. Ô "Theo bàn" (thức uống): dụng cụ đó luôn tính theo bàn (ví dụ jug).
//! - Set Chay tính riêng theo số khách chay (7a).
//! Lưu chỉ sáng khi có thay đổi so với đã lưu.

use super::super::chung::*;
use super::{luu_khung, LocBoPhan};
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;

#[component]
pub fn TuKhoa(s: CcdcSettings, thuc_uong: bool, tai_lai: Callback<()>) -> impl IntoView {
    let goc = if thuc_uong { s.tu_khoa_thuc_uong.clone() } else { s.tu_khoa_mon.clone() };
    let dong = RwSignal::new(goc.clone());
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let k = expect_context::<super::MoKhung>();
    let mo = if thuc_uong { k.tu_khoa_thuc_uong } else { k.tu_khoa_mon };
    let sua = s.sua_tc;
    let tb: Vec<(String, String)> = s.cach_tinh_tb.iter().map(|x| (x.id.clone(), x.ten.clone())).collect();
    let doi = Memo::new(move |_| dong.with(|d| *d != goc));
    let dau = tb.first().map(|x| x.0.clone()).unwrap_or_default();
    let dung_cu_moi = move |id: String| DungCuCcdc { thiet_bi_id: id, so_luong: Some(1), theo_ban: false };
    let them = {
        let dau = dau.clone();
        move |_| {
            mo.set(true);
            let d0 = dung_cu_moi(dau.clone());
            dong.update(|d| d.push(TuKhoaCcdc { id: String::new(), tu_khoa: String::new(), dung_cu: vec![d0] }));
        }
    };
    let luu = {
        let bp = s.bo_phan_tc.clone();
        move |_| {
            let (bp, rows) = (bp.clone(), dong.get_untracked());
            luu_khung(dang, msg, tai_lai, move || ccdc_luu_tu_khoa(bp, thuc_uong, rows));
        }
    };
    let chu_ban = if thuc_uong { "Theo bàn" } else { "Món chia" };
    let hang = move || {
        let (tb, dau) = (tb.clone(), dau.clone());
        dong.get()
            .into_iter()
            .enumerate()
            .map(|(i, x)| {
                let upd = move |f: Box<dyn Fn(&mut TuKhoaCcdc)>| dong.update(|d| if let Some(r) = d.get_mut(i) { f(r) });
                let dc = x
                    .dung_cu
                    .iter()
                    .enumerate()
                    .map(|(j, c)| {
                        let chon = c.thiet_bi_id.clone();
                        view! {
                            <div class="flex flex-wrap items-center gap-1.5 py-0.5">
                                <select
                                    class="h-8 max-w-56 rounded-md border border-ui-line-strong bg-ui-surface px-1 text-sm disabled:bg-ui-chip-soft"
                                    disabled=!sua
                                    on:change=move |ev| { let v = event_target_value(&ev); upd(Box::new(move |r| if let Some(c) = r.dung_cu.get_mut(j) { c.thiet_bi_id = v.clone() })) }
                                >
                                    {tb.iter().map(|(id, t)| view! { <option value=id.clone() selected=*id == chon>{t.clone()}</option> }).collect_view()}
                                </select>
                                <span class="text-xs text-ui-muted">"×"</span>
                                <input
                                    type="number"
                                    min="0"
                                    class=O_SO
                                    disabled=!sua
                                    prop:value=c.so_luong.map(|n| n.to_string()).unwrap_or_default()
                                    on:input=move |ev| { let v = so_nhap(&event_target_value(&ev)); upd(Box::new(move |r| if let Some(c) = r.dung_cu.get_mut(j) { c.so_luong = v })) }
                                />
                                <label class="flex items-center gap-1 text-xs text-ui-ink-2">
                                    <input type="checkbox" class="size-4 accent-ui-accent" disabled=!sua prop:checked=c.theo_ban on:change=move |ev| { let v = event_target_checked(&ev); upd(Box::new(move |r| if let Some(c) = r.dung_cu.get_mut(j) { c.theo_ban = v })) }/>
                                    {chu_ban}
                                </label>
                                <button type="button" class="cursor-pointer px-1 text-ui-muted hover:text-ui-danger disabled:cursor-default disabled:opacity-40" aria-label="Bỏ dụng cụ" disabled=!sua
                                    on:click=move |_| upd(Box::new(move |r| { if j < r.dung_cu.len() { r.dung_cu.remove(j); } }))>"×"</button>
                            </div>
                        }
                    })
                    .collect_view();
                let dau = dau.clone();
                view! {
                    <tr class="border-t border-ui-line-soft align-top">
                        <td class="ca-hang px-2 py-1.5">
                            <input
                                class=format!("{O_CHU} font-semibold")
                                placeholder=if thuc_uong { "Ví dụ: Bia" } else { "Ví dụ: Súp" }
                                disabled=!sua
                                prop:value=x.tu_khoa.clone()
                                on:input=move |ev| { let v = event_target_value(&ev); upd(Box::new(move |r| r.tu_khoa = v.clone())) }
                            />
                        </td>
                        <td class="ca-hang khoi px-2 py-1.5">
                            {dc}
                            {sua.then(|| view! {
                                <button type="button" class="mt-0.5 cursor-pointer text-xs text-ui-accent hover:underline"
                                    on:click=move |_| { let d0 = dung_cu_moi(dau.clone()); upd(Box::new(move |r| r.dung_cu.push(d0.clone()))) }>"+ Thêm dụng cụ"</button>
                            })}
                        </td>
                        <td class="o-xoa px-2 py-1.5 text-center">
                            <button type="button" class=NUT_XOA aria-label="Xóa" disabled=!sua on:click=move |_| dong.update(|d| { if i < d.len() { d.remove(i); } })>"🗑"</button>
                        </td>
                    </tr>
                }
            })
            .collect_view()
    };
    let (tieu_de, goi_y) = if thuc_uong {
        ("Bảng từ khóa thức uống", "Chữ ở ô Thức uống của BEO chứa từ khóa thì cộng dụng cụ: số lượng × số khách; tích \"Theo bàn\" thì × số bàn.")
    } else {
        ("Bảng từ khóa món", "Món trong ô Thực đơn của BEO chứa từ khóa thì cộng dụng cụ: số lượng × số khách của set (set Chay theo số khách chay). Tích \"Món chia\": BEO ghi \"chia món tại bàn\" thì × số bàn.")
    };
    view! {
        <section class=KHUNG>
            <div class="flex flex-wrap items-center gap-2 border-b border-ui-line px-4 py-2.5">
                <h2 class="m-0 text-base font-bold">{tieu_de}</h2>
                <NutAnHien mo/>
                <LocBoPhan s=s.clone()/>
                <span class="ml-auto"><LoiNhan msg/></span>
                {sua.then(|| view! {
                    <button type="button" class=NUT on:click=them.clone()>"+ Thêm từ khóa"</button>
                    <button type="button" class=NUT_CHINH on:click=luu.clone() disabled=move || dang.get() || !doi.get()>"Lưu"</button>
                })}
            </div>
            <Show when=move || mo.get()>
                <p class="m-0 px-4 pt-2 text-xs text-ui-muted">{goi_y}</p>
                <table class="bang-the w-full border-collapse text-sm">
                    <thead>
                        <tr>
                            <th class=format!("{TH} w-56")>"Từ khóa"</th>
                            <th class=TH>"Dụng cụ · số lượng"</th>
                            <th class=format!("{TH} w-16 text-center!")>"Xóa"</th>
                        </tr>
                    </thead>
                    <tbody>{hang.clone()}</tbody>
                </table>
            </Show>
        </section>
    }
}
