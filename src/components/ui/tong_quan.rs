//! Khung chung của trang Tổng quan ba ứng dụng (MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ): tiêu đề + ô chọn kỳ, hàng ô số,
//! danh sách 5 dòng có ghi tổng số thật. Mỗi ứng dụng tự lấy số và ráp các khối này.

use leptos::prelude::*;
use leptos_router::components::A;
use serde::{Deserialize, Serialize};

use super::day::Day;
use super::{errors_visible, LoadError, PeriodSelect, SectionCard};
use crate::components::format::fmt_int;
use crate::state::UserContext;

/// Số dòng hiện trước khi bấm "Xem cả N".
pub const SHOWN: usize = 5;
/// Số dòng tối đa máy chủ gửi cho một danh sách (bấm "Xem cả N" thì hiện hết các dòng này).
pub const ROWS_MAX: i64 = 300;

/// Một dòng: chữ của từng cột, màu nhãn, link (mở khi bấm cột chính).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OverviewRow {
    pub cells: Vec<String>,
    pub tone: Tone,
    pub href: Option<String>,
}

/// Một việc của ô "Cần xử lý hôm nay" ở Trang chủ, do từng ứng dụng tính.
#[derive(Clone, Debug, PartialEq)]
pub struct TodoItem {
    /// Hạn để sắp xếp: "yyyy-mm-dd" hoặc "yyyy-mm-dd hh:mm"
    pub at: String,
    pub work: String,
    /// Hạn để hiện: "Hôm nay", "12/12"
    pub due: String,
    pub status: String,
    pub tone: Tone,
    pub href: Option<String>,
}

