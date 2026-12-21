//! "Chi tiết lỗi" của một nguồn (TASK-182): lỗi cả nguồn (thiếu cột...) và bảng lỗi từng dòng của lần đồng bộ gần nhất.
//! Chỉ được dựng SAU khi người dùng bấm nhãn: Resource `sheet_source_issues` nằm trong thân component này, nên
//! lúc tải trang (SSR và hydrate) không có gì ở đây.

use leptos::prelude::*;
use crate::api::sheet_sources::{sheet_source_issues, test_sheet_source, HeaderReport, RunIssues, SheetSourceItem, SourceIssues, StoredIssue};
use super::chung::{cell_column, sheet_url, tab_of, NETWORK_ERROR, SMALL_BTN_CLASS};

const LINK_CLASS: &str = "text-xs text-cyan-300 transition hover:text-cyan-200";

/// Lượt nào tạo ra lỗi cả nguồn đang hiển thị, và thời điểm của nó.
fn run_label(kind: &str, run: &RunIssues) -> String {
    let what = if kind == "check" {
        "Kiểm tra kết nối"
    } else if run.auto {
        "Đồng bộ tự động"
    } else {
        "Đồng bộ bấm tay"
    };
    if run.run_at.is_empty() { what.to_string() } else { format!("{what} {}", run.run_at) }
}

fn title_of<'a>(header: &'a Option<HeaderReport>, letter: &str) -> &'a str {
    header
        .as_ref()
        .and_then(|h| h.read.iter().find(|(l, _)| l == letter))
        .map(|(_, t)| t.as_str())
        .unwrap_or("")
}

