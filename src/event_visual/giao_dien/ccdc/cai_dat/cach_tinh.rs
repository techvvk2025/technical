//! Khung "Cách tính" (3.2) và "Hệ số theo khách / theo bàn" (3.3 b, c), task-ccdc-cai-dat.md 21/12/2026.
//! - Cách tính: mỗi bộ phận một cách tính mặc định; từng thiết bị đổi được sang cách khác ("Theo mặc định" = theo bộ
//!   phận). Tấm sân khấu / catwalk app tự tính nên không có ở đây.
//! - Hệ số: thiết bị tính theo khách (số khách × hệ số) hoặc theo bàn (số bàn × hệ số); hệ số khác được theo loại sự
//!   kiện ("Mọi loại" dùng khi loại sự kiện của tiệc không có dòng riêng). Số lẻ làm tròn lên.
//! Lưu chỉ sáng khi có thay đổi so với đã lưu.

use super::super::chung::*;
use super::{luu_khung, LocBoPhan};
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;

const O_CHON: &str = "h-8 rounded-md border border-ui-line-strong bg-ui-surface px-1 text-sm disabled:bg-ui-chip-soft";

#[component]
pub fn CachTinh(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    let goc = (s.cach_tinh_mac_dinh.clone(), s.cach_tinh_tb.clone());
    let mac_dinh = RwSignal::new(goc.0.clone());
    let dong = RwSignal::new(goc.1.clone());
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let mo = expect_context::<super::MoKhung>().cach_tinh;
    let sua = s.sua_tc;
    let ds = s.cach_tinh_ds.clone();
    let doi = Memo::new(move |_| mac_dinh.get() != goc.0 || dong.with(|d| *d != goc.1));
    let luu = {
        let bp = s.bo_phan_tc.clone();
        move |_| {
            let (bp, md, rows) = (bp.clone(), mac_dinh.get_untracked(), dong.get_untracked());
            luu_khung(dang, msg, tai_lai, move || ccdc_luu_cach_tinh(bp, md, rows));
        }
    };
    let ds_md = ds.clone();
    let chon_md = move || {
        let hien = mac_dinh.get();
        ds_md.iter().map(|(m, t)| view! { <option value=m.clone() selected=*m == hien>{t.clone()}</option> }).collect_view()
    };
    let hang = move || {
        let ds = ds.clone();
        let ten_md = ds.iter().find(|(m, _)| *m == mac_dinh.get()).map(|(_, t)| t.clone()).unwrap_or_default();
        dong.get()
            .into_iter()
            .enumerate()
            .map(|(i, x)| {
                let hien = x.cach_tinh.clone();
                view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="ca-hang px-2 py-1.5 font-semibold">{x.ten.clone()}</td>
                        <td class="ca-hang px-2 py-1.5">
                            <select class=O_CHON disabled=!sua on:change=move |ev| { let v = event_target_value(&ev); dong.update(|d| if let Some(r) = d.get_mut(i) { r.cach_tinh = v }) }>
                                <option value="" selected=hien.is_empty()>{format!("Theo mặc định ({ten_md})")}</option>
                                {ds.iter().map(|(m, t)| view! { <option value=m.clone() selected=*m == hien>{t.clone()}</option> }).collect_view()}
                            </select>
                        </td>
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <section class=format!("{KHUNG} max-w-[720px]")>
            <div class="flex flex-wrap items-center gap-2 border-b border-ui-line px-4 py-2.5">
                <h2 class="m-0 text-base font-bold">"Cách tính"</h2>
                <NutAnHien mo/>
                <LocBoPhan s=s.clone()/>
                <span class="ml-auto"><LoiNhan msg/></span>
                {sua.then(|| view! { <button type="button" class=NUT_CHINH on:click=luu.clone() disabled=move || dang.get() || !doi.get()>"Lưu"</button> })}
            </div>
            <Show when=move || mo.get()>
                <div class="flex flex-wrap items-center gap-2 px-4 py-2 text-sm">
                    <span class="text-ui-muted">"Cách tính mặc định của bộ phận"</span>
                    <select class=O_CHON disabled=!sua on:change=move |ev| mac_dinh.set(event_target_value(&ev))>{chon_md.clone()}</select>
                </div>
                <table class="bang-the w-full border-collapse text-sm">
                    <thead>
                        <tr>
                            <th class=TH>"Thiết bị"</th>
                            <th class=format!("{TH} w-64")>"Cách tính"</th>
                        </tr>
                    </thead>
                    <tbody>{hang.clone()}</tbody>
                </table>
            </Show>
        </section>
    }
}

#[component]
pub fn HeSo(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    let goc = s.he_so.clone();
    let dong = RwSignal::new(goc.clone());
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let mo = expect_context::<super::MoKhung>().he_so;
    let sua = s.sua_tc;
    // thiết bị chọn được: mọi thiết bị của bộ phận (trừ tấm sân khấu / catwalk)
    let tb: Vec<(String, String)> = s.cach_tinh_tb.iter().map(|x| (x.id.clone(), x.ten.clone())).collect();
    let loai: Vec<String> = s.loai_su_kien.iter().map(|l| l.ten.clone()).collect();
    let doi = Memo::new(move |_| dong.with(|d| *d != goc));
    let them = {
        let tb = tb.clone();
        move |_| {
            mo.set(true);
            let dau = tb.first().map(|x| x.0.clone()).unwrap_or_default();
            dong.update(|d| d.push(HeSoCcdc { thiet_bi_id: dau.clone(), loai_su_kien: String::new(), he_so: None }));
        }
    };
    let luu = {
        let bp = s.bo_phan_tc.clone();
        move |_| {
            let (bp, rows) = (bp.clone(), dong.get_untracked());
            luu_khung(dang, msg, tai_lai, move || ccdc_luu_he_so(bp, rows));
        }
    };
    let hang = move || {
        let (tb, loai) = (tb.clone(), loai.clone());
        dong.get()
            .into_iter()
            .enumerate()
            .map(|(i, x)| {
                let (chon_tb, chon_loai) = (x.thiet_bi_id.clone(), x.loai_su_kien.clone());
                let lech = !chon_loai.is_empty() && !loai.iter().any(|l| l.to_lowercase() == chon_loai.to_lowercase());
                view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="ca-hang px-2 py-1.5">
                            <select class=O_CHON disabled=!sua on:change=move |ev| { let v = event_target_value(&ev); dong.update(|d| if let Some(r) = d.get_mut(i) { r.thiet_bi_id = v }) }>
                                {tb.iter().map(|(id, t)| view! { <option value=id.clone() selected=*id == chon_tb>{t.clone()}</option> }).collect_view()}
                            </select>
                        </td>
                        <td class="ca-hang px-2 py-1.5">
                            <select class=O_CHON disabled=!sua on:change=move |ev| { let v = event_target_value(&ev); dong.update(|d| if let Some(r) = d.get_mut(i) { r.loai_su_kien = v }) }>
                                <option value="" selected=chon_loai.is_empty()>"Mọi loại"</option>
                                {loai.iter().map(|l| view! { <option value=l.clone() selected=l.to_lowercase() == chon_loai.to_lowercase()>{l.clone()}</option> }).collect_view()}
                                {lech.then(|| view! { <option value=chon_loai.clone() selected=true>{format!("{chon_loai} (không còn trong danh sách)")}</option> })}
                            </select>
                        </td>
                        <td class="px-2 py-1.5 text-center" data-nhan="Hệ số">
                            <input
                                type="number"
                                min="0"
                                step="0.1"
                                class=O_SO
                                disabled=!sua
                                prop:value=x.he_so.map(|n| n.to_string()).unwrap_or_default()
                                on:input=move |ev| { let v = event_target_value(&ev).trim().replace(',', ".").parse::<f64>().ok(); dong.update(|d| if let Some(r) = d.get_mut(i) { r.he_so = v }) }
                            />
                        </td>
                        <td class="o-xoa px-2 py-1.5 text-center">
                            <button type="button" class=NUT_XOA aria-label="Xóa" disabled=!sua on:click=move |_| dong.update(|d| { if i < d.len() { d.remove(i); } })>"🗑"</button>
                        </td>
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <section class=format!("{KHUNG} max-w-[720px]")>
            <div class="flex flex-wrap items-center gap-2 border-b border-ui-line px-4 py-2.5">
                <h2 class="m-0 text-base font-bold">"Hệ số theo khách / theo bàn"</h2>
                <NutAnHien mo/>
                <LocBoPhan s=s.clone()/>
                <span class="ml-auto"><LoiNhan msg/></span>
                {sua.then(|| view! {
                    <button type="button" class=NUT on:click=them.clone()>"+ Thêm hệ số"</button>
                    <button type="button" class=NUT_CHINH on:click=luu.clone() disabled=move || dang.get() || !doi.get()>"Lưu"</button>
                })}
            </div>
            <Show when=move || mo.get()>
                <p class="m-0 px-4 pt-2 text-xs text-ui-muted">"Theo khách: số khách (đảm bảo + dự phòng) × hệ số. Theo bàn: số bàn ở ô Sắp xếp của BEO (gồm bàn dự phòng) × hệ số. Số lẻ làm tròn lên."</p>
                <table class="bang-the w-full border-collapse text-sm">
                    <thead>
                        <tr>
                            <th class=TH>"Thiết bị"</th>
                            <th class=TH>"Loại sự kiện"</th>
                            <th class=format!("{TH} w-24 text-center!")>"Hệ số"</th>
                            <th class=format!("{TH} w-16 text-center!")>"Xóa"</th>
                        </tr>
                    </thead>
                    <tbody>{hang.clone()}</tbody>
                </table>
            </Show>
        </section>
    }
}
