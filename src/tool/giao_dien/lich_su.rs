//! "Lịch sử" (`?xem=lich-su[&ds=…&ma=…]`): các lần có thay đổi và lịch sử một mục.
//! Bản vẽ: NguonDuLieu_DLC_LichSu. "Trả về trước lần này", "Khôi phục bản này": chỉ nguồn Hai chiều, ghi lên Sheet vẫn chờ duyệt.

use leptos::prelude::*;

use super::super::api::{tool_dlc_khoi_phuc, tool_dlc_mot_lan, tool_dlc_tra_ve};
use super::{Ctx, KHUNG, NUT_CHINH, NUT_PHU, QUYEN_SUA, TD, TH};
use crate::api::du_lieu_chung::{DanhSach, Lan, MucLichSu, TrangLan, MOI_TRANG};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::format::fmt_int;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, NutAnHien, PhanTrang, CHON};
use crate::state::{feature_visible, FeaturesContext};

const CHI_DOC: &str = "Nguồn đang để Chỉ đọc: sửa trên Google Sheet rồi bấm Đồng bộ lại";

const CHIP_OK: &str = "inline-flex items-center rounded-full bg-ui-count-1-bg px-2 py-0.5 text-xs font-semibold text-ui-count-1-ink";

/// Điện thoại: ẩn cột phụ để thấy đủ số và nút Xem; nội dung đó có trong cửa sổ "Xem".
const AN_DT: &str = "max-md:hidden";

