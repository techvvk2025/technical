//! Section D of the Cài đặt tab "Cài đặt database cho dữ liệu": every data group with its app, name (✎), tables,
//! size and database (mockup `NguonDuLieu_CaiDatKhoa_Database`, part D). The list of groups is `GROUPS` in
//! src/api/databases.rs. "Chuyển dữ liệu" (phase 4) opens `chuyen.rs`; a group that cannot move shows why
//! (`move_block`); a moved group keeps its old copy until "Đã kiểm tra, xóa bản cũ" (`xoa_ban_cu.rs`).

mod buoc;
mod chuyen;
mod dang_chuyen;
mod doi_ten;
mod xoa_ban_cu;

pub(super) use self::chuyen::ChuyenDuLieu;
pub(super) use self::dang_chuyen::{ChuyenLoi, DangChuyen};
pub(super) use self::doi_ten::DoiTenNhom;
pub(super) use self::xoa_ban_cu::XoaBanCu;

use leptos::prelude::*;

use crate::api::databases::{count_text, size_text, DataGroupItem};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use super::chung::{Loaded, SMALL_BTN};

/// The group list of section D (created in `DataSourcesPanel`, next to `KeysCtx`). `rev` += 1 reloads it.
#[derive(Clone, Copy)]
pub(in crate::components::settings::nguon_du_lieu) struct GroupsCtx {
    pub list: Loaded<Vec<DataGroupItem>>,
    pub rev: RwSignal<u32>,
}

const TH: &str = "whitespace-nowrap border-b border-ui-line p-2 text-left text-xs font-semibold text-ui-muted";
const TD: &str = "border-b border-ui-line-soft p-2 align-middle text-[0.8125rem]";
const LOAD_ERROR_TEXT: &str = "Máy chủ chưa trả được dữ liệu. Tải lại trang hoặc thử lại sau ít phút.";
const TABLES: &str = "mt-0.5 break-all font-mono text-[0.6875rem] text-ui-muted";
const EDIT_BTN: &str = "inline-flex h-6 w-6 items-center justify-center rounded-md border border-ui-line-strong bg-ui-surface p-0 text-xs text-ui-ink transition hover:bg-ui-chip-soft";

fn size_view(g: &DataGroupItem) -> String {
    if g.size_unknown {
        return "Chưa đọc được".to_string();
    }
    g.size_bytes.map(size_text).unwrap_or_else(|| "Chưa có dữ liệu".to_string())
}

/// Box opened from a row of section D.
#[derive(Clone)]
pub(super) enum MoveDialog {
    Start(DataGroupItem),
    Progress(DataGroupItem),
    Failed(DataGroupItem),
    DeleteOld(DataGroupItem),
}

fn running(g: &DataGroupItem) -> bool {
    g.transfer.as_ref().is_some_and(|t| t.status == "running")
}

/// Database cell: the database, and under it the old copy waiting for the check.
fn database_view(g: &DataGroupItem) -> AnyView {
    if g.size_bytes.is_none() {
        return view! { <span>"—"</span> }.into_any();
    }
    let old = g.old.as_ref().map(|o| {
        let size = o.size_bytes.map(size_text).unwrap_or_else(|| "chưa đọc được dung lượng".to_string());
        view! { <div class="text-[0.6875rem] text-ui-warn-ink" data-testid="ban-cu">{format!("Bản cũ ở {} · {size} · chờ kiểm tra", o.database_name)}</div> }
    });
    view! { <div><span data-testid="nhom-db">{g.database_name.clone()}</span>{old}</div> }.into_any()
}

