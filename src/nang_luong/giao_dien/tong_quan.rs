//! Trang Tổng quan Năng Lượng (`/nang-luong/tong-quan`, bản vẽ `NangLuong`, `MobileNangLuong`).

use leptos::prelude::*;

use super::SoSanhText;
use crate::components::ui::{chu_thich_muc, mau_theo_ten, overview_page, use_period_query, BlockGrid, Muc, NutAnHien, SectionCard, APP_FRAME, APP_STRIP};
use crate::nang_luong::api::{nangluong_overview, BieuDo, Dong, OSo, SoSanh, TongQuan};
use crate::nang_luong::cot::So;
use crate::nang_luong::logic::viet_so;

/// Biểu đồ nào đang mở. Nằm ở thân trang nên đổi kỳ không làm biểu đồ đang mở bị thu lại; mở trang thì thu gọn hết.
#[derive(Clone, Copy)]
struct DangMo([RwSignal<bool>; 4]);

#[component]
pub fn TongQuanPage() -> impl IntoView {
    let query = use_period_query();
    provide_context(DangMo(std::array::from_fn(|_| RwSignal::new(false))));
    let data = Resource::new(move || query.get(), |q| nangluong_overview(q.ky.map(|k| k.param()), q.nam));
    overview_page("nangluong", data, body)
}

fn body(d: TongQuan) -> AnyView {
    if !d.co_nguon && d.o_so.iter().all(|o| o.gia_tri.is_none()) {
        return view! { <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-8 text-center text-sm text-ui-muted">"Chưa có số liệu"</p> }.into_any();
    }
    let mo = expect_context::<DangMo>().0;
    view! {
        <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 md:gap-3 lg:grid-cols-[repeat(3,minmax(0,1fr))]">{d.o_so.into_iter().map(o_so).collect_view()}</div>
        <BlockGrid>{d.bieu_do.into_iter().zip(mo).map(|(b, mo)| bieu_do(b, mo)).collect_view()}</BlockGrid>
    }
    .into_any()
}

fn o_so(o: OSo) -> impl IntoView {
    let mau = mau_theo_ten(&o.ten);
    let so = if o.don_vi == "đ" { So::Tien } else { So::Luong };
    let dong = |s: SoSanh| match s.phan_tram {
        None => view! { <span class="text-ui-muted">{format!("Chưa có số liệu {} để so", s.voi)}</span> }.into_any(),
        Some(_) => {
            let thieu = if s.thieu > 0 { format!(" ({} thiếu {} ngày)", s.voi, s.thieu) } else { String::new() };
            view! { <span><SoSanhText phan_tram=s.phan_tram />{format!(" so với {}", s.voi)}<span class="text-xs text-ui-muted">{thieu}</span></span> }.into_any()
        }
    };
    let gia_tri = match o.gia_tri {
        Some(v) => view! { <span class="text-2xl font-bold leading-[1.1] md:text-[1.75rem]">{viet_so(v, so)}" "<span class="text-sm font-medium text-ui-ink-3">{o.don_vi}</span></span> }.into_any(),
        None => view! { <span class="text-sm text-ui-muted">"Chưa có số liệu"</span> }.into_any(),
    };
    view! {
        <div class=format!("flex min-w-0 flex-col {APP_FRAME} {mau}")>
            <span class=format!("px-3.5 py-2 text-sm font-semibold md:px-[1.125rem] {APP_STRIP}")>{o.ten}</span>
            <div class="flex flex-col gap-1.5 px-3.5 py-3 md:px-[1.125rem]">
            {gia_tri}
            {(o.gia_tri.is_some() && o.thieu > 0).then(|| view! { <span class="text-xs text-ui-warn-ink">{format!("Kỳ này thiếu số liệu {} ngày", o.thieu)}</span> })}
            {o.gia_tri.is_some().then(|| view! { <span class="flex flex-col gap-0.5 text-sm text-ui-ink-2">{dong(o.ky_truoc)}{dong(o.nam_truoc)}</span> })}
            </div>
        </div>
    }
}

fn bieu_do(b: BieuDo, mo: RwSignal<bool>) -> impl IntoView {
    let (ten, pham_vi) = (b.ten.clone(), b.pham_vi.clone());
    view! {
        <SectionCard title=ten scope=pham_vi action=view! { <NutAnHien mo/> }.into_any()>
            {move || mo.get().then(|| view! { <div class="px-4 pb-4 pt-3 md:px-5 md:pb-5">{thanh(&b)}</div> })}
        </SectionCard>
    }
}

fn thanh(b: &BieuDo) -> AnyView {
    let lon_nhat = b.dong.iter().map(|d| if let Dong::So { gia_tri, .. } = d { *gia_tri } else { 0.0 }).fold(0.0_f64, f64::max);
    let so: Vec<f64> = b.dong.iter().filter_map(|d| if let Dong::So { gia_tri, .. } = d { Some(*gia_tri) } else { None }).collect();
    let trung_binh = if so.is_empty() { 0.0 } else { so.iter().sum::<f64>() / so.len() as f64 };
    let don_vi = b.don_vi.clone();
    let co_so = b.dong.iter().any(|d| matches!(d, Dong::So { .. }));
    // Nhãn "Tháng 12" của kỳ quý rộng hơn "01/12"
    let luoi = if b.dong.iter().any(|d| matches!(d, Dong::So { nhan, .. } | Dong::Trong { nhan } if nhan.starts_with('T'))) {
        "grid-cols-[3.875rem_minmax(0,1fr)_max-content]"
    } else {
        "grid-cols-[2.75rem_minmax(0,1fr)_max-content]"
    };
    let dong = b
        .dong
        .iter()
        .cloned()
        .map(|d| match d {
            Dong::So { nhan, gia_tri, hom_nay } => {
                let chu = format!("{} {don_vi}", viet_so(gia_tri, So::Luong));
                let rong = if lon_nhat > 0.0 { (gia_tri.max(0.0) * 100.0 / lon_nhat * 10.0).round() / 10.0 } else { 0.0 };
                let dam = if hom_nay { "font-bold text-ui-ink" } else { "" };
                let mau = Muc::theo_trung_binh(gia_tri, trung_binh).mau_thanh();
                let mo_ta = format!("{nhan}: {chu}");
                view! {
                    <li class=format!("noi-3d nen -mx-2 grid {luoi} items-center gap-2 px-2 py-0.5 {dam}") title=mo_ta>
                        <span class=if hom_nay { "" } else { "text-ui-muted" }>{nhan}</span>
                        <span class="h-3.5 overflow-hidden rounded-[3px] bg-ui-chip-soft"><span class=format!("thanh-3d block h-full rounded-[3px] {mau}") style=format!("width: {rong}%")></span></span>
                        <span class="min-w-[4.875rem] text-right tabular-nums">{chu}</span>
                    </li>
                }
                .into_any()
            }
            Dong::Trong { nhan } => view! { <li class="text-ui-muted">{format!("{nhan}: chưa có số liệu")}</li> }.into_any(),
        })
        .collect_view();
    if co_so { view! { {chu_thich_muc(["Dưới trung bình", "Trên trung bình", "Cao, từ 1,5 lần trung bình"])}<ul class="m-0 flex list-none flex-col gap-0.5 p-0 text-xs">{dong}</ul> }.into_any() } else { view! { <p class="m-0 text-sm text-ui-muted">"Chưa có số liệu"</p> }.into_any() }
}