#[component]
pub(super) fn LichSuPanel(ctx: Ctx) -> impl IntoView {
    let mo = RwSignal::new(false);
    let xem = RwSignal::new(None::<Lan>);
    let tra = RwSignal::new(None::<Lan>);
    let toasts = expect_context::<Toasts>();
    let phuc = Action::new(|k: &String| tool_dlc_khoi_phuc(k.clone()));
    Effect::new(move |_| match phuc.value().get() {
        Some(Ok(r)) => {
            toasts.push(r.ok, r.message);
            ctx.moi.update(|n| *n += 1);
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    let on_phuc = Callback::new(move |k: String| { phuc.dispatch(k); });
    let ban = phuc.pending().into();
    view! {
        <div class="flex flex-col gap-2.5" data-testid="lich-su-dlc">
            <section class=KHUNG>
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <div class="flex items-center gap-2"><h3 class="m-0 text-sm font-bold text-ui-ink">"Lần đồng bộ"</h3><NutAnHien mo=mo /></div>
                    <Transition fallback=|| ()>
                        {move || Suspend::new(async move { ctx.danh_sach.await.ok().map(|ds| view! { <LocLanXem ds=ds ctx=ctx /> }) })}
                    </Transition>
                </div>
                <Transition fallback=|| view! { <TableSkeleton /> }>
                    {move || Suspend::new(async move {
                        match ctx.lan.await {
                            Ok(t) => view! { <BangLan t=t ctx=ctx mo=mo xem=xem tra=tra /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được lịch sử." message=crate::components::ui::err_text(&e) /> }.into_any(),
                        }
                    })}
                </Transition>
            </section>
            <section class=KHUNG>
                <h3 class="m-0 text-sm font-bold text-ui-ink">"Lịch sử một mục"</h3>
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move { ctx.danh_sach.await.ok().map(|ds| view! { <TimMuc ds=ds ctx=ctx /> }) })}
                </Transition>
                <Transition fallback=|| view! { <TableSkeleton /> }>
                    {move || Suspend::new(async move {
                        let ma = ctx.muc_ls.get_untracked().map(|m| m.1);
                        match (ctx.mot_muc.await, ma) {
                            (Ok(_), None) => ().into_any(),
                            (Ok(v), Some(ma)) if v.is_empty() => view! { <p class="m-0 text-[0.8125rem] text-ui-muted" data-testid="khong-thay-ma">{format!("Không có mục nào mang ID \"{ma}\" trong danh sách này.")}</p> }.into_any(),
                            (Ok(v), _) => v.into_iter().map(|m| view! { <MotMuc m=m on_phuc=on_phuc ban=ban /> }).collect_view().into_any(),
                            (Err(e), _) => view! { <ErrorNotice title="Không tải được lịch sử của mục." message=crate::components::ui::err_text(&e) /> }.into_any(),
                        }
                    })}
                </Transition>
            </section>
            {move || xem.get().map(|l| view! { <XemLan l=l on_close=Callback::new(move |_| xem.set(None)) /> })}
            {move || tra.get().map(|l| view! { <TraVeTruoc l=l on_close=Callback::new(move |_| tra.set(None)) on_xong=Callback::new(move |_| { tra.set(None); ctx.moi.update(|n| *n += 1); }) /> })}
        </div>
    }
}

#[component]
fn LocLanXem(ds: Vec<DanhSach>, ctx: Ctx) -> impl IntoView {
    let loc = ctx.loc_lan;
    let l = loc.get_untracked();
    let o = ds.into_iter().map(|d| { let s = d.id == l.ds; view! { <option value=d.id selected=s>{d.ten}</option> } }).collect_view();
    let ngay = [7, 30].map(|n| view! { <option value=n.to_string() selected=n == l.ngay>{format!("{n} ngày qua")}</option> }).collect_view();
    view! {
        <div class="flex flex-wrap items-center gap-1.5">
            <select class=CHON aria-label="Danh sách" on:change=move |ev| loc.update(|l| (l.ds, l.trang) = (event_target_value(&ev), 1))>
                <option value="">"Mọi danh sách"</option>
                {o}
            </select>
            <select class=CHON aria-label="Thời gian" on:change=move |ev| loc.update(|l| (l.ngay, l.trang) = (event_target_value(&ev).parse().unwrap_or(7), 1))>{ngay}</select>
        </div>
    }
}

#[component]
fn BangLan(t: TrangLan, ctx: Ctx, mo: RwSignal<bool>, xem: RwSignal<Option<Lan>>, tra: RwSignal<Option<Lan>>) -> impl IntoView {
    let (tong, trang) = (t.tong, ctx.loc_lan.with_untracked(|l| l.trang.max(1)));
    let lan = StoredValue::new(t.lan);
    let so = format!("{TD} text-right tabular-nums");
    let features = expect_context::<FeaturesContext>();
    let co_quyen = Signal::derive(move || feature_visible(features, Some(QUYEN_SUA)));
    view! {
        <p class="m-0 text-[0.8125rem] text-ui-muted" data-testid="dem-lan">{format!("{} lần có thay đổi", fmt_int(tong))}</p>
        {move || (mo.get() && tong > 0).then(|| {
            let dong = lan.get_value().into_iter().map(|l| {
                let (giu, giu_tra, hai) = (l.clone(), l.clone(), l.hai_chieu);
                let nguon = if l.ghi_chu.is_empty() { l.nguon } else { format!("{} · {}", l.nguon, l.ghi_chu) };
                let loi = if l.loi > 0 { "font-semibold text-ui-late-ink" } else { "" };
                view! { <tr>
                    <td class=format!("{TD} md:whitespace-nowrap")>{l.luc}</td>
                    <td class=format!("{TD} {AN_DT}")>{l.danh_sach}</td>
                    <td class=TD>{nguon}</td>
                    <td class=format!("{TD} {AN_DT}")>{l.nguoi}</td>
                    <td class=so.clone()>{fmt_int(l.them.into())}</td>
                    <td class=so.clone()>{fmt_int(l.sua.into())}</td>
                    <td class=so.clone()>{fmt_int(l.ngung.into())}</td>
                    <td class=format!("{so} {loi}")>{fmt_int(l.loi.into())}</td>
                    <td class=format!("{TD} text-right")><span class="inline-flex gap-1.5">
                        <button type="button" class=NUT_PHU on:click=move |_| xem.set(Some(giu.clone()))>"Xem"</button>
                        <button type="button" class=NUT_PHU class:hidden=move || !co_quyen.get() disabled=!hai title=(!hai).then_some(CHI_DOC) on:click=move |_| tra.set(Some(giu_tra.clone()))>"Trả về trước lần này"</button>
                    </span></td>
                </tr> }
            }).collect_view();
            view! {
                <div class="bang-cuon overflow-x-auto">
                    <table class="w-full md:min-w-[48rem] border-separate border-spacing-0" data-testid="bang-lan">
                        <thead><tr>
                            {[("Thời gian", ""), ("Danh sách", AN_DT), ("Nguồn", ""), ("Người chạy", AN_DT)].map(|(c, l)| view! { <th class=format!("{TH} {l}")>{c}</th> }).collect_view()}
                            {["Thêm", "Sửa", "Ngừng", "Lỗi"].map(|c| view! { <th class=format!("{TH} text-right!")>{c}</th> }).collect_view()}
                            <th class=TH></th>
                        </tr></thead>
                        <tbody>{dong}</tbody>
                    </table>
                </div>
                <PhanTrang trang=trang tong=(tong + MOI_TRANG - 1) / MOI_TRANG on_toi=Callback::new(move |t| ctx.loc_lan.update(|l| l.trang = t)) />
            }
        })}
    }
}

/// Các mục đổi trong một lần.
#[component]
fn XemLan(l: Lan, on_close: Callback<()>) -> impl IntoView {
    let id = l.id.clone();
    let muc = LocalResource::new(move || tool_dlc_mot_lan(id.clone()));
    let tong = i64::from(l.them) + i64::from(l.sua) + i64::from(l.ngung);
    view! {
        <Modal title="Thay đổi trong lần này" on_close=on_close wide=true>
            <p class="mb-2 mt-0 text-[0.8125rem] text-ui-muted">{format!("{} · {} · {} · {}", l.luc, l.danh_sach, l.nguon, l.nguoi)}</p>
            <Suspense fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match muc.await {
                        Ok(v) => {
                            let thieu = (v.len() as i64) < tong;
                            let n = v.len();
                            view! {
                                <div class="overflow-x-auto">
                                    <table class="w-full sm:min-w-[32rem] border-separate border-spacing-0" data-testid="bang-mot-lan">
                                        <thead><tr>{["ID Hạng mục", "Tên hạng mục", "Thay đổi"].map(|c| view! { <th class=TH>{c}</th> }).collect_view()}</tr></thead>
                                        <tbody>{v.into_iter().map(|d| view! { <tr>
                                            <td class=format!("{TD} whitespace-nowrap font-mono")>{d.ma}</td><td class=TD>{d.ten}</td><td class=TD>{d.doi}</td>
                                        </tr> }).collect_view()}</tbody>
                                    </table>
                                </div>
                                {thieu.then(|| view! { <p class="mb-0 mt-2 text-[0.8125rem] text-ui-muted">{format!("Đang hiện {n} / {} mục.", fmt_int(tong))}</p> })}
                            }.into_any()
                        }
                        Err(e) => view! { <ErrorNotice title="Không tải được." message=crate::components::ui::err_text(&e) /> }.into_any(),
                    }
                })}
            </Suspense>
        </Modal>
    }
}