/// Last cell: "Luôn ở database chính" for Hệ thống; progress while moving; "Đã kiểm tra, xóa bản cũ" while an old copy
/// is kept; "Chuyển dữ liệu" (greyed with the reason when the group cannot move) and, after a failed move, "Xem lỗi".
fn move_cell(g: &DataGroupItem, card: bool, on_move: Callback<MoveDialog>) -> AnyView {
    if g.is_system {
        return view! { <span class="text-xs text-ui-muted">"Luôn ở database chính"</span> }.into_any();
    }
    let class = if card { format!("{SMALL_BTN} h-10 w-full") } else { SMALL_BTN.to_string() };
    let item = g.clone();
    if let Some(t) = g.transfer.as_ref().filter(|t| t.status == "running") {
        let pct = t.percent();
        return view! {
            <div class="flex flex-col items-start gap-1" data-testid="dang-chuyen-dong">
                <span class="text-xs font-semibold text-ui-accent">{format!("⟳ Đang chuyển sang {} · {pct}%", t.to_name)}</span>
                <div class="h-1.5 w-full min-w-[7.5rem] overflow-hidden rounded-full bg-ui-chip">
                    <div class="h-full rounded-full bg-ui-accent-2" style=format!("width: {pct}%")></div>
                </div>
                <button type="button" class=class on:click=move |_| on_move.run(MoveDialog::Progress(item.clone()))>"Xem tiến độ"</button>
            </div>
        }
        .into_any();
    }
    if g.old.is_some() {
        return view! {
            <button type="button" class=format!("{class} border-[#0f5f63] font-semibold text-ui-accent") data-testid="nut-xoa-ban-cu"
                on:click=move |_| on_move.run(MoveDialog::DeleteOld(item.clone()))>"Đã kiểm tra, xóa bản cũ"</button>
        }
        .into_any();
    }
    if let Some(why) = g.move_block.clone() {
        return view! {
            <div class="flex flex-col items-start gap-0.5">
                <button type="button" class=class disabled=true aria-disabled="true" title=why.clone()>"Chuyển dữ liệu"</button>
                <span class="max-w-[16.25rem] text-[0.6875rem] text-ui-muted" data-testid="ly-do-chan">{why}</span>
            </div>
        }
        .into_any();
    }
    let failed = g.transfer.clone().filter(|t| t.status == "failed").map(|t| {
        let item = g.clone();
        view! {
            <button type="button" class="text-left text-[0.6875rem] text-ui-late-ink underline" data-testid="xem-loi"
                on:click=move |_| on_move.run(MoveDialog::Failed(item.clone()))>
                {format!("✖ Lần chuyển lúc {} không thành công · Xem lỗi", t.started_at)}
            </button>
        }
    });
    view! {
        <div class="flex flex-col items-start gap-0.5">
            <button type="button" class=class data-testid="nut-chuyen" on:click=move |_| on_move.run(MoveDialog::Start(item.clone()))>"Chuyển dữ liệu"</button>
            {failed}
        </div>
    }
    .into_any()
}

/// Line under the group when its structure update (`migrations_nhom/`) failed at startup: the group is read-only.
fn update_error_line(g: &DataGroupItem) -> Option<impl IntoView> {
    let e = g.update_error.clone()?;
    Some(view! {
        <div class="mb-1 flex max-w-[20rem] flex-col text-left text-[0.6875rem] text-ui-late-ink" data-testid="loi-cap-nhat" title=e.text.clone()>
            <span class="font-semibold">{format!("✖ Chưa cập nhật được cấu trúc dữ liệu, nhóm đang chỉ xem · Mã tra cứu {}", e.code)}</span>
            <span class="whitespace-pre-line">{e.text.clone()}</span>
        </div>
    })
}

/// Phần 2: H4 (a) bản sao tra cứu thiết bị chờ cập nhật (C3 a) · B8 (a) dữ liệu lệch · E3 (a) lần tự chạy bị bỏ qua.
fn notice_lines(g: &DataGroupItem) -> impl IntoView {
    let line = |text: String, testid: &'static str| view! {
        <div class="mb-1 max-w-[20rem] text-left text-[0.6875rem] text-ui-warn-ink" data-testid=testid>{format!("⚠ {text}")}</div>
    };
    let mut out = Vec::new();
    if let Some(t) = g.lookup_pending.clone() {
        out.push(line(t, "ban-sao-cho"));
    }
    for t in g.mismatches.iter().cloned() {
        out.push(line(t, "du-lieu-lech"));
    }
    if let Some(t) = g.skipped_job.clone() {
        out.push(line(t, "bo-qua"));
    }
    if let Some(t) = g.update_note.clone() {
        out.push(line(t, "sua-sau-cap-nhat"));
    }
    out.collect_view()
}

