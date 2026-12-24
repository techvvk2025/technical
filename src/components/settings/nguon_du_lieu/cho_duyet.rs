//! Màn hình "Chờ duyệt ghi Sheet" (`?tab=sources&o=bao-tri&xem=cho-duyet`): các dòng sửa / xóa chờ Admin duyệt từng dòng.
//! Bản vẽ: NguonDuLieu_DLC_ChoDuyet. Gồm Bảo trì, Dữ liệu chung (nguồn Hai chiều), Năng Lượng.

use leptos::prelude::*;

use crate::api::equipment::MutationResult;
use crate::api::ghi_sheet::{sheet_bo_thay_doi, sheet_duyet_ghi, sheet_ghi_lai, ChoDuyetData, ChoDuyetItem, ChoGhi, LoaiViec};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use super::chung::{kind_label, NETWORK_ERROR};

pub(super) const HREF: &str = "/settings?tab=sources&o=bao-tri&xem=cho-duyet";
const VE: &str = "/settings?tab=sources&o=bao-tri";
const TH: &str = "whitespace-nowrap border-b border-ui-line px-2 py-1.5 text-left text-xs font-semibold text-ui-muted";
const TD: &str = "border-b border-ui-line-soft px-2 py-1.5 align-middle text-[0.8125rem]";
const NUT: &str = "h-8 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:opacity-60";
const NUT_CHINH: &str = "h-9 whitespace-nowrap rounded-lg bg-ui-accent-2 px-4 text-[0.8125rem] font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";
const NUT_BO: &str = "h-9 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-4 text-[0.8125rem] text-ui-late-ink hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:opacity-60";

