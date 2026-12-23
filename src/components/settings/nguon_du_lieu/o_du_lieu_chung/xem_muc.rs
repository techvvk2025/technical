//! "Xem mục" của một danh sách (`?o=du-lieu-chung&ds=<id>`): tìm, lọc, tình trạng, từng trang 50 mục, xuất file.
//! Bản vẽ: NguonDuLieu_DLC_XemMuc.

use std::time::Duration;

use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;

use super::{DlcCtx, CHIP_CHU_Y, CHIP_OK, TD, TH, VE};
use crate::api::du_lieu_chung::{so_trang, LocMuc, Muc, TinhTrang, TrangMuc, MOI_TRANG};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::format::fmt_int;
use crate::components::ui::{ExportButtons, NutAnHien, PhanTrang, CHON};
use crate::tool::ui::href_muc;

const CHIP_NGUNG: &str = "inline-flex items-center rounded-full bg-ui-chip px-2 py-0.5 text-xs font-semibold text-ui-muted";

#[component]
pub(in super::super) fn XemMucPanel(ctx: DlcCtx) -> impl IntoView {
    // Bảng dài: thu gọn lúc mở trang, bấm "Hiện" mới mở
    let mo = RwSignal::new(false);
    view! {
        <div class="flex flex-col gap-2.5" data-testid="xem-muc">
            <a href=VE class="text-[0.8125rem] text-ui-accent no-underline hover:underline">"← Nguồn dữ liệu › Dữ liệu chung"</a>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move { ctx.trang.await.ok().flatten().map(|t| view! { <DauTrang t=t /> }) })}
            </Transition>
            <section class="flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5">
                // Ô tìm nằm ngoài phần tải dữ liệu: có kết quả mới vẫn giữ con trỏ và chữ đang gõ
                <OTim loc=ctx.loc />
                <Transition fallback=|| view! { <TableSkeleton /> }>
                    {move || Suspend::new(async move {
                        match ctx.trang.await {
                            Ok(Some(t)) => view! { <Bang t=t loc=ctx.loc mo=mo /> }.into_any(),
                            Ok(None) => view! { <ErrorNotice title="Không tìm thấy danh sách." message="Danh sách này không có hoặc đường dẫn không đúng.".to_string() /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được các mục." message=crate::components::ui::err_text(&e) /> }.into_any(),
                        }
                    })}
                </Transition>
            </section>
        </div>
    }
}

#[component]
fn DauTrang(t: TrangMuc) -> impl IntoView {
    let d = t.danh_sach;
    view! {
        <h2 class="m-0 text-2xl font-bold text-ui-ink">
            {d.ten.clone()} " "
            <span class="text-sm font-normal text-ui-muted">{format!("{} nguồn · {}", d.nguon.len(), d.cot_text())}</span>
        </h2>
    }
}

/// Đổi một phần bộ lọc: về trang 1.
fn loc_lai(loc: RwSignal<LocMuc>, f: impl FnOnce(&mut LocMuc)) {
    loc.update(|l| {
        f(l);
        l.trang = 1;
    });
}

#[component]
fn OChon(nhan: &'static str, dang: String, lua: Vec<(String, String)>, on_chon: Callback<String>) -> impl IntoView {
    let co = dang.is_empty();
    view! {
        <select class=CHON aria-label=nhan on:change=move |ev| on_chon.run(event_target_value(&ev))>
            <option value="" selected=co>{nhan}</option>
            {lua.into_iter().map(|(v, t)| { let s = v == dang; view! { <option value=v selected=s>{t}</option> } }).collect_view()}
        </select>
    }
}

/// Ô tìm: chờ ngừng gõ 0,35 giây rồi mới hỏi máy chủ.
#[component]
fn OTim(loc: RwSignal<LocMuc>) -> impl IntoView {
    let hen = StoredValue::new(None::<TimeoutHandle>);
    let huy = move || {
        if let Some(h) = hen.try_update_value(|h| h.take()).flatten() {
            h.clear();
        }
    };
    on_cleanup(huy);
    view! {
        <input
            type="search" id="dlc-tim" class="h-9 w-full min-w-[12.5rem] rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink sm:w-72"
            placeholder="Tìm ID, tên, model, vị trí…" aria-label="Tìm mục"
            prop:value=move || loc.with(|l| l.tim.clone())
            on:input=move |ev| {
                let v = event_target_value(&ev);
                huy();
                let h = set_timeout_with_handle(move || { if loc.with_untracked(|l| l.tim != v) { loc_lai(loc, |l| l.tim = v); } }, Duration::from_millis(350)).ok();
                hen.set_value(h);
            }
        />
    }
}

