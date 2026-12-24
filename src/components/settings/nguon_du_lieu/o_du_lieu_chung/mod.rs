//! Ô Dữ liệu chung (đợt 1). Bản vẽ: NguonDuLieu_DuLieuChung và các khung NguonDuLieu_DLC_*.
//!
//! - mod.rs: dữ liệu dùng chung (`DlcCtx`), hàng tiêu đề, mỗi danh sách một nhóm nguồn
//! - `form_danh_sach`: Tạo danh sách / Cột · `them_nguon`: Thêm (sửa) nguồn 3 bước · `xem_muc`: Xem mục
//!
//! So sánh nguồn, Mã trùng, Lịch sử, Khôi phục nằm ở Tool hỗ trợ (`src/tool`).

mod form_danh_sach;
mod them_nguon;
pub(super) mod xem_muc;

use leptos::prelude::*;

use self::form_danh_sach::FormDanhSach;
use self::them_nguon::ThemNguon;
use super::chung::{AppTab, ShareInfo, ROW_GRID, SMALL_BTN_CLASS, SUBMIT_CLASS};
use super::hang_nguon::HangNguon;
use crate::api::du_lieu_chung::{dlc_danh_sach, dlc_muc, DanhSach, LocMuc, TrangMuc, KIND};
use crate::api::sheet_sources::SheetSourceItem;
use crate::components::equipment_table::ErrorNotice;
use crate::components::format::fmt_int;

pub(super) const VE: &str = "/settings?tab=sources&o=du-lieu-chung";
pub(super) const CHIP_OK: &str = "inline-flex items-center rounded-full bg-ui-count-1-bg px-2 py-0.5 text-xs font-semibold text-ui-count-1-ink";
pub(super) const CHIP_TIN: &str = "inline-flex items-center rounded-full bg-ui-count-2-bg px-2 py-0.5 text-xs font-semibold text-ui-count-2-ink";
pub(super) const CHIP_CHU_Y: &str = "inline-flex items-center rounded-full bg-ui-warn-bg px-2 py-0.5 text-xs font-semibold text-ui-warn-ink";
pub(super) const CHIP_LOI: &str = "inline-flex items-center rounded-full bg-ui-late-bg px-2 py-0.5 text-xs font-semibold text-ui-late-ink";
pub(super) const TH: &str = "whitespace-nowrap border-b border-ui-line px-2 py-1.5 text-left text-xs font-semibold text-ui-muted";
pub(super) const TD: &str = "border-b border-ui-line-soft px-2 py-1.5 align-middle text-[0.8125rem] text-ui-ink";

/// `ds=` trên URL: đang xem mục của danh sách nào.
pub(super) fn ds_tu_url(search: &str) -> Option<String> {
    search.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix("ds=")).filter(|v| !v.is_empty()).map(String::from)
}

/// Cửa sổ đang mở.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum CuaSo {
    TaoDanhSach,
    Cot(DanhSach),
    ThemNguon(DanhSach),
    /// Danh sách, id nguồn
    SuaNguon(DanhSach, String),
}

/// Dữ liệu của ô, tạo ở thân trang (cùng chỗ với các Resource khác để máy chủ và trình duyệt khớp nhau khi hydrate).
#[derive(Clone, Copy)]
pub(super) struct DlcCtx {
    pub danh_sach: Resource<Result<Vec<DanhSach>, ServerFnError>>,
    pub trang: Resource<Result<Option<TrangMuc>, ServerFnError>>,
    /// Bộ lọc đang xem; `ds` lấy từ URL.
    pub loc: RwSignal<LocMuc>,
    pub dang_xem: Memo<Option<String>>,
    pub cua_so: RwSignal<Option<CuaSo>>,
    /// += 1 để nạp lại sau khi thêm, sửa, xóa
    pub moi: RwSignal<u32>,
}

