//! Cài đặt → Nguồn dữ liệu → Mail (ADMIN): quét hộp thư thủ công, đọc PDF phiếu và lưu vào cơ sở dữ liệu.
//! Dùng hàm server `scan_mail` / `refresh_mail`; quyền vẫn do server kiểm (chỉ ADMIN).

use leptos::form::ActionForm;
use leptos::prelude::*;

use crate::components::ui::DateInput;

use super::api::{match_overview, RefreshMail, ScanMail, ScanReport};

const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const SUBMIT_CLASS: &str = "h-11 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const SECONDARY_CLASS: &str = "h-11 rounded-xl border border-white/10 px-5 text-sm text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";

fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        other => other.to_string(),
    }
}

/// Báo cáo sau khi quét: số liệu và các dòng thông báo; hoặc lỗi.
fn report_view(r: Result<ScanReport, ServerFnError>) -> AnyView {
    match r {
        Ok(rep) => view! {
            <div class="mt-4 rounded-xl border border-white/10 bg-slate-900/70 p-4 text-sm text-slate-200" role="status">
                <p>
                    {format!(
                        "Mail tìm thấy: {} · PDF đã đọc: {} · Thêm mới: {} · Ghi đè: {} · Bỏ qua (phiếu cũ hơn): {}",
                        rep.mails_found, rep.pdfs_read, rep.inserted, rep.updated, rep.skipped_older,
                    )}
                </p>
                <ul class="mt-2 list-disc space-y-1 pl-5 text-xs text-slate-400">
                    {rep.messages.iter().map(|m| view! { <li>{m.clone()}</li> }).collect_view()}
                </ul>
            </div>
        }
        .into_any(),
        Err(e) => view! { <p class=format!("mt-4 {ERROR_CLASS}") role="alert">{err_text(&e)}</p> }.into_any(),
    }
}

#[component]
pub fn MailScanPanel() -> impl IntoView {
    let scan = ServerAction::<ScanMail>::new();
    let refresh = ServerAction::<RefreshMail>::new();
    let busy = Signal::derive(move || scan.pending().get() || refresh.pending().get());
    let since = RwSignal::new(String::new());
    // Ngày gõ sai thì khóa nút: để trống nghĩa là "quét mail mới", không được hiểu nhầm
    let since_bad = RwSignal::new(false);
    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <h3 class="text-sm font-semibold text-white">"Mail lịch tiệc (WP.VVK)"</h3>
            <p class="mb-4 mt-1 text-sm text-slate-400">
                "Lấy mail có tiêu đề [beo.np.vvk], đọc PDF WP.VVK và lưu vào cơ sở dữ liệu. "
                "Để trống ngày để chỉ lấy mail mới từ lần quét trước."
            </p>
            <div class="flex flex-wrap items-end gap-3">
                <ActionForm action=scan attr:class="flex flex-wrap items-end gap-3">
                    <div>
                        <label class=LABEL_CLASS for="mail-since">"Quét lại từ ngày (tùy chọn)"</label>
                        <DateInput value=since invalid=since_bad id="mail-since" name="since" />
                    </div>
                    <button type="submit" class=SUBMIT_CLASS disabled=move || busy.get() || since_bad.get()>
                        {move || if scan.pending().get() { "Đang quét…" } else { "Quét ngay" }}
                    </button>
                </ActionForm>
                <ActionForm action=refresh>
                    <button
                        type="submit"
                        class=SECONDARY_CLASS
                        title="Chỉ lấy mail mới trong 3 ngày gần đây"
                        disabled=move || busy.get()
                    >
                        {move || if refresh.pending().get() { "Đang quét…" } else { "Quét mail mới (3 ngày gần đây)" }}
                    </button>
                </ActionForm>
            </div>
            {move || scan.value().get().map(report_view)}
            {move || refresh.value().get().map(report_view)}
        </div>
    }
}

/// Thẻ "GHÉP BANQUET ↔ PHIẾU BEO": ngưỡng ghép và danh sách tiệc của tháng hiện tại chưa có phiếu (chỉ xem).
#[component]
pub fn MatchPanel() -> impl IntoView {
    let data = Resource::new(|| (), |_| match_overview(None, None));
    view! {
        <div class="mt-4 rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <h3 class="text-sm font-semibold text-white">"Ghép Banquet ↔ phiếu BEO"</h3>
            <p class="mb-3 mt-1 text-sm text-slate-400">
                "Tiệc trong Google Sheet tự ghép với phiếu BEO cùng ngày khi điểm khớp trên 80% "
                "(giờ 20 + sảnh 30 + tên 50). Tên trong phiếu BEO là tên chính thức. "
                "Muốn xem điểm hoặc ghép tay, mở Lịch tháng và bấm chip “khớp %” của tiệc."
            </p>
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || {
                    data.get().map(|r| match r {
                        Ok(m) => {
                            let missing = m.unmatched.len();
                            let head = format!(
                                "Tháng {}/{}: {} / {} tiệc chưa có phiếu BEO",
                                m.month, m.year, missing, m.total
                            );
                            let rows = m
                                .unmatched
                                .iter()
                                .map(|p| {
                                    view! {
                                        <li class="py-1 text-sm text-slate-300">
                                            <span class="text-slate-400">
                                                {format!("{:02}/{:02} · {} · {} · ", p.day, m.month, p.time_text, p.hall_label)}
                                            </span>
                                            {p.name.clone()}
                                        </li>
                                    }
                                })
                                .collect_view();
                            view! {
                                <p class="text-sm font-semibold text-slate-200">{head}</p>
                                <ul class="mt-2 divide-y divide-white/5">{rows}</ul>
                            }
                                .into_any()
                        }
                        Err(e) => {
                            view! { <p class="text-sm text-rose-300">{e.to_string()}</p> }.into_any()
                        }
                    })
                }}
            </Transition>
        </div>
    }
}
