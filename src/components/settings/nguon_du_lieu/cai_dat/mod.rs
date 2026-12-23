//! Tab "Cài đặt" of Quản trị › Nguồn dữ liệu (`?o=cai-dat`, admin gốc only: see `admin_goc.rs`): lettered sections A–E, all closed on open.
//! A (Google keys) and B (key per app) are TASK-216, C (databases) is in `database/`, D (data groups) in `nhom_du_lieu/`, E (servers: Mail) is TASK-218.
//! `?muc=a..e` opens that section on load.

mod chung;
mod database;
mod khoa_google;
mod may_chu;
mod muc;
mod nhom_du_lieu;
mod ung_dung_khoa;

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use self::chung::{muc_from_search, ADD_BTN, DeleteTarget, KeyDialog};
use self::database::{db_count, Database, DoiTenDb, ThemDb, ThoiGianCho, XoaDb};
use self::khoa_google::{DoiTenKhoa, KhoaGoogle, ThemThayKhoa, XoaKhoa};
use self::may_chu::MayChu;
use self::muc::MucCaiDat;
use self::nhom_du_lieu::{ChuyenDuLieu, ChuyenLoi, ChuyenXongBanner, DangChuyen, DoiTenNhom, MoveDialog, NhomDuLieu, XoaBanCu};
use self::ung_dung_khoa::UngDungKhoa;
use crate::api::databases::{DataGroupItem, DatabaseItem};
use crate::api::google_keys::GoogleKeyItem;

pub(super) use self::chung::KeysCtx;
pub(super) use self::database::DbCtx;
pub(super) use self::may_chu::MailCtx;
pub(super) use self::nhom_du_lieu::GroupsCtx;

/// Number of keys next to the title of A. Reads `keys`, so it has its own `<Suspense>` (empty while loading).
fn key_count(ctx: KeysCtx) -> ViewFn {
    ViewFn::from(move || {
        view! {
            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    ctx.keys
                        .await
                        .ok()
                        .map(|list| view! { <span class="font-medium text-ui-muted" data-testid="so-khoa">{list.len()}</span> })
                })}
            </Suspense>
        }
    })
}

