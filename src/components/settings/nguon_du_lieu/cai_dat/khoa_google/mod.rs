//! Section A of the Cài đặt tab: the Google service account keys (table on desktop, cards on a phone) and the dialogs
//! to add, replace, rename and delete a key.

mod doi_ten;
mod hang_khoa;
mod khoi_loi;
mod kiem_tra;
mod menu_khoa;
mod nut_chep;
mod the_khoa;
mod them_thay;
mod xoa_khoa;

pub(super) use self::doi_ten::DoiTenKhoa;
pub(super) use self::them_thay::ThemThayKhoa;
pub(super) use self::xoa_khoa::XoaKhoa;

use leptos::prelude::*;

use crate::api::google_keys::GoogleKeyItem;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use super::chung::{DeleteTarget, KeysCtx};
use self::hang_khoa::HangKhoa;
use self::the_khoa::TheKhoa;

/// Vietnamese text for a failed load (the raw server-function error is English and not useful to read).
pub(super) const LOAD_ERROR_TEXT: &str = "Máy chủ chưa trả được dữ liệu. Tải lại trang hoặc thử lại sau ít phút.";

const TH: &str = "whitespace-nowrap border-b border-ui-line p-2 text-left text-xs font-semibold text-ui-muted";

#[component]
pub(super) fn KhoaGoogle(
    on_replace: Callback<GoogleKeyItem>,
    on_rename: Callback<GoogleKeyItem>,
    on_delete: Callback<DeleteTarget>,
) -> impl IntoView {
    let ctx = expect_context::<KeysCtx>();
    let keys = ctx.keys;
    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || Suspend::new(async move {
                match keys.await {
                    Ok(list) => {
                        let default_key = list.iter().find(|k| k.is_default).cloned();
                        let rows = list
                            .iter()
                            .map(|k| {
                                view! {
                                    <HangKhoa
                                        item=k.clone()
                                        default_key=default_key.clone()
                                        on_replace=on_replace
                                        on_rename=on_rename
                                        on_delete=on_delete
                                    />
                                }
                            })
                            .collect_view();
                        let cards = list
                            .iter()
                            .map(|k| {
                                view! {
                                    <TheKhoa
                                        item=k.clone()
                                        default_key=default_key.clone()
                                        on_replace=on_replace
                                        on_rename=on_rename
                                        on_delete=on_delete
                                    />
                                }
                            })
                            .collect_view();
                        let empty = list.is_empty().then(|| view! {
                            <p class="m-0 text-[0.8125rem] text-ui-muted" data-testid="chua-co-khoa">
                                "Chưa có khóa nào. Bấm \"+ Thêm khóa\" để thêm khóa Service Account."
                            </p>
                        });
                        let filled = (!list.is_empty()).then(move || view! {
                            <div class="hidden min-[1240px]:block overflow-x-auto">
                                <table class="w-full border-collapse" data-testid="bang-khoa">
                                    <thead>
                                        <tr>
                                            <th class=TH>"Tên khóa"</th>
                                            <th class=TH>"Email Service Account"</th>
                                            <th class=TH>"Trạng thái"</th>
                                            <th class=TH>"Ứng dụng dùng"</th>
                                            <th class=TH>"Tải lên"</th>
                                            <th class=TH></th>
                                        </tr>
                                    </thead>
                                    <tbody>{rows}</tbody>
                                </table>
                            </div>
                            <div class="flex flex-col gap-2 min-[1240px]:hidden">{cards}</div>
                        });
                        view! { {empty} {filled} }.into_any()
                    }
                    // Only an Admin reaches this tab, so the error is shown (J4)
                    Err(_) => view! { <ErrorNotice title="Không tải được danh sách khóa." message=LOAD_ERROR_TEXT.to_string() /> }.into_any(),
                }
            })}
        </Transition>
    }
}