/// "Trả về trước lần này": đếm trước, bấm mới làm.
#[component]
fn TraVeTruoc(l: Lan, on_close: Callback<()>, on_xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let id = StoredValue::new(l.id.clone());
    let xem = LocalResource::new(move || tool_dlc_tra_ve(id.get_value(), false));
    let lam = Action::new(move |_: &()| tool_dlc_tra_ve(id.get_value(), true));
    let ban = lam.pending();
    Effect::new(move |_| match lam.value().get() {
        Some(Ok(r)) => {
            toasts.push(r.ok, r.message);
            on_xong.run(());
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    view! {
        <Modal title="Trả về trước lần này?" on_close=on_close>
            <p class="mb-3 mt-0 text-[0.8125rem] text-ui-muted">{format!("{} · {} · {}", l.luc, l.danh_sach, l.nguon)}</p>
            <Suspense fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match xem.await {
                        Ok(t) if t.ok => {
                            let so = [("Trở về nội dung cũ", t.sua), ("Dùng lại", t.them_lai), ("Xóa", t.xoa)]
                                .map(|(t, n)| view! { <div class="rounded-lg border border-ui-line px-2.5 py-1.5"><div class="text-xs text-ui-ink">{t}</div><div class="text-lg font-bold text-ui-ink">{fmt_int(n as i64)}</div></div> })
                                .collect_view();
                            view! {
                                <div class="grid grid-cols-3 gap-2" data-testid="so-tra-ve">{so}</div>
                                <p class="mb-0 mt-3 text-[0.8125rem] text-ui-muted">"Thay đổi sau lần này của các mục đó cũng trở về theo. Sửa, xóa trên Google Sheet chờ duyệt."</p>
                                <div class="mt-4 flex justify-end gap-2">
                                    <button type="button" class=NUT_PHU on:click=move |_| on_close.run(())>"Hủy"</button>
                                    <button type="button" class=NUT_CHINH disabled=move || ban.get() on:click=move |_| { lam.dispatch(()); } data-testid="nut-tra-ve">"Trả về"</button>
                                </div>
                            }.into_any()
                        }
                        Ok(t) => view! { <p class="m-0 text-sm text-ui-late-ink">{t.message}</p> }.into_any(),
                        Err(e) => view! { <p class="m-0 text-sm text-ui-late-ink">{err_text(&e)}</p> }.into_any(),
                    }
                })}
            </Suspense>
        </Modal>
    }
}

