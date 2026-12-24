//! "Mã trùng": mỗi mã có ở từ hai nguồn, tô cột khác nhau, chọn bản đúng, sửa hoặc xóa.
//! Bản vẽ: NguonDuLieu_DLC_XuLyTrung (nội dung cửa sổ đặt thẳng trong trang).

use leptos::prelude::*;

use super::super::api::tool_dlc_theo_ban_nay;
use super::sua_muc::{FormMuc, XoaMuc};
use super::{Ctx, KHUNG, NUT_PHU as NUT, QUYEN_SUA, TD, TH};
use crate::api::du_lieu_chung::{DanhSach, Muc, NhomTrung, TinhTrang, TRUNG_MOI_TRANG};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::format::fmt_int;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, NutAnHien, PhanTrang, CHON};
use crate::state::{feature_visible, FeaturesContext};

const CHIP_CHU_Y: &str = "inline-flex items-center rounded-full bg-ui-warn-bg px-2 py-0.5 text-xs font-semibold text-ui-warn-ink";
const CHIP_OK: &str = "inline-flex items-center rounded-full bg-ui-count-1-bg px-2 py-0.5 text-xs font-semibold text-ui-count-1-ink";
const CHIP_TIN: &str = "inline-flex items-center rounded-full bg-ui-count-2-bg px-2 py-0.5 text-xs font-semibold text-ui-count-2-ink";

