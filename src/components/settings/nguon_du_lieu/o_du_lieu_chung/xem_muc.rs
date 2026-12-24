//! "Xem mục" của một danh sách (`?o=du-lieu-chung&ds=<id>`): tìm, lọc, tình trạng, từng trang 50 mục, xuất file, thêm, sửa, xóa mục.
//! Bản vẽ: NguonDuLieu_DLC_XemMuc.

use std::time::Duration;

use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;

use super::{DlcCtx, CHIP_CHU_Y, CHIP_OK, CHIP_TIN, TD, TH, VE};
use crate::api::du_lieu_chung::{so_trang, DanhSach, LocMuc, Muc, TinhTrang, TrangMuc, MOI_TRANG};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::format::fmt_int;
use crate::components::ui::{ExportButtons, NutAnHien, PhanTrang, CHON};
use crate::tool::ui::{href_muc, href_trung, FormMuc, XoaMuc};

const NUT: &str = "h-8 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:opacity-60";
const NUT_CHINH: &str = "h-9 whitespace-nowrap rounded-lg bg-ui-accent-2 px-4 text-[0.8125rem] font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";

/// Cửa sổ đang mở, đặt ngoài phần tải dữ liệu để nạp lại bảng không làm mất nội dung đang nhập.
#[derive(Clone, PartialEq)]
enum Mo {
    Form { ds: DanhSach, muc: Option<Muc>, goi_y: Vec<(String, Vec<String>)> },
    Xoa { ten: String, muc: Muc },
}

const CHIP_NGUNG: &str = "inline-flex items-center rounded-full bg-ui-chip px-2 py-0.5 text-xs font-semibold text-ui-muted";