/// Chọn danh sách, nhập ID Hạng mục.
#[component]
fn TimMuc(ds: Vec<DanhSach>, ctx: Ctx) -> impl IntoView {
    let (nay_ds, nay_ma) = ctx.muc_ls.get_untracked().unwrap_or_default();
    let ds_chon = RwSignal::new(if nay_ds.is_empty() { ds.first().map(|d| d.id.clone()).unwrap_or_default() } else { nay_ds });
    let ma = RwSignal::new(nay_ma);
    let o = ds.into_iter().map(|d| { let s = ds_chon.with_untracked(|c| *c == d.id); view! { <option value=d.id selected=s>{d.ten}</option> } }).collect_view();
    let trong = move || ma.with(|m| m.trim().is_empty());
    view! {
        <form class="flex flex-wrap items-center gap-1.5" on:submit=move |ev| {
            ev.prevent_default();
            if !trong() { ctx.muc_ls.set(Some((ds_chon.get_untracked(), ma.with_untracked(|m| m.trim().to_string())))); }
        }>
            <select class=CHON aria-label="Danh sách của mục" on:change=move |ev| ds_chon.set(event_target_value(&ev))>{o}</select>
            <input type="search" id="ls-ma" class="h-9 w-44 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink" placeholder="ID Hạng mục" aria-label="ID Hạng mục"
                prop:value=move || ma.get() on:input=move |ev| ma.set(event_target_value(&ev)) />
            <button type="submit" class=NUT_CHINH disabled=trong>"Xem"</button>
        </form>
    }
}

#[component]
fn MotMuc(m: MucLichSu, on_phuc: Callback<String>, ban: Signal<bool>) -> impl IntoView {
    let mo = RwSignal::new(false);
    let so = m.ban.len();
    let hai = m.hai_chieu;
    let cac_ban = StoredValue::new(m.ban);
    let features = expect_context::<FeaturesContext>();
    let co_quyen = Signal::derive(move || feature_visible(features, Some(QUYEN_SUA)));
    view! {
        <div class="flex flex-col gap-1.5" data-testid="mot-muc">
            <div class="flex flex-wrap items-center gap-2 text-[0.8125rem] text-ui-ink">
                <span class="font-semibold">{format!("{} · {}", m.ten, m.nguon)}</span>
                <span class="text-ui-muted">{format!("{} · {so} bản", m.ma)}</span>
                <NutAnHien mo=mo />
            </div>
            {move || mo.get().then(|| view! {
                <div class="bang-cuon overflow-x-auto">
                    <table class="w-full sm:min-w-[36rem] border-separate border-spacing-0" data-testid="bang-mot-muc">
                        <thead><tr>{["Thời gian", "Nguồn thay đổi", "Thay đổi", ""].map(|c| view! { <th class=TH>{c}</th> }).collect_view()}</tr></thead>
                        <tbody>{cac_ban.get_value().into_iter().map(|b| view! { <tr>
                            <td class=format!("{TD} sm:whitespace-nowrap")>{b.luc}</td><td class=TD>{b.boi}</td><td class=TD>{b.doi}</td>
                            <td class=format!("{TD} text-right")>{b.hien_tai.then(|| view! { <span class=format!("{CHIP_OK} whitespace-nowrap")>"Bản hiện tại"</span> })}
                                {(!b.khoa.is_empty()).then(|| { let k = b.khoa.clone(); view! {
                                    <button type="button" class=NUT_PHU class:hidden=move || !co_quyen.get() disabled=move || ban.get() || !hai title=(!hai).then_some(CHI_DOC) on:click=move |_| on_phuc.run(k.clone())>"Khôi phục bản này"</button>
                                } })}</td>
                        </tr> }).collect_view()}</tbody>
                    </table>
                </div>
            })}
        </div>
    }
}