#[component]
pub(super) fn MaTrungPanel(ctx: Ctx) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let mo = RwSignal::new(false);
    let sua = RwSignal::new(None::<(DanhSach, Muc)>);
    let xoa = RwSignal::new(None::<Muc>);
    let xong = Callback::new(move |_: ()| {
        sua.set(None);
        xoa.set(None);
        ctx.moi.update(|n| *n += 1);
    });
    let theo = Action::new(|id: &String| tool_dlc_theo_ban_nay(id.clone()));
    let ban = theo.pending();
    Effect::new(move |_| match theo.value().get() {
        Some(Ok(r)) => {
            toasts.push(r.ok, r.message);
            xong.run(());
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    let nut = Nut { theo: Callback::new(move |id| { theo.dispatch(id); }), sua, xoa, ban: ban.into() };
    view! {
        <section class=KHUNG data-testid="ma-trung">
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    ctx.danh_sach.await.ok().map(|ds| view! {
                        <label class="flex flex-wrap items-center gap-2 text-xs text-ui-muted">
                            "Danh sách"
                            <select class=CHON data-testid="chon-ds-trung" on:change=move |ev| ctx.trung.set((event_target_value(&ev), 1))>
                                <option value="" selected=move || ctx.trung.with(|t| t.0.is_empty())>"Chọn danh sách"</option>
                                {ds.into_iter().map(|d| {
                                    let id = d.id.clone();
                                    view! { <option value=d.id selected=move || ctx.trung.with(|t| t.0 == id)>{format!("{} ({} mã trùng)", d.ten, fmt_int(d.so_trung))}</option> }
                                }).collect_view()}
                            </select>
                        </label>
                    })
                })}
            </Transition>
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    let trang = ctx.trung.with_untracked(|t| t.1);
                    match ctx.kq_trung.await {
                        Ok(Some(t)) => {
                            let so_trang = ((t.tong + TRUNG_MOI_TRANG - 1) / TRUNG_MOI_TRANG).max(1);
                            let ds = StoredValue::new(t.danh_sach.clone());
                            view! {
                                <div class="flex items-center gap-2">
                                    <h2 class="m-0 text-base font-bold">{t.danh_sach.ten.clone()}<span class="text-sm font-normal text-ui-muted">{format!(" · {} mã", fmt_int(t.tong))}</span></h2>
                                    {(t.tong > 0).then(|| view! { <NutAnHien mo=mo /> })}
                                </div>
                                {(t.tong == 0).then(|| view! { <p class="m-0 py-6 text-center text-sm text-ui-muted">"Không còn mã trùng."</p> })}
                                <div class=move || if mo.get() { "flex flex-col gap-2.5" } else { "hidden" }>
                                {t.nhom.into_iter().map(|n| view! { <Nhom n=n ds=ds nut=nut /> }).collect_view()}
                                {(so_trang > 1).then(|| view! { <PhanTrang trang=trang tong=so_trang on_toi=Callback::new(move |t| ctx.trung.update(|x| x.1 = t)) /> })}
                                </div>
                            }.into_any()
                        }
                        Ok(None) => ().into_any(),
                        Err(e) => view! { <ErrorNotice title="Không tải được mã trùng." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        </section>
        {move || sua.get().map(|(d, m)| view! { <FormMuc ds=d muc=Some(m) tool=true on_close=Callback::new(move |_| sua.set(None)) on_saved=xong /> })}
        {move || xoa.get().map(|m| { let ten = m.o[0].clone(); view! { <XoaMuc ten=ten muc=m tool=true on_close=Callback::new(move |_| xoa.set(None)) on_saved=xong /> } })}
    }
}

#[derive(Clone, Copy)]
struct Nut {
    theo: Callback<String>,
    sua: RwSignal<Option<(DanhSach, Muc)>>,
    xoa: RwSignal<Option<Muc>>,
    ban: Signal<bool>,
}

#[component]
fn Nhom(n: NhomTrung, ds: StoredValue<DanhSach>, nut: Nut) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    let co_quyen = Signal::derive(move || feature_visible(features, Some(QUYEN_SUA)));
    // Cột trống ở mọi nguồn thì không hiện, để đủ chỗ cho các cột còn lại
    let co: Vec<usize> = (1..n.muc[0].o.len()).filter(|i| n.muc.iter().any(|m| !m.o[*i].is_empty())).collect();
    let ten_cot: Vec<String> = ds.with_value(|d| co.iter().map(|i| d.cot[*i].ten.clone()).collect());
    let khac = StoredValue::new(n.khac.clone());
    let nhan = if n.khac.is_empty() { "Giống hệt nhau".to_string() } else { format!("Khác {} cột", n.khac.len()) };
    let mau = if n.khac.is_empty() { CHIP_OK } else { CHIP_CHU_Y };
    let co_khac = !n.khac.is_empty();
    // Chép sang được khi còn nguồn Hai chiều khác nguồn của bản này
    let hai: Vec<String> = ds.with_value(|d| d.nguon.iter().filter(|x| x.hai_chieu).map(|x| x.id.clone()).collect());
    let co_noi_chep = |m: &Muc| n.muc.iter().any(|k| k.id != m.id && hai.contains(&k.nguon_id));
    let dong = n
        .muc
        .iter()
        .map(|m| {
            let (sua_duoc, chep) = (hai.contains(&m.nguon_id), co_khac && co_noi_chep(m));
            let o = co.iter().map(|&i| (i, &m.o[i])).map(|(i, v)| {
                let c = if khac.with_value(|k| k.contains(&i)) { "bg-ui-warn-bg" } else { "" };
                view! { <td class=format!("{TD} {c}")>{if v.is_empty() { "—".to_string() } else { v.clone() }}</td> }
            }).collect_view();
            let (id, m1, m2) = (m.id.clone(), m.clone(), m.clone());
            let chi_doc = (!sua_duoc).then_some("Nguồn này đang để Chỉ đọc: sửa trên Google Sheet rồi bấm Đồng bộ lại");
            view! {
                <tr>
                    <td class=format!("{TD} whitespace-nowrap font-semibold")>{m.nguon.clone()}{(m.tinh_trang == TinhTrang::ChoGhi).then(|| view! { " " <span class=CHIP_TIN>"Chờ ghi"</span> })}</td>
                    {o}
                    <td class=format!("{TD} sticky right-0 whitespace-nowrap bg-ui-surface text-right")>
                        <span class=move || if co_quyen.get() { "inline-flex gap-1.5" } else { "hidden" }>
                            <button type="button" class=NUT disabled=move || nut.ban.get() || !chep on:click=move |_| nut.theo.run(id.clone())>"Đồng bộ theo bản này"</button>
                            <button type="button" class=NUT disabled=!sua_duoc title=chi_doc on:click=move |_| nut.sua.set(Some((ds.get_value(), m1.clone())))>"Sửa"</button>
                            <button type="button" class=NUT disabled=!sua_duoc title=chi_doc on:click=move |_| nut.xoa.set(Some(m2.clone()))>"Xóa"</button>
                        </span>
                    </td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <section class="rounded-xl border border-ui-line px-3 py-2.5" data-testid="nhom-trung" data-ma=n.ma.clone()>
            <div class="mb-1 flex items-center gap-2"><span class="font-mono text-sm font-bold">{n.ma.clone()}</span><span class=mau>{nhan}</span></div>
            <div class="overflow-x-auto">
                <table class="w-full min-w-[56rem] border-separate border-spacing-0">
                    <thead><tr><th class=TH>"Nguồn"</th>{ten_cot.into_iter().map(|c| view! { <th class=TH>{c}</th> }).collect_view()}<th class=format!("{TH} sticky right-0 bg-ui-surface")></th></tr></thead>
                    <tbody>{dong}</tbody>
                </table>
            </div>
        </section>
    }
}
