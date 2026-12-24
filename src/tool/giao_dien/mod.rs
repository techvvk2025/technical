//! Tool hỗ trợ › Dữ liệu chung (`/tool/du-lieu-chung[?xem=lich-su[&ds=…&ma=…] | ?xem=ma-trung[&ds=…]]`): So sánh nguồn, Mã trùng, Lịch sử.
//! Bản vẽ: NguonDuLieu_DLC_SoSanh, NguonDuLieu_DLC_XuLyTrung, NguonDuLieu_DLC_LichSu (người dùng chuyển từ Quản trị sang đây 23/12/2026).

pub mod chuyen_doi;
pub mod doi_ma;
mod dong_bo;
mod lich_su;
mod ma_trung;
pub mod ma_qr;
mod so_sanh;
pub mod sua_muc;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use self::lich_su::LichSuPanel;
use self::ma_trung::MaTrungPanel;
use self::so_sanh::SoSanhPanel;
use super::api::{tool_dlc_danh_sach, tool_dlc_lich_su, tool_dlc_mot_muc, tool_dlc_so_sanh, tool_dlc_trung};
use crate::api::du_lieu_chung::{DanhSach, LocLan, LocSoSanh, MucLichSu, SoSanh, TrangLan, TrangTrung};

pub const HREF: &str = "/tool/du-lieu-chung";
const HREF_LS: &str = "/tool/du-lieu-chung?xem=lich-su";
const HREF_TRUNG: &str = "/tool/du-lieu-chung?xem=ma-trung";
/// Quyền xử lý mã trùng, khôi phục
const QUYEN_SUA: &str = "tool.dlc_sua";
pub(super) const TH: &str = "whitespace-nowrap border-b border-ui-line px-2 py-1.5 text-left text-xs font-semibold text-ui-muted";
pub(super) const TD: &str = "border-b border-ui-line-soft px-2 py-1.5 align-middle text-[0.8125rem] text-ui-ink";
pub(super) const NUT_LOC: &str = "h-8 rounded-full border px-3 text-[0.8125rem]";
pub(super) const NUT_PHU: &str = "h-8 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const NUT_CHINH: &str = "h-9 whitespace-nowrap rounded-lg bg-ui-accent-2 px-4 text-[0.8125rem] font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const KHUNG: &str = "flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5";

/// Đường dẫn tới lịch sử của một mục.
pub fn href_muc(ds: &str, ma: &str) -> String {
    format!("{HREF_LS}&{}", crate::api::export::build(&[("ds", ds.to_string()), ("ma", ma.to_string())]))
}

/// Đường dẫn tới mã trùng của một danh sách.
pub fn href_trung(ds: &str) -> String {
    format!("{HREF_TRUNG}&{}", crate::api::export::build(&[("ds", ds.to_string())]))
}

/// Dữ liệu của trang, tạo ở thân trang (máy chủ và trình duyệt khớp nhau khi hydrate).
#[derive(Clone, Copy)]
struct Ctx {
    danh_sach: Resource<Result<Vec<DanhSach>, ServerFnError>>,
    /// Lựa chọn đã bấm "So sánh", và kết quả
    so: RwSignal<LocSoSanh>,
    kq_so: Resource<Result<Option<SoSanh>, ServerFnError>>,
    /// Bộ lọc của các lần; các lần
    loc_lan: RwSignal<LocLan>,
    lan: Resource<Result<TrangLan, ServerFnError>>,
    /// Mục đang xem (danh sách, ID); lịch sử của mục
    muc_ls: RwSignal<Option<(String, String)>>,
    mot_muc: Resource<Result<Vec<MucLichSu>, ServerFnError>>,
    /// Mã trùng: (danh sách, trang) và kết quả
    trung: RwSignal<(String, i64)>,
    kq_trung: Resource<Result<Option<TrangTrung>, ServerFnError>>,
    /// += 1 sau khi đồng bộ
    moi: RwSignal<u32>,
}

