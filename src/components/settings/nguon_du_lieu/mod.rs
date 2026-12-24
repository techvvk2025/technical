//! Quản trị › Nguồn dữ liệu (chỉ Admin): hàng nút ứng dụng (chọn bằng `?o=`) + nội dung từng ô.
//! Ô Bảo trì dùng 3 nhóm nguồn Google Sheet; các ô khác tạm dùng panel của từng gói (xem TASK-146/147/149).
//! Mỗi lượt xem gọi `list_sheet_sources`, `list_google_keys` và `google_app_keys` một lần, dùng chung cho hàng nút và các ô.

mod admin_goc;
mod cai_dat;
mod chi_tiet_loi;
mod cho_duyet;
mod chung;
mod form_nguon;
mod hang_nguon;
mod hang_nut;
mod huong_dan;
mod ket_qua_kiem_tra;
mod menu_nguon;
mod nhan_khop_cot;
mod nhom_nguon;
mod o_bao_tri;
mod o_du_lieu_chung;
mod o_lich_tiec;
mod o_nang_luong;
mod xoa_nguon;

use leptos::prelude::*;
use leptos_router::hooks::use_location;
use crate::api::auth::am_root_admin;
use crate::api::ghi_sheet::sheet_cho_duyet;
use crate::api::databases::{list_data_groups, list_databases};
use crate::api::google_keys::{google_app_keys, list_google_keys};
use crate::event_visual::api::mail_settings_get;
use crate::api::sheet_sources::{list_sheet_sources, SheetSourceItem};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::sheet_sync_modal::SheetSyncModal;
use crate::ho_so::api::hoso_settings_get;
use crate::ho_so::ui::HoSoSourcePanel;
use crate::sua_chua::api::suachua_settings_get;
use crate::sua_chua::ui::SuaChuaSourcePanel;
use crate::components::ssr_once::reactive_view;
use self::admin_goc::{ChanAdminGoc, RootAdmin};
use self::cai_dat::{CaiDatPanel, DbCtx, GroupsCtx, KeysCtx, MailCtx};
use self::cho_duyet::{dang_xem, ChoDuyetPanel, NutChoDuyet};
use self::chung::{AppTab, CheckResults, OpenDetails, OpenGuides, o_from_search, share_for};
use self::form_nguon::{FormTarget, SourceFormModal};
use self::hang_nut::HangNutApp;
use self::o_bao_tri::OBaoTri;
use self::o_du_lieu_chung::{xem_muc::XemMucPanel, CuaSoDlc, DlcCtx, ODuLieuChung};
use self::o_lich_tiec::{KhungMail, OLichTiec};
use self::o_nang_luong::ONangLuong;
use self::xoa_nguon::DeleteSourceModal;

