//! Section D of the Cài đặt tab "Cài đặt database cho dữ liệu": every data group with its app, name (✎), tables,
//! size and database (mockup `NguonDuLieu_CaiDatKhoa_Database`, part D). The list of groups is `GROUPS` in
//! src/api/databases.rs. "Chuyển dữ liệu" is shown greyed until the transfer is built (phase 4).

mod doi_ten;

pub(super) use self::doi_ten::DoiTenNhom;

use leptos::prelude::*;

use crate::api::databases::{size_text, DataGroupItem};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use super::chung::{Loaded, SMALL_BTN};

/// The group list of section D (created in `DataSourcesPanel`, next to `KeysCtx`). `rev` += 1 reloads it.
#[derive(Clone, Copy)]
pub(in crate::components::settings::nguon_du_lieu) struct GroupsCtx {
    pub list: Loaded<Vec<DataGroupItem>>,
    pub rev: RwSignal<u32>,
}

const TH: &str = "whitespace-nowrap border-b border-ui-line p-2 text-left text-xs font-semibold text-ui-muted";
const TD: &str = "border-b border-ui-line-soft p-2 align-middle text-[13px]";
const LOAD_ERROR_TEXT: &str = "Máy chủ chưa trả được dữ liệu. Tải lại trang hoặc thử lại sau ít phút.";
const MOVE_LATER: &str = "Chưa dùng được, có ở bản sau";
const TABLES: &str = "mt-0.5 break-all font-mono text-[11px] text-ui-muted";
const EDIT_BTN: &str = "inline-flex h-6 w-6 items-center justify-center rounded-md border border-ui-line-strong bg-ui-surface p-0 text-xs text-ui-ink transition hover:bg-ui-chip-soft";

fn size_view(g: &DataGroupItem) -> String {
    g.size_bytes.map(size_text).unwrap_or_else(|| "Chưa có dữ liệu".to_string())
}

/// Last cell: "Luôn ở database chính" for Hệ thống, otherwise the greyed "Chuyển dữ liệu" button.
fn move_cell(g: &DataGroupItem, card: bool) -> AnyView {
    if g.is_system {
        return view! { <span class="text-xs text-ui-muted">"Luôn ở database chính"</span> }.into_any();
    }
    let class = if card { format!("{SMALL_BTN} h-10 w-full") } else { SMALL_BTN.to_string() };
    view! {
        <div class="flex flex-col items-start gap-0.5">
            <button type="button" class=class disabled=true aria-disabled="true" title=MOVE_LATER>"Chuyển dữ liệu"</button>
            <span class="text-[11px] text-ui-muted">{MOVE_LATER}</span>
        </div>
    }
    .into_any()
}

fn name_view(g: &DataGroupItem, on_rename: Callback<DataGroupItem>) -> impl IntoView {
    let item = g.clone();
    view! {
        <span class="inline-flex items-center gap-1.5">
            <b>{g.name.clone()}</b>
            {(!g.is_system).then(|| view! {
                <button type="button" class=EDIT_BTN aria-label=format!("Đổi tên nhóm {}", g.name) title="Đổi tên nhóm"
                    on:click=move |_| on_rename.run(item.clone())>"✎"</button>
            })}
        </span>
        <div class=TABLES data-testid="nhom-bang">{if g.tables.is_empty() { "chưa có bảng".to_string() } else { g.tables.join(", ") }}</div>
    }
}

#[component]
pub(super) fn NhomDuLieu(on_rename: Callback<DataGroupItem>) -> impl IntoView {
    let list = expect_context::<GroupsCtx>().list;
    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || Suspend::new(async move {
                match list.await {
                    Ok(items) => {
                        let rows = items.iter().map(|g| view! {
                            <tr data-testid="nhom-hang" data-code=g.code.clone()>
                                <td class=format!("{TD} whitespace-nowrap")>{g.app.clone()}</td>
                                <td class=TD>{name_view(g, on_rename)}</td>
                                <td class=format!("{TD} whitespace-nowrap")>{size_view(g)}</td>
                                <td class=format!("{TD} whitespace-nowrap")>{if g.size_bytes.is_some() { g.database_name.clone() } else { "—".to_string() }}</td>
                                <td class=TD>{move_cell(g, false)}</td>
                            </tr>
                        }).collect_view();
                        let cards = items.iter().map(|g| view! {
                            <article class="flex flex-col gap-1.5 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5" data-testid="nhom-the" data-code=g.code.clone()>
                                <div class="text-xs text-ui-muted">{g.app.clone()}</div>
                                <div>{name_view(g, on_rename)}</div>
                                <div class="text-[13px]">
                                    {size_view(g)}
                                    {g.size_bytes.is_some().then(|| format!(" · {}", g.database_name))}
                                </div>
                                {move_cell(g, true)}
                            </article>
                        }).collect_view();
                        view! {
                            <p class="m-0 mb-2 text-xs text-ui-muted" data-testid="ghi-chu-nhom">
                                "Nhóm có sẵn theo ứng dụng, đổi tên được (✎). Dòng chữ nhỏ dưới tên là các bảng trong database của nhóm (tra trong code và read.md). "
                                "Đổi database của một nhóm bằng nút Chuyển dữ liệu: app chép dữ liệu sang database mới, kiểm tra đủ rồi mới đổi; trong lúc chuyển, nhóm đó chỉ xem."
                            </p>
                            <div class="hidden min-[1240px]:block overflow-x-auto">
                                <table class="w-full border-collapse" data-testid="bang-nhom">
                                    <thead>
                                        <tr>
                                            <th class=TH>"Ứng dụng"</th>
                                            <th class=TH>"Nhóm dữ liệu"</th>
                                            <th class=TH>"Dung lượng"</th>
                                            <th class=TH>"Database"</th>
                                            <th class=TH>"Chuyển dữ liệu"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{rows}</tbody>
                                </table>
                            </div>
                            <div class="flex flex-col gap-2 min-[1240px]:hidden">{cards}</div>
                        }
                        .into_any()
                    }
                    Err(_) => view! { <ErrorNotice title="Không tải được danh sách nhóm dữ liệu." message=LOAD_ERROR_TEXT.to_string() /> }.into_any(),
                }
            })}
        </Transition>
    }
}