#[component]
pub(in super::super) fn XemMucPanel(ctx: DlcCtx) -> impl IntoView {
    // Bảng dài: thu gọn lúc mở trang, bấm "Hiện" mới mở
    let mo = RwSignal::new(false);
    let cua_so = RwSignal::new(None::<Mo>);
    let dong = Callback::new(move |_: ()| cua_so.set(None));
    let xong = Callback::new(move |_: ()| {
        cua_so.set(None);
        ctx.moi.update(|n| *n += 1);
    });
    view! {
        {move || cua_so.get().map(|c| match c {
            Mo::Form { ds, muc, goi_y } => view! { <FormMuc ds=ds muc=muc goi_y=goi_y on_close=dong on_saved=xong /> }.into_any(),
            Mo::Xoa { ten, muc } => view! { <XoaMuc ten=ten muc=muc on_close=dong on_saved=xong /> }.into_any(),
        })}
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
                            Ok(Some(t)) => view! { <Bang t=t loc=ctx.loc mo=mo cua_so=cua_so /> }.into_any(),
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
fn Bang(t: TrangMuc, loc: RwSignal<LocMuc>, mo: RwSignal<bool>, cua_so: RwSignal<Option<Mo>>) -> impl IntoView {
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
    // Cột không nguồn nào ghép và đang trống thì không hiện, để đủ chỗ cho các cột còn lại
    let co: Vec<usize> = (0..ds.cot.len())
        .filter(|&i| i == 0 || ds.nguon.iter().any(|n| n.cot.contains(&ds.cot[i].key)) || t.muc.iter().any(|m| !m.o[i].is_empty()))
        .collect();
    let cot: Vec<String> = co.iter().map(|&i| ds.cot[i].ten.clone()).collect();
    let co = StoredValue::new(co);
    let i_ten = ds.cot.iter().position(|c| c.key == "ten");
    let so_cot = cot.len() + 3;
    let id_ds = StoredValue::new(ds.id.clone());
    let co_hai_chieu = ds.nguon.iter().any(|n| n.hai_chieu);
    let goi_y = StoredValue::new(vec![("loai".to_string(), t.loai.clone()), ("du_an".to_string(), t.du_an.clone())]);
    let ds_day = StoredValue::new(ds.clone());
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
                <div class="flex flex-wrap items-center gap-1.5">
                    {(t.dem[2] > 0).then(|| view! { <a href=href_trung(&id_ds.get_value()) class=format!("{NUT} inline-flex items-center no-underline max-md:hidden") data-testid="nut-ma-trung">"Xử lý mã trùng"</a> })}
                    <ExportButtons path="/settings/du-lieu-chung/xuat" query=Signal::stored(query) />
                    <button
                        type="button" class=NUT_CHINH disabled=!co_hai_chieu data-testid="nut-them-muc"
                        title=(!co_hai_chieu).then_some("Chưa có nguồn Hai chiều. Bấm Sửa ở nguồn để đổi chiều đồng bộ.")
                        on:click=move |_| cua_so.set(Some(Mo::Form { ds: ds_day.get_value(), muc: None, goi_y: goi_y.get_value() }))
                    >"+ Thêm mục"</button>
                </div>
            </div>
            {move || mo.get().then(|| {
                let than = if muc.with_value(|m| m.is_empty()) {
                    view! { <tr><td colspan=so_cot.to_string() class="px-2 py-6 text-center text-[0.8125rem] text-ui-muted">"Không có mục nào."</td></tr> }.into_any()
                } else {
                    muc.get_value().into_iter().map(|m| view! { <Dong m=m co=co i_ten=i_ten ds=ds_day goi_y=goi_y cua_so=cua_so /> }).collect_view().into_any()
                };
                view! {
                    <div class="bang-cuon overflow-x-auto">
                        <table class="w-full min-w-[61.25rem] border-separate border-spacing-0" data-testid="bang-muc">
                            <thead><tr>
                                {cot.get_value().into_iter().map(|c| view! { <th class=TH>{c}</th> }).collect_view()}
                                <th class=TH>"Nguồn"</th>
                                <th class=TH>"Trạng thái"</th>
                                <th class=format!("{TH} sticky right-0 bg-ui-surface")></th>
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
fn Dong(m: Muc, co: StoredValue<Vec<usize>>, i_ten: Option<usize>, ds: StoredValue<DanhSach>, goi_y: StoredValue<Vec<(String, Vec<String>)>>, cua_so: RwSignal<Option<Mo>>) -> impl IntoView {
    let mo_nhat = if m.tinh_trang == TinhTrang::Ngung { "opacity-60" } else { "" };
    let chip = match m.tinh_trang {
        TinhTrang::Ngung => CHIP_NGUNG,
        TinhTrang::TrungMa => CHIP_CHU_Y,
        TinhTrang::ChoGhi => CHIP_TIN,
        _ => CHIP_OK,
    };
    let sua_duoc = m.tinh_trang != TinhTrang::Ngung && ds.with_value(|d| d.nguon.iter().any(|n| n.hai_chieu && n.id == m.nguon_id));
    let (m1, m2) = (m.clone(), m.clone());
    let ten = format!("{} · {}", m.o[0], i_ten.map(|i| m.o[i].clone()).unwrap_or_default());
    let o = m
        .o
        .into_iter()
        .enumerate()
        .filter(|(i, _)| co.with_value(|c| c.contains(i)))
        .map(|(i, v)| {
            let c = if i == 0 { "whitespace-nowrap font-mono" } else if Some(i) == i_ten { "font-semibold" } else { "" };
            // Bấm ID Hạng mục: mở lịch sử của mục
            if i == 0 {
                let href = ds.with_value(|d| href_muc(&d.id, &v));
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
            <td class=format!("{TD} sticky right-0 whitespace-nowrap bg-ui-surface text-right")>
                {sua_duoc.then(|| view! {
                    <span class="inline-flex gap-1.5">
                        <button type="button" class=NUT on:click=move |_| cua_so.set(Some(Mo::Form { ds: ds.get_value(), muc: Some(m1.clone()), goi_y: goi_y.get_value() }))>"Sửa"</button>
                        <button type="button" class=NUT on:click=move |_| cua_so.set(Some(Mo::Xoa { ten: ten.clone(), muc: m2.clone() }))>"Xóa"</button>
                    </span>
                })}
            </td>
        </tr>
    }
}