/// Banner above section C after a move (mockup `…_ChuyenXong`), while the old copy is kept.
#[component]
pub(super) fn ChuyenXongBanner() -> impl IntoView {
    let list = expect_context::<GroupsCtx>().list;
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                let items = list.await.unwrap_or_default();
                items
                    .into_iter()
                    .filter_map(|g| {
                        let old = g.old.clone()?;
                        let t = g.transfer.clone().filter(|t| t.status == "done")?;
                        Some(view! {
                            <div class="flex items-start gap-2 rounded-[10px] bg-[#e5f2ea] px-3 py-2.5 text-[0.8125rem] text-[#1d5e37]" data-testid="bao-chuyen-xong" data-code=g.code.clone()>
                                <span>
                                    {format!(
                                        "✔ Đã chuyển nhóm {} sang {} lúc {} ({} / {} dòng). {} đã đọc, ghi trên database mới. Bản cũ vẫn giữ ở {} cho đến khi bấm \"Đã kiểm tra, xóa bản cũ\".",
                                        g.name, g.database_name, t.finished_at, count_text(t.rows_done), count_text(t.rows_total), g.app, old.database_name
                                    )}
                                </span>
                            </div>
                        })
                    })
                    .collect_view()
            })}
        </Transition>
    }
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
pub(super) fn NhomDuLieu(on_rename: Callback<DataGroupItem>, on_move: Callback<MoveDialog>) -> impl IntoView {
    let ctx = expect_context::<GroupsCtx>();
    let dbs = expect_context::<super::database::DbCtx>();
    let list = ctx.list;
    // a move runs on the server: while one is running (seen in the last list), read the list again every few seconds
    // (browser only); when it ends, section C is read again too (its chips change)
    let moving = RwSignal::new(false);
    dang_chuyen::every(3000, move || {
        if moving.get_untracked() {
            ctx.rev.update(|n| *n += 1);
        }
    });
    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || Suspend::new(async move {
                match list.await {
                    Ok(items) => {
                        let now = items.iter().any(running);
                        if moving.get_untracked() && !now {
                            dbs.rev.update(|n| *n += 1);
                        }
                        moving.set(now);
                        let rows = items.iter().map(|g| view! {
                            <tr data-testid="nhom-hang" data-code=g.code.clone()>
                                <td class=format!("{TD} whitespace-nowrap")>{g.app.clone()}</td>
                                <td class=TD>{name_view(g, on_rename)}</td>
                                <td class=format!("{TD} whitespace-nowrap")>{size_view(g)}</td>
                                <td class=format!("{TD} whitespace-nowrap")>{database_view(g)}</td>
                                <td class=TD>{update_error_line(g)}{notice_lines(g)}{move_cell(g, false, on_move)}</td>
                            </tr>
                        }).collect_view();
                        let cards = items.iter().map(|g| view! {
                            <article class="the-noi flex flex-col gap-1.5 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5" data-testid="nhom-the" data-code=g.code.clone()>
                                <div class="text-xs text-ui-muted">{g.app.clone()}</div>
                                <div>{name_view(g, on_rename)}</div>
                                <div class="text-[0.8125rem]">
                                    {size_view(g)}
                                    {g.size_bytes.is_some().then(|| format!(" · {}", g.database_name))}
                                    {g.old.as_ref().map(|o| view! {
                                        <div class="text-[0.6875rem] text-ui-warn-ink" data-testid="ban-cu">
                                            {format!("Bản cũ ở {} · {} · chờ kiểm tra", o.database_name, o.size_bytes.map(size_text).unwrap_or_else(|| "chưa đọc được dung lượng".to_string()))}
                                        </div>
                                    })}
                                </div>
                                {update_error_line(g)}
                                {notice_lines(g)}
                                {move_cell(g, true, on_move)}
                            </article>
                        }).collect_view();
                        view! {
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