#[component]
fn Bang(t: TrangMuc, loc: RwSignal<LocMuc>, mo: RwSignal<bool>) -> impl IntoView {
    let l = loc.get_untracked();
    let ds = t.danh_sach;
    let chon = TinhTrang::ALL
        .into_iter()
        .zip(t.dem)
        .map(|(s, n)| {
            let dang = s == l.tinh_trang;
            let c = if dang { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" };
            view! {
                <button type="button" aria-pressed=dang.to_string() class=format!("h-8 rounded-full border px-3 text-[0.8125rem] {c}") on:click=move |_| loc_lai(loc, |l| l.tinh_trang = s)>
                    {s.ten()} " " <span class="opacity-80">{fmt_int(n)}</span>
                </button>
            }
        })
        .collect_view();
    let vi_tri = TinhTrang::ALL.iter().position(|s| *s == l.tinh_trang).unwrap_or(0);
    let tong = t.dem[vi_tri];
    let trang = l.trang.max(1);
    let (dau, cuoi) = ((trang - 1) * MOI_TRANG + 1, (trang - 1) * MOI_TRANG + t.muc.len() as i64);
    let dem = if t.muc.is_empty() { format!("0 / {} mục", fmt_int(tong)) } else { format!("{}–{} / {} mục", fmt_int(dau), fmt_int(cuoi), fmt_int(tong)) };
    let query = LocMuc { ds: ds.id.clone(), ..l.clone() }.query();
    let cot: Vec<String> = ds.cot.iter().map(|c| c.ten.clone()).collect();
    let i_ten = ds.cot.iter().position(|c| c.key == "ten");
    let so_cot = cot.len() + 2;
    let id_ds = StoredValue::new(ds.id.clone());
    let muc = StoredValue::new(t.muc);
    let cot = StoredValue::new(cot);
    let nguon: Vec<(String, String)> = ds.nguon.iter().map(|n| (n.id.clone(), n.ten.clone())).collect();
    let lua = |v: Vec<String>| v.into_iter().map(|x| (x.clone(), x)).collect::<Vec<_>>();
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex flex-wrap items-center gap-1.5">
                <OChon nhan="Mọi nguồn" dang=l.nguon.clone() lua=nguon on_chon=Callback::new(move |v| loc_lai(loc, |l| l.nguon = v)) />
                <OChon nhan="Mọi loại" dang=l.loai.clone() lua=lua(t.loai) on_chon=Callback::new(move |v| loc_lai(loc, |l| l.loai = v)) />
                <OChon nhan="Mọi dự án" dang=l.du_an.clone() lua=lua(t.du_an) on_chon=Callback::new(move |v| loc_lai(loc, |l| l.du_an = v)) />
                {chon}
            </div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2">
                    <span class="text-[0.8125rem] text-ui-muted" data-testid="dem-muc">{dem}</span>
                    <NutAnHien mo=mo />
                </div>
                <ExportButtons path="/settings/du-lieu-chung/xuat" query=Signal::stored(query) />
            </div>
            {move || mo.get().then(|| {
                let than = if muc.with_value(|m| m.is_empty()) {
                    view! { <tr><td colspan=so_cot.to_string() class="px-2 py-6 text-center text-[0.8125rem] text-ui-muted">"Không có mục nào."</td></tr> }.into_any()
                } else {
                    muc.get_value().into_iter().map(|m| view! { <Dong m=m i_ten=i_ten ds=id_ds.get_value() /> }).collect_view().into_any()
                };
                view! {
                    <div class="bang-cuon overflow-x-auto">
                        <table class="w-full min-w-[61.25rem] border-separate border-spacing-0" data-testid="bang-muc">
                            <thead><tr>
                                {cot.get_value().into_iter().map(|c| view! { <th class=TH>{c}</th> }).collect_view()}
                                <th class=TH>"Nguồn"</th>
                                <th class=TH>"Trạng thái"</th>
                            </tr></thead>
                            <tbody>{than}</tbody>
                        </table>
                    </div>
                    <PhanTrang trang=trang tong=so_trang(tong) on_toi=Callback::new(move |t| loc.update(|l| l.trang = t)) />
                }
            })}
        </div>
    }
}

#[component]
fn Dong(m: Muc, i_ten: Option<usize>, ds: String) -> impl IntoView {
    let mo_nhat = if m.tinh_trang == TinhTrang::Ngung { "opacity-60" } else { "" };
    let chip = match m.tinh_trang {
        TinhTrang::Ngung => CHIP_NGUNG,
        TinhTrang::TrungMa => CHIP_CHU_Y,
        _ => CHIP_OK,
    };
    let o = m
        .o
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            let c = if i == 0 { "whitespace-nowrap font-mono" } else if Some(i) == i_ten { "font-semibold" } else { "" };
            // Bấm ID Hạng mục: mở lịch sử của mục
            if i == 0 {
                let href = href_muc(&ds, &v);
                return view! { <td class=format!("{TD} {c}")><a href=href title="Lịch sử của mục" class="text-ui-accent no-underline hover:underline">{v}</a></td> }.into_any();
            }
            view! { <td class=format!("{TD} {c}")>{if v.is_empty() { "—".to_string() } else { v }}</td> }.into_any()
        })
        .collect_view();
    view! {
        <tr class=mo_nhat>
            {o}
            <td class=TD>{m.nguon}</td>
            <td class=TD><span class=format!("{chip} whitespace-nowrap")>{m.tinh_trang.ten()}</span></td>
        </tr>
    }
}
