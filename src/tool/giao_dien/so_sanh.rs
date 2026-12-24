//! "So sánh nguồn": so các mục đang dùng của hai nguồn. Bản vẽ: NguonDuLieu_DLC_SoSanh.

use leptos::prelude::*;

use super::dong_bo::DongBoLai;
use super::{Ctx, KHUNG, NUT_CHINH, NUT_LOC, NUT_PHU, TD, TH};
use crate::api::du_lieu_chung::{DanhSach, KieuSo, LocSoSanh, NguonTom, SoSanh, MOI_TRANG};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::format::fmt_int;
use crate::components::ui::{ExportButtons, NutAnHien, PhanTrang, CHON};
use crate::state::{feature_visible, FeaturesContext};

#[component]
pub(super) fn SoSanhPanel(ctx: Ctx) -> impl IntoView {
    let mo = RwSignal::new(false);
    let dong_bo = RwSignal::new(None::<NguonTom>);
    view! {
        <div class="flex flex-col gap-2.5" data-testid="so-sanh-nguon">
            <section class=KHUNG>
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move {
                        match ctx.danh_sach.await {
                            Ok(ds) => view! { <ChonNguon ds=ds so=ctx.so /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được danh sách dùng chung." message=crate::components::ui::err_text(&e) /> }.into_any(),
                        }
                    })}
                </Transition>
                <Transition fallback=|| view! { <TableSkeleton /> }>
                    {move || Suspend::new(async move {
                        let chua_chon = ctx.so.with_untracked(|s| s.ds.is_empty());
                        match ctx.kq_so.await {
                            Ok(Some(s)) => view! { <KetQua s=s so=ctx.so mo=mo dong_bo=dong_bo /> }.into_any(),
                            Ok(None) if chua_chon => ().into_any(),
                            Ok(None) => view! { <ErrorNotice title="Không so sánh được." message="Danh sách hoặc nguồn này không còn. Tải lại trang rồi chọn lại.".to_string() /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không so sánh được." message=crate::components::ui::err_text(&e) /> }.into_any(),
                        }
                    })}
                </Transition>
            </section>
            {move || dong_bo.get().map(|n| view! {
                <DongBoLai nguon=n on_close=Callback::new(move |_| dong_bo.set(None)) on_xong=Callback::new(move |_| { dong_bo.set(None); ctx.moi.update(|n| *n += 1); }) />
            })}
        </div>
    }
}

/// Chọn danh sách và hai nguồn; bấm "So sánh" mới hỏi máy chủ.
#[component]
fn ChonNguon(ds: Vec<DanhSach>, so: RwSignal<LocSoSanh>) -> impl IntoView {
    // Chỉ danh sách có từ 2 nguồn mới so được
    let ds: Vec<DanhSach> = ds.into_iter().filter(|d| d.nguon.len() > 1).collect();
    if ds.is_empty() {
        return view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Cần một danh sách có từ 2 nguồn trở lên để so sánh."</p> }.into_any();
    }
    let dau = |d: &DanhSach| (d.id.clone(), d.nguon[0].id.clone(), d.nguon[1].id.clone());
    let dang = so.with_untracked(|s| (s.ds.clone(), s.a.clone(), s.b.clone()));
    let chon = RwSignal::new(if ds.iter().any(|d| d.id == dang.0) { dang } else { dau(&ds[0]) });
    let kho = StoredValue::new(ds);
    let o_ds = move || {
        let nay = chon.with(|c| c.0.clone());
        kho.get_value().into_iter().map(|d| { let s = d.id == nay; view! { <option value=d.id selected=s>{d.ten}</option> } }).collect_view()
    };
    let o_nguon = move |b: bool| {
        let (id, na, nb) = chon.get();
        let nay = if b { nb } else { na };
        let ng = kho.with_value(|k| k.iter().find(|d| d.id == id).map(|d| d.nguon.clone()).unwrap_or_default());
        ng.into_iter().map(|n| { let s = n.id == nay; view! { <option value=n.id selected=s>{n.ten}</option> } }).collect_view()
    };
    let trung = move || chon.with(|c| c.1 == c.2);
    view! {
        <div class="flex flex-wrap items-center gap-1.5 text-[0.8125rem] text-ui-ink">
            <label for="so-ds">"Danh sách"</label>
            <select id="so-ds" class=CHON on:change=move |ev| {
                let v = event_target_value(&ev);
                if let Some(c) = kho.with_value(|k| k.iter().find(|d| d.id == v).map(dau)) { chon.set(c); }
            }>{o_ds}</select>
            <label for="so-a">"Nguồn A"</label>
            <select id="so-a" class=CHON on:change=move |ev| chon.update(|c| c.1 = event_target_value(&ev))>{move || o_nguon(false)}</select>
            <label for="so-b">"so với Nguồn B"</label>
            <select id="so-b" class=CHON on:change=move |ev| chon.update(|c| c.2 = event_target_value(&ev))>{move || o_nguon(true)}</select>
            <button type="button" class=NUT_CHINH disabled=trung on:click=move |_| {
                let (ds, a, b) = chon.get_untracked();
                so.set(LocSoSanh { ds, a, b, kieu: KieuSo::Khac, trang: 1 });
            }>"So sánh"</button>
            {move || trung().then(|| view! { <span class="text-ui-muted">"Chọn hai nguồn khác nhau."</span> })}
        </div>
    }
    .into_any()
}

