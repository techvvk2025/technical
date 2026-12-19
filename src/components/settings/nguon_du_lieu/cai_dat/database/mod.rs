//! Section C of the Cài đặt tab: the databases (main one from `DATABASE_URL` + the ones added here), as a table on
//! desktop and cards on a phone, with the dialogs to add, rename and remove a database. Mockups
//! `NguonDuLieu_CaiDatKhoa_Database`, `_ThemDatabase` (and the `M…` phone versions).

mod chung;
mod doi_ten;
mod hang;
mod kiem_tra;
mod menu;
mod the;
mod them;
mod thoi_gian_cho;
mod xoa;

pub(in crate::components::settings::nguon_du_lieu) use self::chung::DbCtx;
pub(super) use self::doi_ten::DoiTenDb;
pub(super) use self::them::ThemDb;
pub(super) use self::thoi_gian_cho::ThoiGianCho;
pub(super) use self::xoa::XoaDb;

use leptos::prelude::*;

use crate::api::databases::DatabaseItem;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use self::hang::HangDb;
use self::the::TheDb;

const LOAD_ERROR_TEXT: &str = "Máy chủ chưa trả được dữ liệu. Tải lại trang hoặc thử lại sau ít phút.";
const TH: &str = "whitespace-nowrap border-b border-ui-line p-2 text-left text-xs font-semibold text-ui-muted";

/// Number of databases next to the title of C (empty while loading).
pub(super) fn db_count(ctx: DbCtx) -> ViewFn {
    ViewFn::from(move || {
        view! {
            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    ctx.list.await.ok().map(|l| view! { <span class="font-medium text-ui-muted" data-testid="so-database">{l.len()}</span> })
                })}
            </Suspense>
        }
    })
}

#[component]
pub(super) fn Database(
    on_timeout: Callback<DatabaseItem>,
    on_rename: Callback<DatabaseItem>,
    on_delete: Callback<DatabaseItem>,
) -> impl IntoView {
    let ctx = expect_context::<DbCtx>();
    let list = ctx.list;
    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || Suspend::new(async move {
                match list.await {
                    Ok(items) => {
                        let scanned = items.iter().find(|d| d.is_main).map(|d| d.scanned_at.clone()).unwrap_or_default();
                        let rows = items.iter().map(|d| view! { <HangDb item=d.clone() on_timeout=on_timeout on_rename=on_rename on_delete=on_delete /> }).collect_view();
                        let cards = items.iter().map(|d| view! { <TheDb item=d.clone() on_timeout=on_timeout on_rename=on_rename on_delete=on_delete /> }).collect_view();
                        view! {
                            <p class="m-0 mb-2 text-xs text-ui-muted" data-testid="ghi-chu-database">
                                "Database chính lấy từ " <code>"DATABASE_URL"</code>
                                " trong .env, giữ tài khoản, nhật ký, danh sách database và khóa; không xóa được."
                                {(!scanned.is_empty()).then(|| format!(" Dung lượng quét lúc {scanned}."))}
                            </p>
                            <div class="hidden min-[1240px]:block overflow-x-auto">
                                <table class="w-full border-collapse" data-testid="bang-database">
                                    <thead>
                                        <tr>
                                            <th class=TH>"Tên database"</th>
                                            <th class=TH>"Máy chủ"</th>
                                            <th class=TH>"Trạng thái"</th>
                                            <th class=TH>"Dung lượng"</th>
                                            <th class=TH>"Nhóm dữ liệu"</th>
                                            <th class=TH></th>
                                        </tr>
                                    </thead>
                                    <tbody>{rows}</tbody>
                                </table>
                            </div>
                            <div class="flex flex-col gap-2 min-[1240px]:hidden">{cards}</div>
                        }
                        .into_any()
                    }
                    Err(_) => view! { <ErrorNotice title="Không tải được danh sách database." message=LOAD_ERROR_TEXT.to_string() /> }.into_any(),
                }
            })}
        </Transition>
    }
}
