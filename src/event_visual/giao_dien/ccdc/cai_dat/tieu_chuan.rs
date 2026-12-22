//! Ô 6: Thông số tiêu chuẩn theo loại sự kiện — lọc Bộ phận · "+ Thêm loại sự kiện" · "Lưu".
//! Cột: Loại sự kiện · Bộ phận · Số line sảnh · Số khách (từ – đến) · Dự phòng (%) · thiết bị của bộ phận đang lọc
//! (theo Danh mục thiết bị; tấm sân khấu / catwalk app tự tính nên không có cột). Bảng cuộn ngang.
//! Chọn "(trống – bỏ dòng khi Lưu)" ở ô Loại sự kiện của một dòng rồi Lưu = bỏ dòng đó.
//! Loại sự kiện chọn từ khung "Loại sự kiện" (chung + riêng của bộ phận, 3.1). Cột thiết bị chỉ gồm thiết bị đang tính
//! theo bảng tiêu chuẩn (khung "Cách tính", 3.2). Lưu chỉ sáng khi có thay đổi.

use super::super::chung::*;
use super::loi;
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;

/// Số line chọn được (1–3 theo bản vẽ, thêm tới 9 cho sảnh lớn như GRAND FELIX).
const SO_LINE: [i32; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

#[component]
pub fn TieuChuan(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    let goc = s.tieu_chuan.clone();
    let dong = RwSignal::new(goc.clone());
    let doi = Memo::new(move |_| dong.with(|d| *d != goc));
    let loai: Vec<String> = s.loai_su_kien.iter().map(|l| l.ten.clone()).collect();
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let mo = expect_context::<super::MoKhung>().tieu_chuan;
    let sua = s.sua_tc;
    let bp = s.bo_phan_tc.clone();
    let cot = s.thiet_bi_cot.clone();
    let ds_bp = s.bo_phan_chon.clone();
    let them = {
        let (bp, cot) = (bp.clone(), cot.clone());
        move |_| {
            mo.set(true);
            dong.update(|d| {
                d.push(TieuChuanCcdc {
                    id: String::new(),
                    loai_su_kien: String::new(),
                    bo_phan: bp.clone(),
                    so_line: 1,
                    khach_tu: None,
                    khach_den: None,
                    du_phong: None,
                    so_luong: cot.iter().map(|(id, _)| (id.clone(), None)).collect(),
                })
            })
        }
    };
    let luu = {
        let bp = bp.clone();
        move |_| {
            dang.set(true);
            msg.set(None);
            let (rows, bp) = (dong.get_untracked(), bp.clone());
            leptos::task::spawn_local(async move {
                match ccdc_luu_tieu_chuan(bp, rows).await {
                    Ok(m) => {
                        msg.set(Some(Ok(m)));
                        tai_lai.run(());
                    }
                    Err(e) => msg.set(Some(Err(loi(&e)))),
                }
                dang.set(false);
            });
        }
    };
    let cot_dau = cot.clone();
    // Điện thoại không có hàng tiêu đề: tên thiết bị ghi ngay trong ô (`data-nhan`, kiểu `.bang-the`)
    let ten_cot: Vec<String> = cot_dau.iter().map(|(_, t)| t.clone()).collect();
    let dau_cot = move || cot_dau.iter().map(|(_, t)| view! { <th class=format!("{TH} min-w-20 text-center! align-bottom")>{t.clone()}</th> }).collect_view();
    let hang = move || {
        let ds_bp = ds_bp.clone();
        let loai = loai.clone();
        let ten_cot = ten_cot.clone();
        dong.get()
            .into_iter()
            .enumerate()
            .map(|(i, r)| {
                let upd = move |f: Box<dyn Fn(&mut TieuChuanCcdc)>| dong.update(|d| if let Some(x) = d.get_mut(i) { f(x) });
                let line = r.so_line;
                let chon_loai = r.loai_su_kien.trim().to_string();
                let lech = !chon_loai.is_empty() && !loai.iter().any(|l| l.to_lowercase() == chon_loai.to_lowercase());
                let o_sl = r
                    .so_luong
                    .iter()
                    .enumerate()
                    .map(|(j, (_, n))| {
                        view! {
                            <td class="px-1 py-1.5 text-center" data-nhan=ten_cot.get(j).cloned()>
                                <input
                                    type="number"
                                    min="0"
                                    class=O_SO
                                    disabled=!sua
                                    prop:value=n.map(|n| n.to_string()).unwrap_or_default()
                                    on:input=move |ev| { let v = so_nhap(&event_target_value(&ev)); upd(Box::new(move |x| if let Some(c) = x.so_luong.get_mut(j) { c.1 = v })) }
                                />
                            </td>
                        }
                    })
                    .collect_view();
                view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="ca-hang px-2 py-1.5">
                            <select
                                class="h-8 min-w-36 rounded-md border border-ui-line-strong bg-ui-surface px-1 text-sm font-semibold disabled:bg-ui-chip-soft"
                                disabled=!sua
                                on:change=move |ev| { let v = event_target_value(&ev); upd(Box::new(move |x| x.loai_su_kien = v.clone())) }
                            >
                                <option value="" selected=chon_loai.is_empty()>{if r.id.is_empty() { "Chọn loại sự kiện" } else { "(trống – bỏ dòng khi Lưu)" }}</option>
                                {loai.iter().map(|l| view! { <option value=l.clone() selected=l.to_lowercase() == chon_loai.to_lowercase()>{l.clone()}</option> }).collect_view()}
                                {lech.then(|| view! { <option value=chon_loai.clone() selected=true>{format!("{chon_loai} (không còn trong danh sách)")}</option> })}
                            </select>
                        </td>
                        <td class="px-2 py-1.5" data-nhan="Bộ phận"><NhanBoPhan ma=r.bo_phan.clone() ds=ds_bp.clone()/></td>
                        <td class="px-2 py-1.5 text-center" data-nhan="Số line sảnh">
                            <select
                                class="h-8 rounded-md border border-ui-line-strong bg-ui-surface px-1 text-sm"
                                disabled=!sua
                                on:change=move |ev| { let v = event_target_value(&ev).parse().unwrap_or(1); upd(Box::new(move |x| x.so_line = v)) }
                            >
                                {SO_LINE.iter().map(|n| view! { <option value=n.to_string() selected=*n == line>{*n}</option> }).collect_view()}
                            </select>
                        </td>
                        <td class="ca-hang whitespace-nowrap px-2 py-1.5 text-center" data-nhan="Số khách">
                            <input
                                type="number"
                                min="0"
                                class=O_SO
                                disabled=!sua
                                prop:value=r.khach_tu.map(|n| n.to_string()).unwrap_or_default()
                                on:input=move |ev| { let v = so_nhap(&event_target_value(&ev)); upd(Box::new(move |x| x.khach_tu = v)) }
                            />
                            " – "
                            <input
                                type="number"
                                min="0"
                                class=O_SO
                                disabled=!sua
                                prop:value=r.khach_den.map(|n| n.to_string()).unwrap_or_default()
                                on:input=move |ev| { let v = so_nhap(&event_target_value(&ev)); upd(Box::new(move |x| x.khach_den = v)) }
                            />
                        </td>
                        <td class="whitespace-nowrap px-2 py-1.5 text-center" data-nhan="Dự phòng">
                            <input
                                type="number"
                                min="0"
                                max="100"
                                class=format!("{O_SO} w-12!")
                                disabled=!sua
                                prop:value=r.du_phong.map(|n| n.to_string()).unwrap_or_default()
                                on:input=move |ev| { let v = so_nhap(&event_target_value(&ev)); upd(Box::new(move |x| x.du_phong = v)) }
                            />
                            <span class="ml-1 text-ui-muted">"%"</span>
                        </td>
                        {o_sl}
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <section class=KHUNG>
            <div class="flex flex-wrap items-center gap-2 border-b border-ui-line px-4 py-2.5">
                <h2 class="m-0 text-base font-bold">"Thông số tiêu chuẩn theo loại sự kiện"</h2>
                <NutAnHien mo/>
                <super::LocBoPhan s=s.clone()/>
                <span class="ml-auto"><LoiNhan msg/></span>
                {sua.then(|| view! {
                    <button type="button" class=NUT on:click=them.clone()>"+ Thêm loại sự kiện"</button>
                    <button type="button" class=NUT_CHINH on:click=luu.clone() disabled=move || dang.get() || !doi.get()>"Lưu"</button>
                })}
            </div>
            <Show when=move || mo.get()>
            <div class="bang-cuon">
                <table class="bang-the border-collapse text-sm">
                    <thead>
                        <tr>
                            <th class=format!("{TH} align-bottom")>"Loại sự kiện"</th>
                            <th class=format!("{TH} align-bottom")>"Bộ phận"</th>
                            <th class=format!("{TH} align-bottom text-center!")>"Số line sảnh"</th>
                            <th class=format!("{TH} align-bottom text-center!")>"Số khách"</th>
                            <th class=format!("{TH} align-bottom text-center!")>"Dự phòng"</th>
                            {dau_cot.clone()}
                        </tr>
                    </thead>
                    <tbody>{hang.clone()}</tbody>
                </table>
            </div>
            </Show>
        </section>
    }
}
