//! Ô 11: Danh mục thiết bị — STT · Thiết bị · Bộ phận · Có trong kho · Cộng dự phòng % · Hiện trên bảng · Xóa;
//! nút "+ Thêm thiết bị" · "Lưu". Xóa chỉ bỏ khỏi danh mục CC-DC (Danh sách thiết bị tổng giữ nguyên).
//! Thiết bị kiểu B đã có nhóm (ô 13, 4a): ô Có trong kho hiện số tự đếm, khóa không sửa tay.

use super::super::chung::*;
use super::loi;
use crate::event_visual::api::ccdc::*;
use leptos::prelude::*;

#[component]
pub fn DanhMuc(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    let goc = s.thiet_bi.clone();
    let dong = RwSignal::new(goc.clone());
    let doi = Memo::new(move |_| dong.with(|d| *d != goc));
    let msg = RwSignal::new(None::<Result<String, String>>);
    let dang = RwSignal::new(false);
    let mo = expect_context::<super::MoKhung>().danh_muc;
    let ds_bp = s.bo_phan_chon.clone();
    // bộ phận được thêm thiết bị: các bộ phận người này sửa được
    let them_bp: Vec<BoPhanCcdc> = s.bo_phan_chon.iter().filter(|b| s.sua_bo_phan.contains(&b.ma)).cloned().collect();
    let them_duoc = !them_bp.is_empty();
    let mac_dinh = them_bp.first().map(|b| b.ma.clone()).unwrap_or_default();
    let them = move |_| {
        mo.set(true);
        dong.update(|d| {
            d.push(ThietBiCcdc { id: String::new(), ten: String::new(), bo_phan: mac_dinh.clone(), co_trong_kho: 0, cong_du_phong: false, hien: true, tu_tinh: false, sua_duoc: true, tu_dem: false })
        })
    };
    let luu = move |_| {
        dang.set(true);
        msg.set(None);
        let rows = dong.get_untracked();
        leptos::task::spawn_local(async move {
            match ccdc_luu_danh_muc(rows).await {
                Ok(m) => {
                    msg.set(Some(Ok(m)));
                    tai_lai.run(());
                }
                Err(e) => msg.set(Some(Err(loi(&e)))),
            }
            dang.set(false);
        });
    };
    let co_sua = s.thiet_bi.iter().any(|t| t.sua_duoc) || them_duoc;
    let hang = move || {
        let ds_bp = ds_bp.clone();
        let them_bp = them_bp.clone();
        dong.get()
            .into_iter()
            .enumerate()
            .map(|(i, t)| {
                let moi = t.id.is_empty();
                let sua = t.sua_duoc;
                let set = move |f: Box<dyn Fn(&mut ThietBiCcdc)>| dong.update(|d| if let Some(x) = d.get_mut(i) { f(x) });
                let ten = if moi {
                    view! {
                        <input class=O_CHU placeholder="Tên thiết bị" prop:value=t.ten.clone() on:input=move |ev| { let v = event_target_value(&ev); set(Box::new(move |x| x.ten = v.clone())) }/>
                    }
                    .into_any()
                } else {
                    view! { <span class=if t.hien { "font-semibold" } else { "font-semibold text-ui-faint" }>{t.ten.clone()}</span> }.into_any()
                };
                let bp = if moi && them_bp.len() > 1 {
                    let chon = t.bo_phan.clone();
                    view! {
                        <select class="h-8 rounded-md border border-ui-line-strong bg-ui-surface px-1 text-xs" on:change=move |ev| { let v = event_target_value(&ev); set(Box::new(move |x| x.bo_phan = v.clone())) }>
                            {them_bp.iter().map(|b| view! { <option value=b.ma.clone() selected=b.ma == chon>{b.ten.clone()}</option> }).collect_view()}
                        </select>
                    }
                    .into_any()
                } else {
                    view! { <NhanBoPhan ma=t.bo_phan.clone() ds=ds_bp.clone()/> }.into_any()
                };
                let id = t.id.clone();
                let ten_xoa = t.ten.clone();
                let xoa = move |_| {
                    if id.is_empty() {
                        dong.update(|d| {
                            if i < d.len() {
                                d.remove(i);
                            }
                        });
                        return;
                    }
                    if !hoi(&format!("Bỏ \"{ten_xoa}\" khỏi danh mục CC-DC? Danh sách thiết bị tổng không bị xóa.")) {
                        return;
                    }
                    let id = id.clone();
                    leptos::task::spawn_local(async move {
                        match ccdc_xoa_thiet_bi(id).await {
                            Ok(m) => {
                                msg.set(Some(Ok(m)));
                                tai_lai.run(());
                            }
                            Err(e) => msg.set(Some(Err(loi(&e)))),
                        }
                    });
                };
                view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="an-dt px-2 py-1.5 text-center text-ui-muted">{i + 1}</td>
                        <td class="ca-hang px-2 py-1.5"><span class="text-ui-muted md:hidden">{i + 1}</span>{ten}</td>
                        <td class="px-2 py-1.5" data-nhan="Bộ phận">{bp}</td>
                        <td class="px-2 py-1.5 text-center" data-nhan="Có trong kho">
                            <input
                                type="number"
                                min="0"
                                class=O_SO
                                disabled=!sua || t.tu_dem
                                title=t.tu_dem.then_some("Tự đếm từ Danh sách thiết bị: cùng nhóm, cùng tên, không tính thiết bị đã ngưng sử dụng hoặc đã xóa")
                                prop:value=t.co_trong_kho.to_string()
                                on:input=move |ev| { let v = so_nhap(&event_target_value(&ev)).unwrap_or(0); set(Box::new(move |x| x.co_trong_kho = v)) }
                            />
                        </td>
                        <td class="px-2 py-1.5 text-center" data-nhan="Cộng dự phòng %">
                            <input type="checkbox" class="size-4 accent-ui-accent" disabled=!sua prop:checked=t.cong_du_phong on:change=move |ev| { let v = event_target_checked(&ev); set(Box::new(move |x| x.cong_du_phong = v)) }/>
                        </td>
                        <td class="px-2 py-1.5" data-nhan="Hiện trên bảng">
                            <label class="flex items-center gap-1.5">
                                <input type="checkbox" class="size-4 accent-ui-accent" disabled=!sua prop:checked=t.hien on:change=move |ev| { let v = event_target_checked(&ev); set(Box::new(move |x| x.hien = v)) }/>
                                <span class=if t.hien { "text-xs font-semibold text-ui-ok" } else { "text-xs text-ui-faint" }>{if t.hien { "Hiện" } else { "Ẩn" }}</span>
                            </label>
                        </td>
                        <td class="o-xoa px-2 py-1.5 text-center">
                            <button type="button" class=NUT_XOA aria-label="Xóa" disabled=!sua on:click=xoa>"🗑"</button>
                        </td>
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <section class=KHUNG>
            <div class="flex flex-wrap items-center gap-2 border-b border-ui-line px-4 py-2.5">
                <h2 class="m-0 text-base font-bold">"Danh mục thiết bị"</h2>
                <NutAnHien mo/>
                <span class="ml-auto"><LoiNhan msg/></span>
                {them_duoc.then(|| view! { <button type="button" class=NUT on:click=them>"+ Thêm thiết bị"</button> })}
                {co_sua.then(|| view! { <button type="button" class=NUT_CHINH on:click=luu disabled=move || dang.get() || !doi.get()>"Lưu"</button> })}
            </div>
            <Show when=move || mo.get()>
            <div class="bang-cuon">
                <table class="bang-the w-full border-collapse text-sm">
                    <thead>
                        <tr>
                            <th class=format!("{TH} w-12 text-center!")>"STT"</th>
                            <th class=TH>"Thiết bị"</th>
                            <th class=TH>"Bộ phận"</th>
                            <th class=format!("{TH} text-center!")>"Có trong kho"</th>
                            <th class=format!("{TH} text-center!")>"Cộng dự phòng %"</th>
                            <th class=TH>"Hiện trên bảng"</th>
                            <th class=format!("{TH} text-center!")>"Xóa"</th>
                        </tr>
                    </thead>
                    <tbody>{hang.clone()}</tbody>
                </table>
            </div>
            </Show>
        </section>
    }
}