#[component]
pub fn DuLieuChungPage() -> impl IntoView {
    let q = use_query_map();
    let lay = move |k: &str| q.with(|m| m.get(k)).filter(|v| !v.is_empty());
    let o_lich_su = Memo::new(move |_| lay("xem").as_deref() == Some("lich-su"));
    let o_trung = Memo::new(move |_| lay("xem").as_deref() == Some("ma-trung"));
    let moi = RwSignal::new(0u32);
    let danh_sach = Resource::new(move || moi.get(), |_| tool_dlc_danh_sach());
    let so = RwSignal::new(LocSoSanh::default());
    let kq_so = Resource::new(
        move || (so.get(), moi.get()),
        |(l, _)| async move { if l.ds.is_empty() { Ok(None) } else { tool_dlc_so_sanh(l).await } },
    );
    let loc_lan = RwSignal::new(LocLan::default());
    let lan = Resource::new(
        move || (o_lich_su.get().then(|| loc_lan.get()), moi.get()),
        |(l, _)| async move {
            match l {
                Some(l) => tool_dlc_lich_su(l).await,
                None => Ok(TrangLan::default()),
            }
        },
    );
    // Mở từ "Xem mục" thì URL có sẵn danh sách và ID
    let tu_url = move || lay("ds").zip(lay("ma"));
    let muc_ls = RwSignal::new(untrack(tu_url));
    Effect::new(move |truoc: Option<Option<(String, String)>>| {
        let nay = tu_url();
        if truoc.is_some_and(|t| t != nay) && nay.is_some() {
            muc_ls.set(nay.clone());
        }
        nay
    });
    let mot_muc = Resource::new(
        move || (o_lich_su.get().then(|| muc_ls.get()).flatten(), moi.get()),
        |(m, _)| async move {
            match m {
                Some((ds, ma)) => tool_dlc_mot_muc(ds, ma).await,
                None => Ok(Vec::new()),
            }
        },
    );
    let trung = RwSignal::new((untrack(|| lay("ds")).unwrap_or_default(), 1i64));
    Effect::new(move |truoc: Option<Option<String>>| {
        let nay = if o_trung.get() { lay("ds") } else { None };
        if truoc.is_some_and(|t| t != nay) && nay.is_some() {
            trung.set((nay.clone().unwrap_or_default(), 1));
        }
        nay
    });
    let kq_trung = Resource::new(
        move || (o_trung.get().then(|| trung.get()).filter(|t| !t.0.is_empty()), moi.get()),
        |(t, _)| async move {
            match t {
                Some((ds, trang)) => tool_dlc_trung(ds, trang).await,
                None => Ok(None),
            }
        },
    );
    let ctx = Ctx { danh_sach, so, kq_so, loc_lan, lan, muc_ls, mot_muc, trung, kq_trung, moi };
    let tab = move |href: &'static str, ten: &'static str, o: &'static str| {
        let dang = move || (if o_lich_su.get() { "ls" } else if o_trung.get() { "trung" } else { "so" }) == o;
        view! {
            <a href=href aria-current=move || dang().then_some("page")
                class=move || format!("{NUT_LOC} inline-flex items-center no-underline {}", if dang() { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })>
                {ten}
            </a>
        }
    };
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:px-0 md:pt-3.5" data-testid="tool-du-lieu-chung">
            <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Dữ liệu chung"</h1>
            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted md:hidden">"Tool hỗ trợ chỉ dùng trên máy tính."</p>
            <div class="flex flex-col gap-3 max-md:hidden">
                <div class="flex flex-wrap items-center gap-1.5">{tab(HREF, "So sánh nguồn", "so")} {tab(HREF_TRUNG, "Mã trùng", "trung")} {tab(HREF_LS, "Lịch sử", "ls")}</div>
                <Show when=move || o_trung.get()><MaTrungPanel ctx=ctx /></Show>
                <Show when=move || !o_trung.get() && !o_lich_su.get()><SoSanhPanel ctx=ctx /></Show>
                <Show when=move || o_lich_su.get()>
                    <LichSuPanel ctx=ctx />
                </Show>
            </div>
        </div>
    }
}