/// "Hôm nay", "dd/mm" (năm nay) hoặc "dd/mm/yyyy".
pub fn due_label(day: Day, today: Day) -> String {
    if day == today {
        "Hôm nay".to_string()
    } else if day.year == today.year {
        format!("{:02}/{:02}", day.day, day.month)
    } else {
        day.dmy()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tone {
    #[default]
    Plain,
    Ok,
    Warn,
    Late,
}

impl Tone {
    fn class(self) -> &'static str {
        match self {
            Tone::Plain => "bg-ui-due-bg text-ui-ink-3",
            Tone::Ok => "bg-ui-beo-bg text-ui-beo-ink",
            Tone::Warn => "bg-ui-warn-bg text-ui-warn-ink",
            Tone::Late => "bg-ui-late-bg text-ui-late-ink",
        }
    }
}

/// Khung trang: giữ số cũ khi đổi kỳ, báo không có quyền, báo lỗi (chỉ Admin thấy nội dung lỗi).
/// `data` phải tạo ở thân trang (quy tắc hydrate, TASK-157).
pub fn overview_page<T>(app: &'static str, data: Resource<Result<Option<T>, ServerFnError>>, body: fn(T) -> AnyView) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
{
    let user = expect_context::<UserContext>();
    view! {
        <div class=format!("tong-quan-rong mau-{app} flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-5 md:px-0 md:pt-3.5")>
            <header class="flex flex-col gap-2.5 md:flex-row md:flex-wrap md:items-center md:justify-between md:gap-3">
                <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Tổng quan"</h1>
                <crate::components::mua::LoiChuc />
                <PeriodSelect app=app />
            </header>
            <Transition fallback=|| view! { <Skeleton /> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(Some(d)) => body(d),
                        Ok(None) => view! { <p class="text-sm text-ui-muted">"Bạn không có quyền xem trang này."</p> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được số liệu." message=crate::components::ui::err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
        </div>
    }
}

#[component]
fn Skeleton() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 md:gap-5" aria-busy="true">
            <StatGrid>{(0..4).map(|_| view! { <div class="h-[4.625rem] rounded-xl bg-ui-line-soft md:h-[5.5rem]"></div> }).collect_view()}</StatGrid>
            <BlockGrid>{(0..2).map(|_| view! { <div class="h-[16.25rem] rounded-xl border border-ui-line bg-ui-surface"></div> }).collect_view()}</BlockGrid>
        </div>
    }
}

/// Hàng ô số: điện thoại 2 cột, ô lẻ cuối cùng rộng cả hàng.
#[component]
pub fn StatGrid(children: Children) -> impl IntoView {
    view! { <div class="grid grid-cols-2 gap-2 max-md:[&>*:last-child:nth-child(odd)]:col-span-2 md:flex md:flex-wrap md:[&>*]:flex-[1_1_11.25rem] md:gap-3">{children()}</div> }
}

/// Lưới các khối: máy tính 2 cột, điện thoại 1 cột.
#[component]
pub fn BlockGrid(children: Children) -> impl IntoView {
    view! { <div class="grid grid-cols-1 gap-3 md:grid-cols-[repeat(auto-fit,minmax(max(min(100%,27.5rem),calc(50%_-_0.5rem)),1fr))] md:items-start md:gap-4">{children()}</div> }
}

/// Danh sách: bảng trên máy tính, danh sách trên điện thoại. Góc phải tiêu đề luôn ghi tổng số thật ("10 phiếu"); quá 5 dòng thì
/// có nút "Xem cả 10 phiếu ›" (người dùng chốt 23/12/2026). `main` = cột nội dung chính, `chip` = cột hiện dạng nhãn.
#[component]
pub fn OverviewList(
    title: &'static str,
    /// Đơn vị đếm: "phiếu", "tiệc", "hồ sơ"
    noun: &'static str,
    /// Tổng số thật (có thể lớn hơn số dòng gửi về)
    total: i64,
    /// Ghi thêm sau tổng số, ví dụ "Tháng 12/2026"
    #[prop(optional, into)] note: String,
    /// (tên cột, lớp độ rộng)
    heads: &'static [(&'static str, &'static str)],
    main: usize,
    chip: usize,
    rows: Vec<OverviewRow>,
    #[prop(optional)] link: Option<(&'static str, &'static str)>,
    /// Số dòng hiện trước khi bấm "Xem cả N"
    #[prop(default = SHOWN)] shown: usize,
    /// Nút ở góc phải tiêu đề
    #[prop(optional_no_strip)] action: Option<AnyView>,
) -> impl IntoView {
    let expanded = RwSignal::new(false);
    let count = format!("{} {noun}", fmt_int(total));
    let scope = if note.is_empty() { count.clone() } else { format!("{count} · {note}") };
    let sent = rows.len() as i64;
    let rows = StoredValue::new(rows);
    let visible = move || rows.with_value(|r| r.iter().take(if expanded.get() { usize::MAX } else { shown }).cloned().collect::<Vec<_>>());
    let table = move || {
        let list = visible();
        let last = list.len().saturating_sub(1);
        list.into_iter()
            .enumerate()
            .map(|(i, r)| {
                let border = if i == last { "" } else { "border-b border-ui-line-soft" };
                let tone = r.tone.class();
                let cells = r
                    .cells
                    .into_iter()
                    .enumerate()
                    .map(|(c, text)| {
                        let wrap = if c != main && keep_on_one_line(&text, c == chip) { "whitespace-nowrap" } else { "[overflow-wrap:anywhere]" };
                        let inner = if c == chip {
                            view! { <span class=format!("inline-block rounded-full px-2 py-[3px] text-xs {tone}")>{text}</span> }.into_any()
                        } else {
                            main_text(c == main, text, r.href.clone())
                        };
                        view! { <td class=format!("px-2.5 py-[0.6875rem] {wrap} {border}")>{inner}</td> }
                    })
                    .collect_view();
                view! { <tr>{cells}</tr> }
            })
            .collect_view()
    };
    let phone = move || {
        visible()
            .into_iter()
            .map(|r| {
                let meta = r.cells.iter().enumerate().filter(|(c, t)| *c != main && *c != chip && !t.is_empty()).map(|(_, t)| t.clone()).collect::<Vec<_>>().join(" · ");
                let tag = r.cells.get(chip).cloned().unwrap_or_default();
                let text = r.cells.get(main).cloned().unwrap_or_default();
                view! {
                    <li class="flex flex-col gap-1 border-t border-ui-line-soft px-4 py-3">
                        <div class="flex items-center justify-between gap-2 text-xs text-ui-muted">
                            <span class="min-w-0">{meta}</span>
                            <span class=format!("shrink-0 rounded-full px-2 py-0.5 {}", r.tone.class())>{tag}</span>
                        </div>
                        <div class="text-sm [overflow-wrap:anywhere]">{main_text(true, text, r.href)}</div>
                    </li>
                }
            })
            .collect_view()
    };
    let more = (total > shown as i64).then(|| {
        let label = format!("Xem cả {count} ›");
        view! {
            <button
                type="button"
                class="min-h-11 cursor-pointer border-0 bg-transparent px-4 text-left text-sm font-semibold text-ui-accent md:min-h-7 md:px-5 md:pb-4"
                on:click=move |_| expanded.update(|e| *e = !*e)
            >
                {move || if expanded.get() { "Thu gọn".to_string() } else { label.clone() }}
            </button>
        }
    });
    let link = link.map(|(label, href)| {
        view! { <A href=href attr:class="ml-auto flex min-h-11 items-center px-4 text-sm font-semibold text-ui-accent no-underline md:min-h-7 md:px-5 md:pb-4">{label}</A> }
    });
    view! {
        <SectionCard title=title scope=scope action=action.unwrap_or_else(|| ().into_any())>
            {(sent > 0).then(|| view! {
                <div class="hidden overflow-x-auto px-1.5 pb-1.5 md:block">
                    <table class="w-full min-w-[28.75rem] border-collapse text-sm">
                        <thead>
                            <tr class="text-left text-xs font-semibold text-ui-muted">
                                {heads.iter().map(|(h, w)| view! { <th class=format!("border-b border-ui-line-soft px-2.5 py-[0.6875rem] font-semibold {w}")>{*h}</th> }).collect_view()}
                            </tr>
                        </thead>
                        <tbody>{table}</tbody>
                    </table>
                </div>
                <ul class="m-0 list-none p-0 md:hidden">{phone}</ul>
            })}
            {move || (expanded.get() && total > sent).then(|| view! { <p class="m-0 px-4 pb-2 text-sm text-ui-muted md:px-5">{format!("Còn {} {noun} khác", fmt_int(total - sent))}</p> })}
            <div class="flex flex-wrap border-t border-ui-line-soft empty:hidden md:border-t-0">{more}{link}</div>
        </SectionCard>
    }
}

/// Mã, giờ, ngày và nhãn ngắn không bẻ xuống dòng giữa chừng.
fn keep_on_one_line(text: &str, chip: bool) -> bool {
    let n = text.chars().count();
    n <= 9 || (n <= 18 && (chip || !text.contains(' ')))
}

fn main_text(main: bool, text: String, href: Option<String>) -> AnyView {
    match href {
        Some(h) if main => view! { <A href=h attr:class="font-semibold text-ui-accent no-underline hover:underline">{text}</A> }.into_any(),
        _ => text.into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::keep_on_one_line;

    #[test]
    fn ma_gio_ngay_khong_be_dong() {
        for t in ["SC-2026-000014", "06:56", "28/11/2026", "T5 11:00"] {
            assert!(keep_on_one_line(t, false), "{t}");
        }
        assert!(keep_on_one_line("Quá hạn 25 ngày", true));
        assert!(!keep_on_one_line("Quản trị Kỹ thuật", false));
        assert!(!keep_on_one_line("Chờ duyệt · Thay thiết bị mới", true));
    }
}
