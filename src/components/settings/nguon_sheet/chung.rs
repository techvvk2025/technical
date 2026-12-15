//! Hằng class và hàm dùng chung cho tab Nguồn Google Sheet.

pub(super) const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";

pub(super) const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";

pub(super) const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";

pub(super) const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const DANGER_CLASS: &str = "h-10 rounded-xl bg-rose-300 px-5 text-sm font-semibold text-slate-950 transition hover:bg-rose-400 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const SMALL_BTN_CLASS: &str = "h-9 rounded-lg border border-white/10 px-3 text-xs text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

pub(super) fn kind_label(kind: &str) -> &'static str {
    match kind {
        "equipment" => "Danh sách thiết bị",
        "maintenance_log" => "Lịch sử bảo trì",
        "repair_log" => "Sửa chữa",
        "banquet" => "Lịch Banquet",
        _ => "Khác",
    }
}

/// ID dài rút gọn cho dễ nhìn: `1AbCdE…xYz9`. ID chỉ gồm ký tự ASCII (đã kiểm tra ở server).
/// Chu kỳ tự đồng bộ cho người đọc.
pub(super) fn interval_label(m: i32) -> String {
    match m {
        m if m < 60 => format!("Mỗi {m} phút"),
        m if m % 1440 == 0 => format!("Mỗi {} ngày", m / 1440),
        m if m % 60 == 0 => format!("Mỗi {} giờ", m / 60),
        m => format!("Mỗi {m} phút"),
    }
}

/// Các chu kỳ cho chọn (phút), khớp `server::sync_schedule::INTERVAL_CHOICES` (file đó chỉ có trên server).
pub(super) const INTERVAL_CHOICES: [i32; 9] = [5, 15, 30, 60, 180, 360, 720, 1440, 10080];

pub(super) fn short_id(id: &str) -> String {
    let chars: Vec<char> = id.chars().collect();
    if chars.len() <= 14 {
        return id.to_string();
    }
    let head: String = chars[..6].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}