impl DlcCtx {
    pub fn new(search: Memo<String>, current: Signal<AppTab>, refresh: RwSignal<u32>) -> Self {
        let mo = Memo::new(move |_| current.get() == AppTab::DuLieuChung);
        let dang_xem = Memo::new(move |_| if mo.get() { ds_tu_url(&search.get()) } else { None });
        let loc = RwSignal::new(LocMuc { trang: 1, ..Default::default() });
        // Sang danh sách khác thì bỏ bộ lọc cũ
        Effect::new(move |truoc: Option<Option<String>>| {
            let nay = dang_xem.get();
            if truoc.is_some_and(|t| t != nay) {
                loc.set(LocMuc { trang: 1, ..Default::default() });
            }
            nay
        });
        let danh_sach = Resource::new(
            move || (mo.get() && dang_xem.get().is_none(), refresh.get()),
            |(on, _)| async move { if on { dlc_danh_sach().await } else { Ok(Vec::new()) } },
        );
        let trang = Resource::new(
            move || (dang_xem.get().map(|ds| LocMuc { ds, ..loc.get() }), refresh.get()),
            |(loc, _)| async move {
                match loc {
                    Some(l) => dlc_muc(l).await,
                    None => Ok(None),
                }
            },
        );
        Self { danh_sach, trang, loc, dang_xem, cua_so: RwSignal::new(None), moi: refresh }
    }
}

#[component]
pub(super) fn ODuLieuChung(
    danh_sach: Result<Vec<DanhSach>, ServerFnError>,
    items: Vec<SheetSourceItem>,
    share: Option<ShareInfo>,
    keys_failed: bool,
    cua_so: RwSignal<Option<CuaSo>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let ds = match danh_sach {
        Ok(d) => d,
        Err(e) => return view! { <ErrorNotice title="Không tải được danh sách dùng chung." message=crate::components::ui::err_text(&e) /> }.into_any(),
    };
    let so = ds.len();
    let nhom = ds
        .into_iter()
        .map(|d| {
            let hang: Vec<SheetSourceItem> = items.iter().filter(|i| i.kind == KIND && d.nguon.iter().any(|n| n.id == i.id)).cloned().collect();
            view! { <NhomDanhSach d=d hang=hang share=share.clone() keys_failed=keys_failed cua_so=cua_so delete_target=delete_target sync_target=sync_target on_changed=on_changed /> }
        })
        .collect_view();
    view! {
        <div data-testid="o-du-lieu-chung">
            <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
                <h3 class="text-sm font-semibold text-white">"Danh sách dùng chung " <span class="font-normal text-slate-400" data-testid="so-danh-sach">{so}</span></h3>
                <div class="flex flex-wrap items-center gap-2">
                    <a href=crate::tool::ui::HREF class=format!("{SMALL_BTN_CLASS} inline-flex items-center no-underline max-md:hidden")>"Mở Tool hỗ trợ"</a>
                    <button type="button" class=SUBMIT_CLASS on:click=move |_| cua_so.set(Some(CuaSo::TaoDanhSach))>"+ Tạo danh sách"</button>
                </div>
            </div>
            {(so == 0).then(|| view! {
                <p class="border-t border-white/10 py-4 text-sm text-slate-500">"Chưa có danh sách nào. Bấm \"+ Tạo danh sách\", đặt tên và cột, rồi thêm nguồn Google Sheet cho danh sách đó."</p>
            })}
            {nhom}
        </div>
    }
    .into_any()
}

