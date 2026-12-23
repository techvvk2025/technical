//! The three steps of a move ("Các bước"), shared by "Đang chuyển dữ liệu" and the error box.

use leptos::prelude::*;

use crate::api::databases::{count_text, size_text, TransferView};

#[derive(Clone, Copy, PartialEq)]
enum State {
    Done,
    Running,
    Failed,
    Waiting,
    Skipped,
}

fn icon(s: State, n: u8) -> (String, &'static str) {
    match s {
        State::Done => ("✔".to_string(), "bg-[#e5f2ea] text-[#1d5e37]"),
        State::Running => ("⟳".to_string(), "bg-ui-accent-bg text-ui-accent"),
        State::Failed => ("✖".to_string(), "bg-ui-late-bg text-ui-late-ink"),
        State::Waiting => (n.to_string(), "bg-ui-chip text-ui-muted"),
        State::Skipped => ("–".to_string(), "bg-ui-chip text-ui-muted"),
    }
}

fn row(n: u8, s: State, title: String, note: String) -> impl IntoView {
    let (mark, class) = icon(s, n);
    let note_class = match s {
        State::Failed => "text-[0.8125rem] text-ui-late-ink",
        State::Running => "text-[0.8125rem] text-ui-accent",
        _ => "text-[0.8125rem] text-ui-muted",
    };
    view! {
        <li class="flex items-start gap-2.5 border-b border-ui-line-soft py-2 last:border-b-0" data-testid="buoc">
            <span class=format!("inline-flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-semibold {class}")>{mark}</span>
            <div class="flex min-w-0 flex-1 flex-col gap-0.5 md:flex-row md:items-baseline md:justify-between md:gap-3">
                <span class="text-[0.8125rem] font-semibold text-ui-ink">{title}</span>
                <span class=format!("{note_class} md:text-right")>{note}</span>
            </div>
        </li>
    }
}

/// `t` = the move, `name` = group name now. A failed move marks the step it stopped at with ✖ and `t.error_text`.
pub(super) fn steps(t: &TransferView, name: &str) -> impl IntoView {
    let failed = t.status == "failed";
    let done = t.status == "done";
    let at = |s: &str| match s {
        "copy" => 0,
        "verify" => 1,
        "switch" => 2,
        _ => 3,
    };
    let here = if done { 3 } else { at(&t.step) };
    let state = |i: usize| {
        if i < here {
            State::Done
        } else if i == here {
            if failed { State::Failed } else { State::Running }
        } else if failed {
            State::Skipped
        } else {
            State::Waiting
        }
    };
    let rows = format!("{} dòng", count_text(t.rows_total));
    let copy_note = match state(0) {
        State::Done => format!("Xong · {} · {rows}", size_text(t.bytes)),
        State::Running => {
            let again = if t.attempt > 1 { format!(" · chép lại lần {}", t.attempt) } else { String::new() };
            format!("Đang chép · {} / {rows}{again}", count_text(t.rows_done))
        }
        State::Failed => t.error_text.clone(),
        _ => String::new(),
    };
    let verify_note = match state(1) {
        State::Done => format!("Đủ · {} / {rows}", count_text(t.rows_total)),
        State::Running => format!("Đang so · {} / {rows}", count_text(t.rows_done)),
        State::Failed => t.error_text.clone(),
        State::Waiting => "Chờ".to_string(),
        State::Skipped => "Không làm".to_string(),
    };
    let switch_note = match state(2) {
        State::Done => "Xong".to_string(),
        State::Running => "Đang đổi".to_string(),
        State::Failed => t.error_text.clone(),
        State::Waiting => "Chờ".to_string(),
        State::Skipped => "Không làm".to_string(),
    };
    view! {
        <ol class="m-0 flex list-none flex-col p-0" data-testid="cac-buoc">
            {row(1, state(0), format!("Chép dữ liệu sang {}", t.to_name), copy_note)}
            {row(2, state(1), "Kiểm tra đủ: so số dòng hai bên".to_string(), verify_note)}
            {row(3, state(2), format!("Đổi nhóm {name} sang {}", t.to_name), switch_note)}
        </ol>
    }
}
