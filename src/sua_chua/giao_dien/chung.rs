//! Hằng class, hàm nhỏ và `run_action` dùng chung cho các thẻ/cửa sổ của trang `/sua-chua`.

use leptos::prelude::*;
use std::future::Future;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::components::toast::Toasts;

const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

/// Thông báo đúng với loại lỗi: máy chủ đã trả lời (có lý do) khác với không tới được máy chủ.
pub(super) fn fail_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) if !m.trim().is_empty() => m.clone(),
        ServerFnError::Request(_) => NETWORK_ERROR.to_string(),
        other => format!("Máy chủ trả về phản hồi không đọc được ({other}). Tải lại trang rồi thử lại; nếu vẫn lỗi hãy báo quản trị."),
    }
}

pub(super) const PRIMARY_BTN: &str = "h-9 rounded-xl bg-cyan-400 px-4 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const GHOST_BTN: &str = "h-9 rounded-xl border border-white/10 px-4 text-sm text-slate-200 transition hover:bg-white/10 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const DANGER_BTN: &str = "h-9 rounded-xl border border-rose-400/40 px-4 text-sm text-rose-200 transition hover:bg-rose-400/10 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const FIELD: &str = "w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 py-2.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";

pub(super) const READONLY: &str = "rounded-xl border border-white/10 bg-white/5 px-3.5 py-2.5 text-sm text-slate-300";

pub(super) const FOOTER: &str = "sticky -bottom-6 -mx-6 -mb-6 flex flex-wrap items-center justify-end gap-2 border-t border-white/10 bg-slate-900 px-6 py-3";

/// Cuối cửa sổ có nút chính: máy tính nút về bên phải; điện thoại hai nút rộng hết chiều ngang, nút chính (`col-span-2`) rộng gấp đôi.
pub(super) const FOOTER_WIDE: &str = "sticky -bottom-6 -mx-6 -mb-6 grid grid-cols-3 gap-2 border-t border-white/10 bg-slate-900 px-6 py-3 sm:flex sm:items-center sm:justify-end";

pub(super) const LABEL: &str = "mb-1 block text-xs font-medium text-slate-400";

pub(super) const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";

pub(super) fn priority_pill(p: &str) -> &'static str {
    match p {
        "URGENT" => "inline-flex whitespace-nowrap rounded-full bg-rose-400/20 px-2.5 py-0.5 text-xs font-semibold text-rose-200",
        "MONTHLY" => "inline-flex whitespace-nowrap rounded-full bg-blue-400/15 px-2.5 py-0.5 text-xs text-blue-300",
        _ => "inline-flex whitespace-nowrap rounded-full bg-amber-400/15 px-2.5 py-0.5 text-xs text-amber-200",
    }
}

pub(super) fn status_pill(status: &str, confirm: Option<&str>) -> &'static str {
    match (status, confirm) {
        ("OPEN", Some("NEED_INFO")) => "inline-flex whitespace-nowrap rounded-full bg-amber-400/15 px-2.5 py-0.5 text-xs text-amber-200",
        ("OPEN", _) => "inline-flex whitespace-nowrap rounded-full bg-rose-400/15 px-2.5 py-0.5 text-xs text-rose-300",
        ("IN_PROGRESS", _) => "inline-flex whitespace-nowrap rounded-full bg-emerald-400/15 px-2.5 py-0.5 text-xs text-emerald-300",
        ("PENDING_APPROVAL", _) => "inline-flex whitespace-nowrap rounded-full bg-amber-400/15 px-2.5 py-0.5 text-xs text-amber-200",
        ("MONITORING", _) => "inline-flex whitespace-nowrap rounded-full bg-cyan-400/15 px-2.5 py-0.5 text-xs text-cyan-200",
        ("WAITING_PARTS" | "WAITING_VENDOR" | "PROPOSE_SCRAP", _) => "inline-flex whitespace-nowrap rounded-full bg-violet-400/15 px-2.5 py-0.5 text-xs text-violet-300",
        _ => "inline-flex whitespace-nowrap rounded-full bg-slate-400/15 px-2.5 py-0.5 text-xs text-slate-300",
    }
}

pub(super) fn age_border(level: u8) -> &'static str {
    match level {
        2 => "border-l-4 border-l-rose-400",
        1 => "border-l-4 border-l-amber-400",
        _ => "",
    }
}

/// Nhãn cạnh hạng mục trên thẻ: "Quá hạn" / "Sắp quá hạn".
pub(super) fn age_label(level: u8) -> Option<(&'static str, &'static str)> {
    match level {
        2 => Some(("Quá hạn", "text-xs font-semibold text-rose-300")),
        1 => Some(("Sắp quá hạn", "text-xs font-semibold text-amber-300")),
        _ => None,
    }
}

pub(super) fn dash(s: &str) -> String {
    if s.trim().is_empty() { "—".to_string() } else { s.to_string() }
}

/// Chạy một thao tác máy chủ, hiện thông báo và làm mới. Trả về true khi thành công (qua `on_ok`).
// `on_ok` có thể đóng cửa sổ chứa `busy`: nút trong cửa sổ đọc `busy` bằng `try_get` để không panic sau khi cửa sổ đã gỡ
pub(super) fn run_action<F>(toasts: Toasts, busy: RwSignal<bool>, fut: F, on_ok: Callback<()>)
where
    F: Future<Output = Result<Outcome, ServerFnError>> + 'static,
{
    busy.set(true);
    spawn_local(async move {
        match fut.await {
            Ok(o) => {
                toasts.push(o.ok, o.message.clone());
                // Thất bại do người khác vừa nhận/xong: vẫn làm mới để thấy tình trạng mới nhất
                on_ok.run(());
            }
            Err(e) => toasts.push(false, fail_text(&e)),
        }
        let _ = busy.try_set(false);
    });
}

/// Dòng đầu các cửa sổ mở từ thẻ: mã · đối tượng · vị trí.
#[component]
pub(super) fn DongPhieu(item: RepairItem) -> impl IntoView {
    let place = if item.location.is_empty() { String::new() } else { format!(" · {}", item.location) };
    view! { <p class="text-sm text-slate-200"><span class="font-mono text-xs text-slate-400">{item.code}</span>" · "<b>{item.target}</b>{place}</p> }
}

/// Dòng phản hồi (khung màu) trên thẻ phiếu và đầu cửa sổ Thêm vật tư / Cập nhật nhà thầu / Trả lại.
#[component]
pub(super) fn PhanHoi(reply: Reply) -> impl IntoView {
    view! {
        <div class="mt-2 rounded-xl border border-amber-400/30 bg-amber-400/10 px-3 py-2 text-sm text-amber-100">
            <p class="text-xs text-amber-300">{reply.head}</p>
            <p class="whitespace-pre-wrap break-words">{reply.text}</p>
        </div>
    }
}