#[component]
pub(super) fn CaiDatPanel() -> impl IntoView {
    let ctx = expect_context::<KeysCtx>();
    // Every section starts closed and the state is not remembered (spec), except the one named by `?muc=` (a link from
    // the Lịch tiệc box opens E). Read untracked: server and browser see the same URL, so hydration matches.
    let muc = muc_from_search(&use_location().search.get_untracked());
    let open_a = RwSignal::new(muc == Some('a'));
    let open_b = RwSignal::new(muc == Some('b'));
    let open_c = RwSignal::new(muc == Some('c'));
    let open_d = RwSignal::new(muc == Some('d'));
    let group_rename = RwSignal::new(None::<DataGroupItem>);
    let move_dialog = RwSignal::new(None::<MoveDialog>);
    let open_e = RwSignal::new(muc == Some('e'));
    let key_dialog = RwSignal::new(None::<KeyDialog>);
    let delete_dialog = RwSignal::new(None::<DeleteTarget>);
    let rename_dialog = RwSignal::new(None::<GoogleKeyItem>);
    let db_ctx = expect_context::<DbCtx>();
    let db_add = RwSignal::new(false);
    let db_rename = RwSignal::new(None::<DatabaseItem>);
    let db_timeout = RwSignal::new(None::<DatabaseItem>);
    let db_delete = RwSignal::new(None::<DatabaseItem>);
    let db_add_button = ViewFn::from(move || {
        view! {
            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    db_ctx.list.await.is_ok().then(|| view! {
                        <button type="button" class=ADD_BTN on:click=move |_| db_add.set(true)>"+ Thêm database"</button>
                    })
                })}
            </Suspense>
        }
    });

    // No "+ Thêm khóa" while the key list failed to load
    let add_button = ViewFn::from(move || {
        view! {
            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    ctx.keys.await.is_ok().then(|| view! {
                        <button type="button" class=ADD_BTN on:click=move |_| key_dialog.set(Some(KeyDialog::Add))>"+ Thêm khóa"</button>
                    })
                })}
            </Suspense>
        }
    });

    view! {
        <div class="flex flex-col gap-2.5" data-testid="cai-dat">
            <MucCaiDat letter="A" title="Khóa Google" extra=" (Service Account)" count=key_count(ctx) actions=add_button open=open_a>
                <KhoaGoogle
                    on_replace=Callback::new(move |k: GoogleKeyItem| key_dialog.set(Some(KeyDialog::Replace(k))))
                    on_rename=Callback::new(move |k: GoogleKeyItem| rename_dialog.set(Some(k)))
                    on_delete=Callback::new(move |t: DeleteTarget| delete_dialog.set(Some(t)))
                />
            </MucCaiDat>
            <MucCaiDat letter="B" title="Cài đặt ứng dụng dùng khóa" open=open_b>
                <UngDungKhoa />
            </MucCaiDat>
            <ChuyenXongBanner />
            <MucCaiDat letter="C" title="Database" count=db_count(db_ctx) actions=db_add_button open=open_c>
                <Database
                    on_timeout=Callback::new(move |d: DatabaseItem| db_timeout.set(Some(d)))
                    on_rename=Callback::new(move |d: DatabaseItem| db_rename.set(Some(d)))
                    on_delete=Callback::new(move |d: DatabaseItem| db_delete.set(Some(d)))
                />
            </MucCaiDat>
            <MucCaiDat letter="D" title="Cài đặt database cho dữ liệu" open=open_d>
                <NhomDuLieu
                    on_rename=Callback::new(move |g: DataGroupItem| group_rename.set(Some(g)))
                    on_move=Callback::new(move |d: MoveDialog| move_dialog.set(Some(d)))
                />
            </MucCaiDat>
            <MucCaiDat letter="E" title="Cài đặt server" open=open_e>
                <MayChu />
            </MucCaiDat>
            <div class="flex items-start gap-2 rounded-[10px] bg-ui-accent-bg-soft px-3 py-2.5 text-[0.8125rem] text-ui-accent" data-testid="khoi-khoa-an">
                <span>
                    "🔒 Nội dung khóa, địa chỉ database và mật khẩu mail đã cất trong database chính và " <b>"không hiển thị lại"</b>
                    ". File .env chỉ còn " <code>"DATABASE_URL"</code> ", " <code>"ADMIN_USERNAME"</code> ", " <code>"ADMIN_PASSWORD"</code>
                    ". Chỉ admin gốc (tài khoản " <code>"ADMIN_USERNAME"</code> ") thấy mục này. Mỗi lần thêm, thay, xóa khóa hoặc đổi khóa cho ứng dụng; thêm, xóa database hoặc chuyển dữ liệu; sửa cấu hình mail được ghi vào "
                    <a href="/settings?tab=audit" class="underline">"Nhật ký thay đổi"</a> "."
                </span>
            </div>
        </div>

        {move || {
            key_dialog.get().map(|target| view! {
                <ThemThayKhoa target=target on_close=Callback::new(move |_| key_dialog.set(None)) />
            })
        }}
        {move || {
            delete_dialog.get().map(|target| view! {
                <XoaKhoa target=target on_close=Callback::new(move |_| delete_dialog.set(None)) />
            })
        }}
        {move || {
            rename_dialog.get().map(|item| view! {
                <DoiTenKhoa item=item on_close=Callback::new(move |_| rename_dialog.set(None)) />
            })
        }}
        {move || db_add.get().then(|| view! { <ThemDb on_close=Callback::new(move |_| db_add.set(false)) /> })}
        {move || db_rename.get().map(|d| view! { <DoiTenDb item=d on_close=Callback::new(move |_| db_rename.set(None)) /> })}
        {move || db_timeout.get().map(|d| view! { <ThoiGianCho item=d on_close=Callback::new(move |_| db_timeout.set(None)) /> })}
        {move || group_rename.get().map(|g| view! { <DoiTenNhom item=g on_close=Callback::new(move |_| group_rename.set(None)) /> })}
        {move || db_delete.get().map(|d| view! { <XoaDb item=d on_close=Callback::new(move |_| db_delete.set(None)) /> })}
        {move || {
            let close = Callback::new(move |_| move_dialog.set(None));
            let progress = Callback::new(move |g: DataGroupItem| move_dialog.set(Some(MoveDialog::Progress(g))));
            let failed = Callback::new(move |g: DataGroupItem| move_dialog.set(Some(MoveDialog::Failed(g))));
            move_dialog.get().map(|d| match d {
                MoveDialog::Start(g) => view! { <ChuyenDuLieu item=g on_close=close on_started=progress /> }.into_any(),
                MoveDialog::Progress(g) => view! { <DangChuyen item=g on_close=close on_failed=failed /> }.into_any(),
                MoveDialog::Failed(g) => view! { <ChuyenLoi item=g on_close=close on_retried=progress /> }.into_any(),
                MoveDialog::DeleteOld(g) => view! { <XoaBanCu item=g on_close=close /> }.into_any(),
            })
        }}
    }
}