#[component]
fn KetQua(s: SoSanh, so: RwSignal<LocSoSanh>, mo: RwSignal<bool>, dong_bo: RwSignal<Option<NguonTom>>) -> impl IntoView {
    let l = so.get_untracked();
    let khac = l.kieu == KieuSo::Khac;
    let vi_tri = KieuSo::ALL.iter().position(|k| *k == l.kieu).unwrap_or(0);
    let (tong, trang) = (s.dem[vi_tri], l.trang.max(1));
    let tab = KieuSo::ALL
        .into_iter()
        .zip(s.dem)
        .map(|(k, n)| {
            let dang = k == l.kieu;
            let c = if dang { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" };
            view! {
                <button type="button" aria-pressed=dang.to_string() class=format!("{NUT_LOC} {c}") on:click=move |_| so.update(|l| (l.kieu, l.trang) = (k, 1))>
                    {k.ten()} " " <span class="opacity-80">{fmt_int(n)}</span>
                </button>
            }
        })
        .collect_view();
    let cot = if khac { vec!["ID Hạng mục".to_string(), "Cột".into(), format!("{} (A)", s.ten_a), format!("{} (B)", s.ten_b)] } else { vec!["ID Hạng mục".into(), "Tên hạng mục".into()] };
    let so_cot = cot.len().to_string();
    let (cot, dong) = (StoredValue::new(cot), StoredValue::new(s.dong));
    let features = expect_context::<FeaturesContext>();
    let hai = StoredValue::new([NguonTom { id: l.a.clone(), ten: s.ten_a.clone(), ..Default::default() }, NguonTom { id: l.b.clone(), ten: s.ten_b.clone(), ..Default::default() }]);
    let nut_dong_bo = move || {
        feature_visible(features, Some("tool.dlc_sync")).then(|| {
            hai.get_value().map(|n| { let ten = format!("Đồng bộ lại {}", n.ten); view! { <button type="button" class=NUT_PHU on:click=move |_| dong_bo.set(Some(n.clone()))>{ten}</button> } }).collect_view()
        })
    };
    let trong = |v: String| if v.is_empty() { "—".to_string() } else { v };
    view! {
        <div class="flex flex-col gap-2">
            <p class="m-0 text-[0.8125rem] text-ui-muted">{format!("{}: {} (A) so với {} (B)", s.ten_ds, s.ten_a, s.ten_b)}</p>
            <div class="flex flex-wrap items-center gap-1.5">{tab}</div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2">
                    <span class="text-[0.8125rem] text-ui-muted" data-testid="dem-so">{format!("{} mã", fmt_int(tong))}</span>
                    <NutAnHien mo=mo />
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                    <Suspense fallback=|| ()>{nut_dong_bo}</Suspense>
                    <ExportButtons path="/tool/du-lieu-chung/xuat" feature="tool.dlc" query=Signal::stored(l.query()) />
                </div>
            </div>
            {move || mo.get().then(|| {
                let than = dong.get_value();
                let than = if than.is_empty() {
                    view! { <tr><td colspan=so_cot.clone() class="px-2 py-6 text-center text-[0.8125rem] text-ui-muted">"Không có mã nào."</td></tr> }.into_any()
                } else {
                    than.into_iter().map(|d| if khac {
                        view! { <tr>
                            <td class=format!("{TD} whitespace-nowrap font-mono")>{d.ma}</td>
                            <td class=TD>{d.cot}</td>
                            <td class=format!("{TD} bg-ui-warn-bg")>{trong(d.a)}</td>
                            <td class=format!("{TD} bg-ui-warn-bg")>{trong(d.b)}</td>
                        </tr> }.into_any()
                    } else {
                        view! { <tr><td class=format!("{TD} whitespace-nowrap font-mono")>{d.ma}</td><td class=TD>{d.a}</td></tr> }.into_any()
                    }).collect_view().into_any()
                };
                view! {
                    <div class="bang-cuon overflow-x-auto">
                        <table class="w-full md:min-w-[36rem] border-separate border-spacing-0" data-testid="bang-so-sanh">
                            <thead><tr>{cot.get_value().into_iter().map(|c| view! { <th class=TH>{c}</th> }).collect_view()}</tr></thead>
                            <tbody>{than}</tbody>
                        </table>
                    </div>
                    <PhanTrang trang=trang tong=(tong + MOI_TRANG - 1) / MOI_TRANG on_toi=Callback::new(move |t| so.update(|l| l.trang = t)) />
                }
            })}
        </div>
    }
}
