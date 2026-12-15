//! Tab "Người dùng" trong Cài đặt: bảng tài khoản và các cửa sổ thao tác (mỗi cửa sổ một file).

mod chung;
mod dat_lai;
mod hang;
mod khoa;
mod mat_khau_tam;
mod sua;
mod them;
mod xoa;

use leptos::prelude::*;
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

#[component]
pub fn AccountsPanel() -> impl IntoView {
    let refresh = RwSignal::new(0u32);
    let accounts = Resource::new(move || refresh.get(), |_| list_accounts());

    let create_open = RwSignal::new(false);
    let editing = RwSignal::new(None::<AccountItem>);
    let resetting = RwSignal::new(None::<AccountItem>);
    let toggling = RwSignal::new(None::<AccountItem>);
    let deleting = RwSignal::new(None::<AccountItem>);
    // Mật khẩu tạm vừa tạo: (tên đăng nhập, mật khẩu). Hiện một lần rồi bị xóa khỏi bộ nhớ.
    let credential = RwSignal::new(None::<(String, String)>);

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
        <div class="mb-4 flex flex-wrap items-center justify-between gap-3">
            <p class="text-sm text-slate-400">
                <Transition fallback=|| ()>
                    {move || {
                        accounts.get().and_then(|r| r.ok()).map(|list| {
                            let total = list.len();
                            let active = list.iter().filter(|a| a.is_active).count();
                            let waiting = list.iter().filter(|a| a.must_change_password && a.is_active).count();
                            let never = list.iter().filter(|a| a.last_login.is_empty() && a.is_active).count();
                            format!(
                                "{total} tài khoản · {active} đang hoạt động · {waiting} chờ đổi mật khẩu tạm · {never} chưa từng đăng nhập"
                            )
                        })
                    }}
                </Transition>
            </p>
            <button
                type="button"
                class="inline-flex h-9 items-center gap-2 rounded-full bg-cyan-400 px-4 text-xs font-semibold text-slate-950 transition hover:bg-cyan-300"
                on:click=move |_| create_open.set(true)
            >
                "+ Thêm tài khoản"
            </button>
        </div>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                accounts.get().map(|result| match result {
                    Ok(list) => {
                        let rows = list
                            .into_iter()
                            .map(|item| {
                                view! { <AccountRow item=item on_edit=on_edit on_reset=on_reset on_toggle=on_toggle on_unlock=on_unlock on_delete=on_delete /> }
                            })
                            .collect_view();
                        view! {
                            <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">
                                <div class="sticky-head overflow-auto md:max-h-[calc(100dvh-11rem)]">
                                    <table class="w-full min-w-[48rem] text-sm">
                                        <thead class="bg-white/[0.03] text-xs uppercase tracking-wide text-slate-400">
                                            <tr>
                                                <th class="px-3 py-3 text-left font-medium">"Họ tên"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Tên đăng nhập"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Vai trò"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Bộ phận"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Trạng thái"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Đăng nhập gần nhất"</th>
                                                <th class="px-3 py-3"></th>
                                            </tr>
                                        </thead>
                                        <tbody>{rows}</tbody>
                                    </table>
                                </div>
                            </div>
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

        {move || {
            create_open.get().then(|| view! {
                <CreateAccountModal
                    on_close=Callback::new(move |_| create_open.set(false))
                    on_created=Callback::new(move |(username, password): (String, String)| {
                        create_open.set(false);
                        credential.set(Some((username, password)));
                        refresh.update(|n| *n += 1);
                    })
                />
            })
        }}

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

        {move || {
            resetting.get().map(|item| view! {
                <ResetPasswordModal
                    item=item
                    on_close=Callback::new(move |_| resetting.set(None))
                    on_done=Callback::new(move |(username, password): (String, String)| {
                        resetting.set(None);
                        credential.set(Some((username, password)));
                        refresh.update(|n| *n += 1);
                    })
                />
            })
        }}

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

        {move || {
            credential.get().map(|(username, password)| view! {
                <CredentialModal
                    username=username
                    password=password
                    on_close=Callback::new(move |_| credential.set(None))
                />
            })
        }}
    }
}
