//! Tab "Cài đặt" of Quản trị › Nguồn dữ liệu (`?o=cai-dat`, Admin only): lettered sections A–E, all closed on open.
//! This task draws A (Google keys) and B (key per app); C, D, E are added by their own tasks as more `MucCaiDat`.

mod chung;
mod khoa_google;
mod muc;
mod ung_dung_khoa;

use leptos::prelude::*;

use self::chung::{ADD_BTN, DeleteTarget, KeyDialog};
use self::khoa_google::{DoiTenKhoa, KhoaGoogle, ThemThayKhoa, XoaKhoa};
use self::muc::MucCaiDat;
use self::ung_dung_khoa::UngDungKhoa;
use crate::api::google_keys::GoogleKeyItem;

pub(super) use self::chung::KeysCtx;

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

/// Section letter of `muc=` in a query string, lowercase ("?tab=sources&o=cai-dat&muc=a" -> `a`).
fn muc_from_search(search: &str) -> Option<char> {
    let v = search.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix("muc="))?;
    let mut it = v.chars();
    let c = it.next()?;
    (it.next().is_none() && c.is_ascii_alphabetic()).then(|| c.to_ascii_lowercase())
}

#[component]
pub(super) fn CaiDatPanel() -> impl IntoView {
    let ctx = expect_context::<KeysCtx>();
    // Every section starts closed and the state is not remembered (spec), except the one a link asks for (`&muc=a`,
    // the link of "Khóa của ứng dụng bị lỗi — xem tab Cài đặt" on a source row)
    let wanted = leptos_router::hooks::use_location().search.get_untracked();
    let open_a = RwSignal::new(muc_from_search(&wanted) == Some('a'));
    let open_b = RwSignal::new(false);
    let key_dialog = RwSignal::new(None::<KeyDialog>);
    let delete_dialog = RwSignal::new(None::<DeleteTarget>);
    let rename_dialog = RwSignal::new(None::<GoogleKeyItem>);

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
            <div class="flex items-start gap-2 rounded-[10px] bg-ui-accent-bg-soft px-3 py-2.5 text-[13px] text-ui-accent" data-testid="khoi-khoa-an">
                <span>
                    "🔒 Nội dung khóa, địa chỉ database và mật khẩu mail đã cất trong database chính và " <b>"không hiển thị lại"</b>
                    ". File .env chỉ còn " <code>"DATABASE_URL"</code> ", " <code>"ADMIN_USERNAME"</code> ", " <code>"ADMIN_PASSWORD"</code>
                    ". Chỉ Admin thấy mục này. Mỗi lần thêm, thay, xóa khóa hoặc đổi khóa cho ứng dụng; thêm, xóa database hoặc chuyển dữ liệu; sửa cấu hình mail được ghi vào "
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
    }
}

#[cfg(test)]
mod tests {
    use super::muc_from_search;

    #[test]
    fn muc_query() {
        assert_eq!(muc_from_search("?tab=sources&o=cai-dat&muc=a"), Some('a'));
        assert_eq!(muc_from_search("muc=B"), Some('b'));
        assert_eq!(muc_from_search("?o=cai-dat"), None);
        assert_eq!(muc_from_search("?muc=ab"), None);
        assert_eq!(muc_from_search("?muc="), None);
    }
}