#[component]
pub(super) fn ChiTietLoi(item: SheetSourceItem, on_changed: Callback<()>, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<crate::components::toast::Toasts>();
    let id = item.id.clone();
    let data = Resource::new(|| (), move |_| {
        let id = id.clone();
        async move { sheet_source_issues(id).await }
    });
    let id_for_test = item.id.clone();
    let recheck = Action::new(move |_: &()| {
        let id = id_for_test.clone();
        async move { test_sheet_source(Some(id), None).await }
    });
    Effect::new(move |_| match recheck.value().get() {
        Some(Ok(r)) => {
            // The list refresh rebuilds this panel, which loads the new problems once (no separate refetch).
            toasts.push(r.ok, r.message.clone());
            on_changed.run(());
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });
    let item_for_body = item.clone();

    view! {
        <div class="mt-3 rounded-xl border border-rose-400/30 bg-rose-400/5 p-4 text-xs text-slate-200" data-testid="chi-tiet-loi">
            <Suspense fallback=|| ()>
                {move || {
                    let item = item_for_body.clone();
                    data.get().map(|res| match res {
                        Ok(d) => body(item, d).into_any(),
                        Err(_) => view! { <p class="text-rose-200">{NETWORK_ERROR}</p> }.into_any(),
                    })
                }}
            </Suspense>
            <div class="mt-3 flex flex-wrap items-center gap-3 border-t border-white/10 pt-3">
                <button
                    type="button"
                    class=SMALL_BTN_CLASS
                    disabled=move || recheck.pending().get()
                    on:click=move |_| { recheck.dispatch(()); }
                >
                    {move || if recheck.pending().get() { "Đang kiểm tra..." } else { "Kiểm tra lại" }}
                </button>
                <button type="button" class=LINK_CLASS on:click=move |_| on_close.run(())>"Thu gọn ▴"</button>
            </div>
        </div>
    }
}

fn body(item: SheetSourceItem, d: SourceIssues) -> impl IntoView {
    let open_sheet = sheet_url(&item.sheet_id, d.sheet_gid, "");
    let missing: Vec<String> = d.header.as_ref().map(|h| h.missing_required.clone()).unwrap_or_default();
    let whole_sync = d.sync.issues.iter().any(|i| i.row_no == 0 && i.level == "ERROR");
    let whole_check = d.check.issues.iter().any(|i| i.row_no == 0 && i.level == "ERROR");
    let source_level = (!missing.is_empty() || whole_sync || whole_check).then(|| source_level_block(&item, &d, &missing));
    let rows: Vec<StoredIssue> = d.sync.issues.iter().filter(|i| i.row_no > 0).cloned().collect();
    let row_level = (!rows.is_empty()).then(|| row_level_block(&item, &d, rows));
    let nothing = source_level.is_none() && row_level.is_none();
    view! {
        {source_level}
        {row_level}
        {nothing.then(|| view! { <p class="text-slate-400">"Chưa có lỗi nào được lưu cho nguồn này."</p> })}
        <p class="mt-3"><a class=LINK_CLASS href=open_sheet target="_blank" rel="noopener noreferrer">"Mở sheet ↗"</a></p>
    }
}

fn source_level_block(item: &SheetSourceItem, d: &SourceIssues, missing: &[String]) -> impl IntoView {
    // The run that produced the whole-source problem: the one that built the header report if columns are missing,
    // else the first run that stored a whole-source error.
    let has_whole = |r: &RunIssues| r.issues.iter().any(|i| i.row_no == 0 && i.level == "ERROR");
    let (kind, run) = match d.header_run.as_str() {
        "check" if !missing.is_empty() || has_whole(&d.check) => ("check", &d.check),
        "sync" if !missing.is_empty() || has_whole(&d.sync) => ("sync", &d.sync),
        _ if has_whole(&d.sync) => ("sync", &d.sync),
        _ => ("check", &d.check),
    };
    let mut when = run_label(kind, run);
    if kind == "sync" && d.fail_streak >= 2 && !d.fail_since.is_empty() {
        when.push_str(&format!(" · lặp lại {} lần liên tiếp từ {}", d.fail_streak, d.fail_since));
    }
    let whole = run.issues.iter().find(|i| i.row_no == 0 && i.level == "ERROR");
    let cause = if missing.is_empty() {
        whole.map(|i| i.message.clone()).unwrap_or_default()
    } else {
        let place = item.sheet_range.clone();
        format!(
            "Ứng dụng tìm cột theo tên tiêu đề ở hàng {} của vùng {place}. Không thấy tiêu đề nào tên {}.",
            item.header_row,
            missing.join(", ")
        )
    };
    let effect = if kind == "sync" {
        "Lần đồng bộ này không lưu dòng nào. Dữ liệu đã có trong ứng dụng giữ nguyên."
    } else {
        "Lần kiểm tra này chỉ đọc thử, không thay đổi dữ liệu trong ứng dụng."
    };
    let near: Vec<(String, String, String)> = d.header.as_ref().map(|h| h.near.clone()).unwrap_or_default();
    let chips = d.header.as_ref().map(|h| {
        let chips = h
            .read
            .iter()
            .map(|(letter, title)| {
                let bad = near.iter().any(|(_, l, _)| l == letter);
                let class = if bad {
                    "rounded-md bg-rose-400/20 px-2 py-1 text-rose-200 ring-1 ring-rose-400/40"
                } else {
                    "rounded-md bg-white/5 px-2 py-1 text-slate-200"
                };
                view! { <span class=class data-bad=bad.to_string()><b class="mr-1 text-cyan-300">{letter.clone()}</b>"· "{title.clone()}</span> }
            })
            .collect_view();
        view! {
            <div class="mt-3">
                <p class="mb-1.5 font-semibold text-slate-300">"Tiêu đề đang đọc được"</p>
                <div class="flex flex-wrap gap-1.5">{chips}</div>
            </div>
        }
    });
    let steps = if missing.is_empty() {
        let hint = whole.map(|i| i.hint.clone()).unwrap_or_default();
        view! { <p class="mt-3"><span class="font-semibold text-slate-300">"Cách xử lý: "</span>{hint}</p> }.into_any()
    } else {
        let tab = tab_of(&item.sheet_range);
        let where_ = if tab.is_empty() { "tab đầu tiên".to_string() } else { format!("tab {tab}") };
        let near_lines = missing
            .iter()
            .map(|m| match near.iter().find(|(x, _, _)| x == m) {
                Some((_, l, t)) => format!("Cột {l} đang có tiêu đề {t}, gần giống cột bắt buộc {m}."),
                None => format!("Chưa thấy cột nào giống cột bắt buộc {m}."),
            })
            .collect::<Vec<_>>();
        let fixes = missing
            .iter()
            .map(|m| match near.iter().find(|(x, _, _)| x == m) {
                Some((_, l, _)) => format!("Đổi tiêu đề cột {l} thành {m}."),
                None => format!("Thêm cột {m} vào hàng tiêu đề."),
            })
            .collect::<Vec<_>>();
        view! {
            <div class="mt-3">
                <p class="mb-1.5 font-semibold text-slate-300">"Cách xử lý"</p>
                <ol class="list-decimal space-y-1.5 pl-5">
                    <li>
                        <b>{format!("Mở sheet, xem hàng {} của {where_}", item.header_row)}</b>
                        {near_lines.into_iter().map(|l| view! { <p class="text-slate-400">{l}</p> }).collect_view()}
                    </li>
                    <li>
                        <b>"Sửa tiêu đề cho đúng"</b>
                        {fixes.into_iter().map(|l| view! { <p class="text-slate-400">{l}</p> }).collect_view()}
                        <p class="text-slate-400">"Nếu tiêu đề thật nằm ở hàng khác, bấm ⋯ → Sửa và đổi Hàng tiêu đề."</p>
                    </li>
                    <li>
                        <b>"Kiểm tra lại rồi đồng bộ"</b>
                        <p class="text-slate-400">"Bấm Kiểm tra lại. Nhãn chuyển xanh thì bấm Kiểm tra dữ liệu rồi Đồng bộ app."</p>
                    </li>
                </ol>
            </div>
        }
        .into_any()
    };
    view! {
        <div data-testid="loi-ca-nguon">
            <dl class="space-y-1.5">
                <div><dt class="inline font-semibold text-slate-300">"Lần xảy ra: "</dt><dd class="inline" data-testid="lan-xay-ra">{when}</dd></div>
                <div><dt class="inline font-semibold text-slate-300">"Nguyên nhân: "</dt><dd class="inline">{cause}</dd></div>
                <div><dt class="inline font-semibold text-slate-300">"Ảnh hưởng: "</dt><dd class="inline">{effect}</dd></div>
            </dl>
            {chips}
            {steps}
        </div>
    }
}

fn row_level_block(item: &SheetSourceItem, d: &SourceIssues, rows: Vec<StoredIssue>) -> impl IntoView {
    let errors = rows.iter().filter(|i| i.level == "ERROR").count();
    let warns = rows.len() - errors;
    let mut parts = Vec::new();
    if errors > 0 {
        parts.push(format!("{errors} dòng lỗi"));
    }
    if warns > 0 {
        parts.push(format!("{warns} cảnh báo"));
    }
    let head = format!("⚠ {} · lần đồng bộ {}", parts.join(", "), d.sync.run_at);
    // The server keeps at most 200 row problems per run and adds a marker row (row_no < 0) only when there were more.
    let capped = d.sync.issues.iter().any(|i| i.row_no < 0);
    let impact = (errors > 0).then(|| format!("{errors} dòng lỗi không được lưu; các dòng khác lưu bình thường."));
    let sheet_id = item.sheet_id.clone();
    let gid = d.sheet_gid;
    let body = rows
        .into_iter()
        .map(|i| {
            let letter = cell_column(&i.cell);
            let col = title_of(&d.header, &letter);
            let place = match (i.cell.is_empty(), col.is_empty()) {
                (true, _) => "—".to_string(),
                (false, true) => i.cell.clone(),
                (false, false) => format!("{} · {col}", i.cell),
            };
            let (level, class) = if i.level == "ERROR" { ("Lỗi", "text-ui-danger") } else { ("Cảnh báo", "text-amber-300") };
            let content = if i.content.is_empty() { "(trống)".to_string() } else { i.content.clone() };
            let link = sheet_url(&sheet_id, gid, &i.cell);
            view! {
                <tr class="border-t border-white/5 align-top" data-testid="dong-loi">
                    <td class=format!("whitespace-nowrap px-2 py-1.5 font-medium {class}")>{level}</td>
                    <td class="whitespace-nowrap px-2 py-1.5">{i.row_no}</td>
                    <td class="whitespace-nowrap px-2 py-1.5 font-mono">{place}</td>
                    <td class="px-2 py-1.5 text-slate-300">{content}</td>
                    <td class="px-2 py-1.5">{i.message.clone()}</td>
                    <td class="px-2 py-1.5 text-slate-300">{i.hint.clone()}</td>
                    <td class="whitespace-nowrap px-2 py-1.5">
                        <a class=LINK_CLASS href=link target="_blank" rel="noopener noreferrer">"Mở ô ↗"</a>
                    </td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="mt-4" data-testid="loi-tung-dong">
            <p class="mb-1.5 font-semibold text-slate-300">{head}</p>
            {impact.map(|t| view! { <p class="mb-1.5 text-slate-400">{t}</p> })}
            {capped.then(|| view! { <p class="mb-1.5 text-amber-300" data-testid="loi-bi-cat">"Hiển thị 200 dòng đầu; sheet còn lỗi khác chưa hiện. Sửa các lỗi này rồi đồng bộ lại để thấy phần còn lại."</p> })}
            <div class="overflow-x-auto rounded-xl border border-white/10">
                <table class="min-w-full text-left">
                    <thead class="text-slate-400">
                        <tr>
                            <th class="px-2 py-1.5">"Mức"</th><th class="px-2 py-1.5">"Dòng"</th><th class="px-2 py-1.5">"Ô · cột"</th>
                            <th class="px-2 py-1.5">"Nội dung đọc được"</th><th class="px-2 py-1.5">"Lỗi"</th>
                            <th class="px-2 py-1.5">"Cách sửa"</th><th class="px-2 py-1.5"></th>
                        </tr>
                    </thead>
                    <tbody>{body}</tbody>
                </table>
            </div>
        </div>
    }
}