#[component]
pub fn DataSourcesPanel() -> impl IntoView {
    let refresh = RwSignal::new(0u32);
    // Các nguồn đang mở "Chi tiết lỗi" (đọc ở HangNguon)
    provide_context(OpenDetails(RwSignal::new(Vec::new())));
    // "Hướng dẫn cài đặt" đang mở và kết quả "Kiểm tra kết nối" vừa chạy: cũng giữ ở ngoài để làm mới danh sách không làm mất
    provide_context(OpenGuides(RwSignal::new(Vec::new())));
    provide_context(CheckResults(RwSignal::new(Default::default())));
    let list = Resource::new(move || refresh.get(), |_| list_sheet_sources());
    // Hai Resource dưới tính chấm màu của nút MR / Hồ sơ và là số liệu của hai panel đó (`mr_rev` += 1 để nạp lại)
    let mr_rev = RwSignal::new(0u32);
    let mr = Resource::new(move || mr_rev.get(), |_| suachua_settings_get());
    let hoso = Resource::new(|| (), |_| hoso_settings_get());
    // Khóa Google: đọc một lần cho cả chấm nút, mục A, mục B (và TASK-217); `keys_rev` += 1 để nạp lại
    let keys_rev = RwSignal::new(0u32);
    let keys = Resource::new(move || keys_rev.get(), |_| list_google_keys());
    let app_keys = Resource::new(move || keys_rev.get(), |_| google_app_keys());
    provide_context(KeysCtx { keys, app_keys, keys_rev });
    // Admin gốc: chỉ người này thấy nút và tab Cài đặt (đọc một lần, cùng chỗ với các Resource khác của trang)
    let root = Resource::new(|| (), |_| am_root_admin());
    provide_context(RootAdmin(root));
    let form_open = RwSignal::new(None::<FormTarget>);
    let delete_target = RwSignal::new(None::<SheetSourceItem>);
    // Nguồn đang mở hộp thoại đồng bộ
    let sync_target = RwSignal::new(None::<SheetSourceItem>);
    let on_changed = Callback::new(move |_: ()| refresh.update(|n| *n += 1));
    // Đọc từ vị trí của router (không dùng use_query_map: memo của nó bị hủy khi khung 404 thay thế, xem app_header.rs)
    let search = use_location().search;
    let current = Signal::derive(move || o_from_search(&search.get()));
    // Hàng chờ ghi lên Sheet: số trên nút ở ô Bảo trì và màn hình "Chờ duyệt ghi Sheet" (`?xem=cho-duyet`) dùng chung
    let xem_cho_duyet = Memo::new(move |_| current.get() == AppTab::BaoTri && dang_xem(&search.get()));
    let ghi_rev = RwSignal::new(0u32);
    let ghi = Resource::new(
        move || (ghi_rev.get(), refresh.get(), matches!(current.get(), AppTab::BaoTri | AppTab::DuLieuChung)),
        |(_, _, on)| async move { if on { sheet_cho_duyet().await } else { Ok(Default::default()) } },
    );
    // Mục C. Database: tạo ở đây (cùng chỗ với KeysCtx) để thứ tự Resource giữa máy chủ và trình duyệt khớp nhau khi
    // hydrate; chỉ gọi máy chủ khi đang ở ô Cài đặt (danh sách có kết nối thử tới từng database)
    let db_rev = RwSignal::new(0u32);
    let db_list = Resource::new(
        move || (db_rev.get(), current.get() == AppTab::CaiDat),
        |(_, on)| async move { if on { list_databases().await } else { Ok(Vec::new()) } },
    );
    provide_context(DbCtx { list: db_list, rev: db_rev });
    // Mục D (nhóm dữ liệu): cùng lý do
    let group_rev = RwSignal::new(0u32);
    let group_list = Resource::new(
        move || (group_rev.get(), current.get() == AppTab::CaiDat),
        |(_, on)| async move { if on { list_data_groups().await } else { Ok(Vec::new()) } },
    );
    provide_context(GroupsCtx { list: group_list, rev: group_rev });
    // Mục E (Mail): cùng lý do, chỉ đọc khi đang ở ô Cài đặt
    let mail_rev = RwSignal::new(0u32);
    let mail = Resource::new(
        move || (mail_rev.get(), current.get() == AppTab::CaiDat),
        |(_, on)| async move { if on { mail_settings_get().await } else { Err(ServerFnError::new("Không ở ô Cài đặt")) } },
    );
    provide_context(MailCtx { mail, rev: mail_rev });
    // Ô Dữ liệu chung: danh sách và trang mục đang xem
    let dlc = DlcCtx::new(search, current, refresh);

    view! {
        <div class:hidden=move || xem_cho_duyet.get() || dlc.dang_xem.with(|d| d.is_some())>
            <HangNutApp current=current list=list mr=mr hoso=hoso keys=keys root=root />
        </div>

        {reactive_view(move || match current.get() {
            _ if xem_cho_duyet.get() => view! { <ChoDuyetPanel ds=ghi rev=ghi_rev /> }.into_any(),
            AppTab::DuLieuChung if dlc.dang_xem.with(|d| d.is_some()) => view! { <XemMucPanel ctx=dlc /> }.into_any(),
            // Panel của gói đóng kín có Transition riêng (Resource tạo ở trên): dựng thẳng, không bọc trong Transition của trang này
            AppTab::Mr => view! { <SuaChuaSourcePanel loaded=mr reload=mr_rev /> }.into_any(),
            AppTab::HoSo => view! { <HoSoSourcePanel loaded=hoso /> }.into_any(),
            AppTab::CaiDat => view! { <ChanAdminGoc><CaiDatPanel /></ChanAdminGoc> }.into_any(),
            tab => view! {
                <Transition fallback=|| view! { <TableSkeleton /> }>
                    {move || Suspend::new(async move {
                        let items = list.await;
                        let key_list = keys.await;
                        let app_key_list = app_keys.await;
                        match items {
                            Ok(items) => {
                                // Key the app of this tab uses (shown on every source row); a failed read is not "no key"
                                let app = match tab {
                                    AppTab::LichTiec => "events",
                                    AppTab::NangLuong => "nangluong",
                                    AppTab::DuLieuChung => "common_data",
                                    _ => "maintenance",
                                };
                                let (share, keys_failed) = match (&key_list, &app_key_list) {
                                    (Ok(k), Ok(ak)) => (share_for(app, k, ak), false),
                                    _ => (None, true),
                                };
                                if tab == AppTab::LichTiec {
                                    view! {
                                        <OLichTiec
                                            items=items
                                            share=share
                                            keys_failed=keys_failed
                                            form_open=form_open
                                            delete_target=delete_target
                                            sync_target=sync_target
                                            on_changed=on_changed
                                        />
                                    }
                                    .into_any()
                                } else if tab == AppTab::NangLuong {
                                    view! {
                                        <ONangLuong
                                            items=items
                                            share=share
                                            keys_failed=keys_failed
                                            form_open=form_open
                                            delete_target=delete_target
                                            sync_target=sync_target
                                            on_changed=on_changed
                                        />
                                    }
                                    .into_any()
                                } else if tab == AppTab::DuLieuChung {
                                    view! {
                                        <NutChoDuyet ds=ghi.await />
                                        <ODuLieuChung
                                            danh_sach=dlc.danh_sach.await
                                            items=items
                                            share=share
                                            keys_failed=keys_failed
                                            cua_so=dlc.cua_so
                                            delete_target=delete_target
                                            sync_target=sync_target
                                            on_changed=on_changed
                                        />
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <NutChoDuyet ds=ghi.await />
                                        <OBaoTri
                                            items=items
                                            share=share
                                            keys_failed=keys_failed
                                            form_open=form_open
                                            delete_target=delete_target
                                            sync_target=sync_target
                                            on_changed=on_changed
                                        />
                                    }
                                    .into_any()
                                }
                            }
                            Err(e) => view! { <ErrorNotice title="Không tải được danh sách nguồn." message=crate::components::ui::err_text(&e) /> }.into_any(),
                        }
                    })}
                </Transition>
                {(tab == AppTab::LichTiec).then(|| view! { <KhungMail /> })}
            }
            .into_any(),
        })}

        <CuaSoDlc cua_so=dlc.cua_so on_changed=on_changed />
        {move || {
            form_open.get().map(|target| view! {
                <SourceFormModal
                    target=target
                    on_close=Callback::new(move |_| form_open.set(None))
                    on_saved=Callback::new(move |_| {
                        form_open.set(None);
                        on_changed.run(());
                    })
                />
            })
        }}
        {move || {
            sync_target.get().map(|item| view! {
                <SheetSyncModal
                    source_id=item.id.clone()
                    kind=item.kind.clone()
                    label=item.label.clone()
                    on_close=Callback::new(move |_| sync_target.set(None))
                    on_done=on_changed
                />
            })
        }}
        {move || {
            delete_target.get().map(|item| view! {
                <DeleteSourceModal
                    item=item
                    on_close=Callback::new(move |_| delete_target.set(None))
                    on_done=Callback::new(move |_| {
                        delete_target.set(None);
                        on_changed.run(());
                    })
                />
            })
        }}
    }
}