/// `?xem=cho-duyet` trên URL.
pub(super) fn dang_xem(search: &str) -> bool {
    search.trim_start_matches('?').split('&').any(|kv| kv == "xem=cho-duyet")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Loc {
    TatCa,
    Sua,
    Xoa,
    XungDot,
}

impl Loc {
    const ALL: [(Loc, &'static str); 4] = [(Loc::TatCa, "Tất cả"), (Loc::Sua, "Sửa"), (Loc::Xoa, "Xóa"), (Loc::XungDot, "Xung đột")];

    fn nhan(self, i: &ChoDuyetItem) -> bool {
        match self {
            Loc::TatCa => true,
            Loc::Sua => !i.xung_dot && i.loai == LoaiViec::Sua,
            Loc::Xoa => !i.xung_dot && i.loai == LoaiViec::Xoa,
            Loc::XungDot => i.xung_dot,
        }
    }
}

#[derive(Clone, PartialEq)]
enum ViecLam {
    Duyet(Vec<String>),
    Bo(Vec<String>),
}

#[component]
pub(super) fn ChoDuyetPanel(ds: Resource<Result<ChoDuyetData, ServerFnError>>, rev: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let loc = RwSignal::new(Loc::TatCa);
    let nhom = RwSignal::new(String::new());
    let chon = RwSignal::new(Vec::<String>::new());
    let lam = Action::new(|v: &ViecLam| {
        let v = v.clone();
        async move {
            match v {
                ViecLam::Duyet(ids) => sheet_duyet_ghi(ids).await,
                ViecLam::Bo(ids) => sheet_bo_thay_doi(ids).await,
            }
        }
    });
    let ghi_lai = Action::new(|_: &()| sheet_ghi_lai());
    let busy = Signal::derive(move || lam.pending().get() || ghi_lai.pending().get());
    let bao = move |r: Option<Result<MutationResult, ServerFnError>>| match r {
        Some(Ok(r)) => {
            toasts.push(r.ok, r.message);
            chon.set(Vec::new());
            rev.update(|n| *n += 1);
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    };
    Effect::new(move |_| bao(lam.value().get()));
    Effect::new(move |_| bao(ghi_lai.value().get()));

    view! {
        <div class="flex flex-col gap-2.5" data-testid="cho-duyet-ghi-sheet">
            <div>
                <a href=VE class="text-[0.8125rem] text-ui-accent no-underline hover:underline">"← Nguồn dữ liệu"</a>
                <h2 class="m-0 mt-0.5 text-2xl font-bold text-ui-ink">"Chờ duyệt ghi Sheet"</h2>
            </div>
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    match ds.await {
                        Ok(d) => view! {
                            <DongChoGhi cho_ghi=d.cho_ghi busy=busy on_ghi_lai=Callback::new(move |_| { ghi_lai.dispatch(()); }) />
                            <BangCho items=d.items loc=loc nhom=nhom chon=chon busy=busy on_lam=Callback::new(move |v| { lam.dispatch(v); }) />
                        }
                        .into_any(),
                        Err(e) => view! { <ErrorNotice title="Không tải được danh sách chờ duyệt." message=crate::components::ui::err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}

/// Dòng mới app tự ghi mà chưa ghi được (không cần duyệt).
#[component]
fn DongChoGhi(cho_ghi: Vec<ChoGhi>, busy: Signal<bool>, on_ghi_lai: Callback<()>) -> impl IntoView {
    (!cho_ghi.is_empty()).then(|| {
        let dong = cho_ghi
            .iter()
            .map(|c| {
                let loi = if c.loi.is_empty() { String::new() } else { format!(" · {}", c.loi) };
                view! { <p class="m-0">{format!("{}: {} dòng mới chờ ghi{loi}", kind_label(&c.kind), c.so)}</p> }
            })
            .collect_view();
        view! {
            <div class="flex flex-wrap items-center justify-between gap-2 rounded-xl bg-ui-warn-bg px-3 py-2 text-[0.8125rem] text-ui-warn-ink" data-testid="cho-ghi">
                <div class="min-w-0">{dong}</div>
                <button type="button" class=NUT disabled=move || busy.get() on:click=move |_| on_ghi_lai.run(())>
                    "Ghi lại"
                </button>
            </div>
        }
    })
}

#[component]
fn BangCho(
    items: Vec<ChoDuyetItem>,
    loc: RwSignal<Loc>,
    /// Khóa nhóm đang lọc (`nhom_cua`), rỗng = mọi nhóm
    nhom: RwSignal<String>,
    chon: RwSignal<Vec<String>>,
    busy: Signal<bool>,
    on_lam: Callback<ViecLam>,
) -> impl IntoView {
    let lua_nhom: Vec<_> = [("bt", "Bảo trì"), ("dlc", "Dữ liệu chung"), ("nl", "Năng Lượng")]
        .map(|(k, ten)| (k, format!("{ten} ({})", items.iter().filter(|i| nhom_cua(i) == k).count())))
        .to_vec();
    let items = StoredValue::new(items);
    let tab = Loc::ALL
        .into_iter()
        .map(|(l, ten)| {
            let so = items.with_value(|v| v.iter().filter(|i| l.nhan(i)).count());
            view! {
                <button
                    type="button"
                    aria-pressed=move || (loc.get() == l).to_string()
                    class=move || {
                        let c = if loc.get() == l { "border-ui-accent-2 font-semibold text-ui-accent" } else { "border-transparent font-medium text-ui-muted" };
                        format!("h-9 border-0 border-b-2 border-solid bg-transparent px-3 text-[0.8125rem] {c}")
                    }
                    on:click=move |_| { loc.set(l); chon.set(Vec::new()); }
                >
                    {ten} " " <span class="opacity-80">{so}</span>
                </button>
            }
        })
        .collect_view();
    let hien = move || {
        let (l, nh) = (loc.get(), nhom.get());
        items.with_value(|v| v.iter().filter(|i| l.nhan(i) && (nh.is_empty() || nh == nhom_cua(i))).cloned().collect::<Vec<_>>())
    };
    let khoa_nut = move || busy.get() || chon.with(|c| c.is_empty());
    view! {
        <section class="flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5">
            <div class="flex flex-wrap items-center justify-between gap-1.5">
                <div class="flex flex-wrap items-center">
                    {tab}
                    <select
                        aria-label="Nhóm"
                        class="h-8 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink"
                        on:change=move |ev| { nhom.set(event_target_value(&ev)); chon.set(Vec::new()); }
                    >
                        <option value="" selected=move || nhom.with(String::is_empty)>"Mọi nhóm"</option>
                        {lua_nhom.into_iter().map(|(k, ten)| view! { <option value=k selected=move || nhom.with(|n| n == k)>{ten}</option> }).collect_view()}
                    </select>
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                    <span class="text-xs text-ui-muted">"Đã chọn " {move || chon.with(|c| c.len())}</span>
                    <button type="button" class=NUT_CHINH disabled=khoa_nut on:click=move |_| on_lam.run(ViecLam::Duyet(chon.get_untracked()))>
                        {move || if busy.get() { "Đang xử lý..." } else { "Duyệt ghi lên Sheet" }}
                    </button>
                    <button type="button" class=NUT_BO disabled=khoa_nut on:click=move |_| on_lam.run(ViecLam::Bo(chon.get_untracked()))>
                        "Bỏ thay đổi"
                    </button>
                </div>
            </div>
            <div class="bang-cuon overflow-x-auto">
                <table class="w-full border-separate md:min-w-[51.25rem] border-spacing-0">
                    <thead>
                        <tr>
                            <th class=format!("{TH} w-8")><span class="sr-only">"Chọn"</span></th>
                            <th class=TH>"Loại"</th>
                            <th class=TH>"Mã"</th>
                            <th class=format!("{TH} max-md:hidden")>"Nhóm · Nguồn"</th>
                            <th class=TH>"Thay đổi"</th>
                            <th class=format!("{TH} max-md:hidden")>"Người sửa · lúc"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            let ds = hien();
                            if ds.is_empty() {
                                view! { <tr><td colspan="6" class="px-2 py-6 text-center text-[0.8125rem] text-ui-muted">"Không có dòng nào chờ duyệt."</td></tr> }.into_any()
                            } else {
                                ds.into_iter().map(|i| view! { <Dong i=i chon=chon busy=busy on_lam=on_lam /> }).collect_view().into_any()
                            }
                        }}
                    </tbody>
                </table>
            </div>
        </section>
    }
}

fn nhom_cua(i: &ChoDuyetItem) -> &'static str {
    match (i.chung, i.nang_luong) {
        (true, _) => "dlc",
        (_, true) => "nl",
        _ => "bt",
    }
}

fn trong(s: &str) -> String {
    if s.is_empty() { "(trống)".to_string() } else { s.to_string() }
}

#[component]
fn Dong(i: ChoDuyetItem, chon: RwSignal<Vec<String>>, busy: Signal<bool>, on_lam: Callback<ViecLam>) -> impl IntoView {
    let id = StoredValue::new(i.id.clone());
    let nguon = format!("{} · {}", i.nhom, i.nguon);
    let xoa_gi = if i.chung { format!("xóa mục \"{}\"", i.cu) } else { format!("xóa lần bảo trì {}", i.cu) };
    let (nhan, mau) = match (i.xung_dot, i.loai) {
        (true, _) => ("Xung đột", "bg-ui-count-3-bg text-ui-count-3-ink"),
        (_, LoaiViec::Sua) => ("Sửa", "bg-ui-count-2-bg text-ui-count-2-ink"),
        (_, LoaiViec::Xoa) => ("Xóa", "bg-ui-count-3-bg text-ui-count-3-ink"),
        (_, LoaiViec::Them) => ("Thêm", "bg-ui-count-1-bg text-ui-count-1-ink"),
    };
    let moi = |s: &str| view! { <span class="rounded bg-ui-count-2-bg px-1 text-ui-count-2-ink">{trong(s)}</span> };
    let thay_doi = match (i.loai, i.xung_dot) {
        (LoaiViec::Sua, false) => view! { <span>{format!("{}: {} → ", i.truong, trong(&i.cu))}{moi(&i.moi)}</span> }.into_any(),
        (LoaiViec::Sua, true) => view! {
            <span class="block">{format!("Trong app: {}: ", i.truong)}{moi(&i.moi)}</span>
            <span class="block">{format!("Trên Sheet: {}: {}", i.truong, trong(&i.tren_sheet))}</span>
        }
        .into_any(),
        (LoaiViec::Xoa, false) => view! { <span>{xoa_gi.replacen('x', "X", 1)}</span> }.into_any(),
        (LoaiViec::Xoa, true) => view! {
            <span class="block">{format!("Trong app: {xoa_gi}")}</span>
            <span class="block">{format!("Trên Sheet: dòng này đã sửa · {}", trong(&i.tren_sheet))}</span>
        }
        .into_any(),
        (LoaiViec::Them, _) if !i.tren_sheet.is_empty() => view! {
            <span class="block">"Trong app: "{moi(&i.moi)}</span>
            <span class="block">{format!("Trên Sheet: {}", i.tren_sheet)}</span>
        }
        .into_any(),
        (LoaiViec::Them, _) => view! { <span>"Dòng mới"</span> }.into_any(),
    };
    let xung_dot = i.xung_dot;
    let gui = move |bo: bool| {
        let ids = vec![id.get_value()];
        on_lam.run(if bo { ViecLam::Bo(ids) } else { ViecLam::Duyet(ids) });
    };
    view! {
        <tr data-ma=i.ma.clone()>
            <td class=format!("{TD} text-center")>
                {(!xung_dot).then(|| view! {
                    <input
                        type="checkbox"
                        class="size-4 accent-ui-accent-2"
                        aria-label=format!("Chọn {}", i.ma)
                        prop:checked=move || chon.with(|c| id.with_value(|id| c.contains(id)))
                        on:change=move |ev| {
                            let bat = event_target_checked(&ev);
                            chon.update(|c| {
                                let id = id.get_value();
                                c.retain(|x| *x != id);
                                if bat {
                                    c.push(id);
                                }
                            });
                        }
                    />
                })}
            </td>
            <td class=TD><span class=format!("inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full px-2 text-[0.6875rem] font-semibold {mau}")>{nhan}</span></td>
            <td class=format!("{TD} whitespace-nowrap font-mono")>{i.ma.clone()}</td>
            <td class=format!("{TD} text-xs max-md:hidden")>{nguon.clone()}</td>
            <td class=format!("{TD} text-xs [overflow-wrap:anywhere]")>
                {thay_doi}
                // Điện thoại: hai cột Nguồn và Người sửa nằm dưới nội dung thay đổi
                <span class="mt-0.5 block text-ui-muted md:hidden">{nguon}<br/>{i.nguoi_luc.clone()}</span>
                {(!i.loi.is_empty()).then(|| view! { <span class="mt-0.5 block text-ui-danger">{i.loi.clone()}</span> })}
                {xung_dot.then(|| view! {
                    <span class="mt-1 flex flex-wrap gap-1.5">
                        <button type="button" class=NUT disabled=move || busy.get() on:click=move |_| gui(false)>"Giữ bản app"</button>
                        <button type="button" class=NUT disabled=move || busy.get() on:click=move |_| gui(true)>"Giữ bản Sheet"</button>
                    </span>
                })}
            </td>
            <td class=format!("{TD} whitespace-nowrap text-xs text-ui-muted max-md:hidden")>{i.nguoi_luc.clone()}</td>
        </tr>
    }
}

/// Hàng đầu ô Bảo trì: nút mở màn hình này kèm số dòng chờ, và dòng "Ghi lên sheet".
#[component]
pub(super) fn NutChoDuyet(ds: Result<ChoDuyetData, ServerFnError>) -> impl IntoView {
    let d = ds.unwrap_or_default();
    let so = d.items.len();
    let cho: i64 = d.cho_ghi.iter().map(|c| c.so).sum();
    let loi = d.cho_ghi.iter().any(|c| !c.loi.is_empty());
    view! {
        <div class="mb-3 flex flex-wrap items-center justify-end gap-3 text-xs">
            {(cho > 0).then(|| view! {
                <a href=HREF class=if loi { "text-ui-danger" } else { "text-ui-muted" } data-testid="ghi-len-sheet">
                    {format!("Ghi lên sheet: {}{cho} dòng chưa ghi", if loi { "✖ " } else { "" })}
                </a>
            })}
            <a href=HREF class=format!("{NUT} inline-flex items-center gap-1.5 no-underline") data-testid="nut-cho-duyet">
                "Chờ duyệt ghi Sheet"
                {(so > 0).then(|| view! { <span class="rounded-full bg-ui-count-2-bg px-1.5 font-semibold text-ui-count-2-ink">{so}</span> })}
            </a>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mo_tu_url_va_loc_tab() {
        assert!(dang_xem("?tab=sources&o=bao-tri&xem=cho-duyet"));
        assert!(!dang_xem("?tab=sources&o=bao-tri"));
        let i = |loai, xung_dot| ChoDuyetItem { loai, xung_dot, ..Default::default() };
        let ds = [i(LoaiViec::Sua, false), i(LoaiViec::Sua, true), i(LoaiViec::Xoa, false), i(LoaiViec::Them, true)];
        let dem = |l: Loc| ds.iter().filter(|x| l.nhan(x)).count();
        assert_eq!(Loc::ALL.map(|(l, _)| dem(l)), [4, 1, 1, 2]);
    }
}
