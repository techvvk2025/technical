//! Tab "Người dùng" trong Cài đặt: bảng tài khoản và các cửa sổ thao tác (mỗi cửa sổ một file).

mod bo_loc;
mod chung;
mod dat_lai;
mod dau_trang;
mod hang;
mod khoa;
mod mat_khau_tam;
mod menu_thao_tac;
mod nhan;
mod nut_loc;
mod sua;
mod the_dien_thoai;
mod them;
mod xoa;

use leptos::prelude::*;
use leptos_router::hooks::use_location;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use crate::api::settings::{list_accounts, AccountItem, unlock_account_login};
use self::chung::NETWORK_ERROR;
use self::mat_khau_tam::CredentialModal;
use self::them::CreateAccountModal;
use self::sua::EditAccountModal;
use self::dat_lai::ResetPasswordModal;
use self::khoa::ToggleActiveModal;
use self::xoa::DeleteAccountModal;
use self::hang::AccountRow;
use self::bo_loc::{chip_counts, dept_from_search, filtered, settle_dept, StatusChip};
use self::dau_trang::DauTrangNguoiDung;
use self::nut_loc::NutLocTrangThai;
use self::the_dien_thoai::TheTaiKhoan;
use crate::components::ui::text_fold::fold;

#[component]
pub fn AccountsPanel() -> impl IntoView {
    let refresh = RwSignal::new(0u32);
    let accounts = Resource::new(move || refresh.get(), |_| list_accounts());

    // Filters live in the browser; they are panel-level signals so a reload after an action keeps them.
    let text = RwSignal::new(String::new());
    let role = RwSignal::new(String::new());
    // Read once, in the component body (same value on the server and in the browser)
    let search = use_location().search;
    let dept = RwSignal::new(dept_from_search(&search.get_untracked()));
    let chip = RwSignal::new(StatusChip::All);
    // Id of the account whose "⋯" menu is open (one at a time)
    let menu_open = RwSignal::new(None::<String>);

    // Click outside any "⋯" menu (or scrolling the page) closes the open menu. A click on another "⋯" is inside
    // `[data-menu-root]`, so it is not closed here and that button opens its own menu at once.
    Effect::new(move |_| {
        use leptos::wasm_bindgen::JsCast;
        let click = window_event_listener(leptos::ev::click, move |e| {
            if menu_open.get_untracked().is_none() {
                return;
            }
            let inside = e
                .target()
                .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                .map(|el| el.closest("[data-menu-root]").ok().flatten().is_some())
                .unwrap_or(false);
            if !inside {
                menu_open.set(None);
            }
        });
        let scroll = window_event_listener(leptos::ev::scroll, move |_| {
            if menu_open.get_untracked().is_some() {
                menu_open.set(None);
            }
        });
        // The menu is placed from the button when it opens; a resized window would leave it in the wrong place
        let resize = window_event_listener(leptos::ev::resize, move |_| {
            if menu_open.get_untracked().is_some() {
                menu_open.set(None);
            }
        });
        on_cleanup(move || {
            click.remove();
            scroll.remove();
            resize.remove();
        });
    });

    // The department of the filter lost its last account (deleted or moved): back to "all departments" (RV-1-01 TASK-139)
    Effect::new(move |_| {
        if let Some(Ok(list)) = accounts.get() {
            let current = dept.get_untracked();
            let settled = settle_dept(&list, &current);
            if settled != current {
                dept.set(settled);
            }
        }
    });

    let create_open = RwSignal::new(false);
    let editing = RwSignal::new(None::<AccountItem>);
    let resetting = RwSignal::new(None::<AccountItem>);
    let toggling = RwSignal::new(None::<AccountItem>);
    let deleting = RwSignal::new(None::<AccountItem>);
    // Mật khẩu tạm vừa tạo: (họ tên, tên đăng nhập, mật khẩu). Hiện một lần rồi bị xóa khỏi bộ nhớ.
    let credential = RwSignal::new(None::<(String, String, String)>);

    let on_edit = Callback::new(move |item: AccountItem| editing.set(Some(item)));
    let on_reset = Callback::new(move |item: AccountItem| resetting.set(Some(item)));
    let on_toggle = Callback::new(move |item: AccountItem| toggling.set(Some(item)));
    let on_delete = Callback::new(move |item: AccountItem| deleting.set(Some(item)));
    // Mở khóa đăng nhập (do nhập sai mật khẩu nhiều lần): thao tác nhẹ nên không cần hộp xác nhận
    let toasts = expect_context::<Toasts>();
    let unlock_action = Action::new(move |user_id: &String| {
        let user_id = user_id.clone();
        async move { unlock_account_login(user_id).await }
    });
    Effect::new(move |_| match unlock_action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            refresh.update(|n| *n += 1);
        }
        Some(Ok(r)) => toasts.push(false, r.message.clone()),
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });
    let on_unlock = Callback::new(move |item: AccountItem| {
        unlock_action.dispatch(item.id.clone());
    });
    view! {
        <DauTrangNguoiDung accounts=accounts text=text role=role dept=dept on_create=Callback::new(move |_| create_open.set(true)) />

        <Transition fallback=|| view! { <div class="mb-2 h-10"></div> }>
            {move || {
                accounts.get().and_then(|r| r.ok()).map(|list| {
                    let t = fold(text.get().trim());
                    let counts = chip_counts(&list, &t, &role.get(), &dept.get());
                    view! { <NutLocTrangThai counts=counts chip=chip /> }
                })
            }}
        </Transition>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                accounts.get().map(|result| match result {
                    Ok(list) => {
                        let t = fold(text.get().trim());
                        let list = filtered(list, &t, &role.get(), &dept.get(), chip.get());
                        let cards = list
                            .iter()
                            .cloned()
                            .map(|item| {
                                view! { <TheTaiKhoan item=item menu_open=menu_open on_edit=on_edit on_reset=on_reset on_toggle=on_toggle on_unlock=on_unlock on_delete=on_delete /> }
                            })
                            .collect_view();
                        let rows = list
                            .into_iter()
                            .map(|item| {
                                view! { <AccountRow item=item menu_open=menu_open on_edit=on_edit on_reset=on_reset on_toggle=on_toggle on_unlock=on_unlock on_delete=on_delete /> }
                            })
                            .collect_view();
                        view! {
                            <div class="mt-2 hidden overflow-x-auto rounded-xl border border-ui-line bg-ui-surface md:block">
                                <table class="w-full text-sm">
                                    <thead>
                                        <tr class="text-left text-xs font-semibold text-ui-muted">
                                            <th class="whitespace-nowrap px-2 py-1.5 font-semibold">"Họ tên"</th>
                                            <th class="whitespace-nowrap px-2 py-1.5 font-semibold">"Tên đăng nhập"</th>
                                            <th class="whitespace-nowrap px-2 py-1.5 font-semibold">"Vai trò"</th>
                                            <th class="whitespace-nowrap px-2 py-1.5 font-semibold">"Bộ phận"</th>
                                            <th class="whitespace-nowrap px-2 py-1.5 font-semibold">"Trạng thái"</th>
                                            <th class="whitespace-nowrap px-2 py-1.5 font-semibold">"Đăng nhập gần nhất"</th>
                                            <th class="sticky right-0 bg-ui-surface px-2 py-1.5"></th>
                                        </tr>
                                    </thead>
                                    <tbody>{rows}</tbody>
                                </table>
                            </div>
                            <div class="mt-2 flex flex-col gap-2 md:hidden">{cards}</div>
                        }
                        .into_any()
                    }
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được danh sách tài khoản." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>

        <Suspense fallback=|| ()>
            {move || {
                create_open.get().then(|| view! {
                    <CreateAccountModal
                        on_close=Callback::new(move |_| create_open.set(false))
                        on_created=Callback::new(move |cred: (String, String, String)| {
                            create_open.set(false);
                            credential.set(Some(cred));
                            refresh.update(|n| *n += 1);
                        })
                    />
                })
            }}
        </Suspense>

        <Suspense fallback=|| ()>
            {move || {
                editing.get().map(|item| view! {
                    <EditAccountModal
                        item=item
                        on_close=Callback::new(move |_| editing.set(None))
                        on_saved=Callback::new(move |_| {
                            editing.set(None);
                            refresh.update(|n| *n += 1);
                        })
                    />
                })
            }}
        </Suspense>

        <Suspense fallback=|| ()>
            {move || {
                resetting.get().map(|item| view! {
                    <ResetPasswordModal
                        item=item
                        on_close=Callback::new(move |_| resetting.set(None))
                        on_done=Callback::new(move |cred: (String, String, String)| {
                            resetting.set(None);
                            credential.set(Some(cred));
                            refresh.update(|n| *n += 1);
                        })
                    />
                })
            }}
        </Suspense>

        <Suspense fallback=|| ()>
            {move || {
                toggling.get().map(|item| view! {
                    <ToggleActiveModal
                        item=item
                        on_close=Callback::new(move |_| toggling.set(None))
                        on_done=Callback::new(move |_| {
                            toggling.set(None);
                            refresh.update(|n| *n += 1);
                        })
                    />
                })
            }}
        </Suspense>

        <Suspense fallback=|| ()>
            {move || {
                deleting.get().map(|item| view! {
                    <DeleteAccountModal
                        item=item
                        on_close=Callback::new(move |_| deleting.set(None))
                        on_done=Callback::new(move |_| {
                            deleting.set(None);
                            refresh.update(|n| *n += 1);
                        })
                    />
                })
            }}
        </Suspense>

        <Suspense fallback=|| ()>
            {move || {
                credential.get().map(|(full_name, username, password)| view! {
                    <CredentialModal
                        full_name=full_name
                        username=username
                        password=password
                        on_close=Callback::new(move |_| credential.set(None))
                    />
                })
            }}
        </Suspense>
    }
}