#[component]
fn NhomDanhSach(
    d: DanhSach,
    hang: Vec<SheetSourceItem>,
    share: Option<ShareInfo>,
    keys_failed: bool,
    cua_so: RwSignal<Option<CuaSo>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let kho = StoredValue::new(d.clone());
    let on_sync = Callback::new(move |i: SheetSourceItem| sync_target.set(Some(i)));
    let on_edit = Callback::new(move |i: SheetSourceItem| cua_so.set(Some(CuaSo::SuaNguon(kho.get_value(), i.id))));
    let on_delete = Callback::new(move |i: SheetSourceItem| delete_target.set(Some(i)));
    let co_nguon = !hang.is_empty();
    let hang = hang
        .into_iter()
        .map(|item| { let hai_chieu = d.nguon.iter().any(|n| n.id == item.id && n.hai_chieu); view! { <HangNguon hai_chieu=hai_chieu item=item on_edit=on_edit on_delete=on_delete on_sync=on_sync on_changed=on_changed share=share.clone() keys_failed=keys_failed /> } })
        .collect_view();
    view! {
        <section class="mb-6" data-testid="nhom-danh-sach" data-ten=d.ten.clone()>
            <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
                <div class="flex flex-wrap items-center gap-2">
                    <h4 class="text-sm font-semibold text-white">{d.ten.clone()}</h4>
                    <span class="text-xs text-slate-400">{format!("{} mục · {} nguồn · {}", fmt_int(d.so_muc), d.nguon.len(), d.cot_text())}</span>
                    {(d.so_trung > 0).then(|| view! { <a href=crate::tool::ui::href_trung(&d.id) class=format!("{CHIP_CHU_Y} no-underline hover:underline")>{format!("⚠ {} mã trùng", fmt_int(d.so_trung))}</a> })}
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a href=format!("{VE}&ds={}", d.id) class=format!("{SMALL_BTN_CLASS} inline-flex items-center no-underline")>"Xem mục"</a>
                    <button type="button" class=SMALL_BTN_CLASS on:click=move |_| cua_so.set(Some(CuaSo::Cot(kho.get_value())))>"Cột"</button>
                    <button type="button" class=SMALL_BTN_CLASS on:click=move |_| cua_so.set(Some(CuaSo::ThemNguon(kho.get_value())))>"+ Thêm nguồn"</button>
                </div>
            </div>
            {if co_nguon {
                view! {
                    <div class="overflow-x-auto">
                        <div class="min-w-[61.25rem]">
                            <div class=format!("{ROW_GRID} border-t border-white/10 py-2 text-xs font-semibold text-slate-400")>
                                <span>"Nguồn"</span>
                                <span>"Trạng thái"</span>
                                <span>"Tự đồng bộ"</span>
                                <span>"Lần gần nhất"</span>
                                <span></span>
                            </div>
                            {hang}
                        </div>
                    </div>
                }
                .into_any()
            } else {
                view! { <p class="border-t border-white/10 py-4 text-sm text-slate-500">"Chưa có nguồn"</p> }.into_any()
            }}
        </section>
    }
}

/// Cửa sổ của ô, đặt ngoài phần tải dữ liệu để làm mới danh sách không làm mất nội dung đang nhập.
#[component]
pub(super) fn CuaSoDlc(cua_so: RwSignal<Option<CuaSo>>, on_changed: Callback<()>) -> impl IntoView {
    let on_close = Callback::new(move |_: ()| cua_so.set(None));
    let on_saved = Callback::new(move |_: ()| {
        cua_so.set(None);
        on_changed.run(());
    });
    move || {
        cua_so.get().map(|c| match c {
            CuaSo::TaoDanhSach => view! { <FormDanhSach dang=None on_close=on_close on_saved=on_saved /> }.into_any(),
            CuaSo::Cot(d) => view! { <FormDanhSach dang=Some(d) on_close=on_close on_saved=on_saved /> }.into_any(),
            CuaSo::ThemNguon(d) => view! { <ThemNguon ds=d id=String::new() on_close=on_close on_saved=on_saved /> }.into_any(),
            CuaSo::SuaNguon(d, id) => view! { <ThemNguon ds=d id=id on_close=on_close on_saved=on_saved /> }.into_any(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_ds_tu_url() {
        assert_eq!(ds_tu_url("?tab=sources&o=du-lieu-chung&ds=abc").as_deref(), Some("abc"));
        assert_eq!(ds_tu_url("?tab=sources&o=du-lieu-chung"), None);
        assert_eq!(ds_tu_url("?ds="), None);
    }
}
