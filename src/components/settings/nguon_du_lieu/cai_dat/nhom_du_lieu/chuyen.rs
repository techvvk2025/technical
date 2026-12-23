//! "Chuyển dữ liệu" dialog (mockup `NguonDuLieu_CaiDatKhoa_ChuyenDuLieu`): choose the target database, see whether it
//! has room after the move, what the app will do, then "Bắt đầu chuyển". The work runs on the server; this box then
//! gives way to "Đang chuyển dữ liệu".

use leptos::prelude::*;

use crate::api::databases::{
    percent, read_only_phrase, size_text, start_data_transfer, transfer_preview, DataGroupItem, DatabaseItem,
};
use crate::components::ui::{Dialog, DialogActions};
use super::super::chung::{CANCEL_BTN, ERROR_BOX, FIELD, LABEL, MAIN_BTN, NETWORK_ERROR};
use super::super::database::DbCtx;
use super::GroupsCtx;

fn option_text(d: &DatabaseItem) -> String {
    match (d.used_bytes, d.limit_bytes) {
        (Some(u), Some(l)) => format!("{} — đã dùng {} / {}", d.name, size_text(u), size_text(l)),
        (Some(u), None) => format!("{} — đã dùng {} · Không rõ giới hạn", d.name, size_text(u)),
        _ => format!("{} — chưa đọc được dung lượng", d.name),
    }
}

#[component]
pub(in super::super) fn ChuyenDuLieu(item: DataGroupItem, on_close: Callback<()>, on_started: Callback<DataGroupItem>) -> impl IntoView {
    let dbs = expect_context::<DbCtx>();
    let groups = expect_context::<GroupsCtx>();
    // targets: every database but the one holding the group (read from the list of section C, already loaded)
    let current = item.database_id.clone();
    let choices = Signal::derive(move || {
        dbs.list
            .get()
            .and_then(Result::ok)
            .map(|l| l.into_iter().filter(|d| d.id != current).collect::<Vec<_>>())
            .unwrap_or_default()
    });
    let target = RwSignal::new(None::<String>);
    // first choice selected once the list is there
    Effect::new(move |_| {
        if target.get_untracked().is_none() {
            if let Some(first) = choices.get().first() {
                target.set(Some(first.id.clone()));
            }
        }
    });
    let code = item.code.clone();
    let check = Action::new(move |to: &String| {
        let (code, to) = (code.clone(), to.clone());
        async move { transfer_preview(code, to).await }
    });
    Effect::new(move |_| {
        if let Some(to) = target.get() {
            check.dispatch(to);
        }
    });
    let checking = check.pending();
    let code = item.code.clone();
    let start = Action::new(move |to: &String| {
        let (code, to) = (code.clone(), to.clone());
        async move { start_data_transfer(code, to).await }
    });
    let starting = start.pending();
    let error = RwSignal::new(None::<String>);
    let started_item = item.clone();
    Effect::new(move |_| match start.value().get() {
        Some(Ok(r)) if r.ok => {
            groups.rev.update(|n| *n += 1);
            on_started.run(started_item.clone());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let can_start = move || {
        !checking.get() && !starting.get() && matches!(check.value().get(), Some(Ok(Ok(ref p))) if p.fits)
    };
    let name = item.name.clone();
    let room = move || {
        if checking.get() {
            return view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Đang kiểm tra chỗ trống…"</p> }.into_any();
        }
        match check.value().get() {
            Some(Ok(Ok(p))) => {
                let after = p.target_used.saturating_add(p.group_bytes);
                match (p.fits, p.target_limit) {
                    (true, Some(l)) => view! {
                        <div class="rounded-[10px] bg-[#e5f2ea] px-3 py-2.5 text-[0.8125rem] text-[#1d5e37]" data-testid="du-cho">
                            <b>"✔ Đủ chỗ"</b>
                            {format!(" · Sau khi chuyển: {} dùng {} / {} · {}%", p.to_name, size_text(after), size_text(l), percent(after, Some(l)).unwrap_or(0))}
                        </div>
                    }.into_any(),
                    (true, None) => view! {
                        <div class="rounded-[10px] bg-[#e5f2ea] px-3 py-2.5 text-[0.8125rem] text-[#1d5e37]" data-testid="du-cho">
                            <b>"✔ Không rõ giới hạn"</b>
                            {format!(" · Sau khi chuyển: {} dùng khoảng {}", p.to_name, size_text(after))}
                        </div>
                    }.into_any(),
                    (false, l) => view! {
                        <div class="rounded-[10px] bg-ui-late-bg px-3 py-2.5 text-[0.8125rem] text-ui-late-ink" data-testid="du-cho">
                            <b>"✖ Không đủ chỗ"</b>
                            {format!(" · Sau khi chuyển cần {} / {}. Chọn database khác hoặc dọn bớt dữ liệu.", size_text(after), l.map(size_text).unwrap_or_default())}
                        </div>
                    }.into_any(),
                }
            }
            Some(Ok(Err(m))) => view! { <p class=ERROR_BOX role="alert">{m}</p> }.into_any(),
            Some(Err(_)) => view! { <p class=ERROR_BOX role="alert">{NETWORK_ERROR}</p> }.into_any(),
            None => ().into_any(),
        }
    };
    let to_name = move || {
        let id = target.get().unwrap_or_default();
        choices.get().into_iter().find(|d| d.id == id).map(|d| d.name).unwrap_or_else(|| "database mới".to_string())
    };
    let from_name = item.database_name.clone();
    let from_name2 = from_name.clone();
    let name2 = name.clone();
    let name3 = name.clone();
    let size = if item.size_unknown { "chưa đọc được dung lượng".to_string() } else { item.size_bytes.map(size_text).unwrap_or_default() };
    let phrase = read_only_phrase(&item.code);
    view! {
        <Dialog title=format!("Chuyển dữ liệu \"{}\"", item.name) on_close=on_close>
            <div class="flex flex-col gap-3.5 px-5 pb-5 pt-4 text-sm">
                <div class="flex flex-col gap-0.5 rounded-[10px] bg-ui-chip-soft px-3 py-2" data-testid="nhom-dang-o">
                    <span><b>{format!("Nhóm {}", item.name)}</b>{format!(" · {} · {size}", item.app)}</span>
                    <span class="text-[0.8125rem] text-ui-muted">{format!("Đang ở {from_name}")}</span>
                </div>
                <label class="block">
                    <span class=LABEL>"Chuyển sang"</span>
                    {move || {
                        let list = choices.get();
                        if list.is_empty() {
                            return view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Chưa có database khác. Thêm database ở mục C trước."</p> }.into_any();
                        }
                        let selected = target.get().unwrap_or_default();
                        view! {
                            <select class=FIELD data-testid="chon-db"
                                on:change=move |ev| target.set(Some(event_target_value(&ev)))>
                                {list.into_iter().map(|d| {
                                    let sel = d.id == selected;
                                    view! { <option value=d.id.clone() selected=sel>{option_text(&d)}</option> }
                                }).collect_view()}
                            </select>
                        }.into_any()
                    }}
                </label>
                {room}
                <div class="flex flex-col gap-1.5">
                    <span class="text-[0.8125rem] font-semibold">"App sẽ làm"</span>
                    <ol class="m-0 flex flex-col gap-1 pl-5 text-[0.8125rem] text-ui-ink-2">
                        <li>{move || format!("Chép dữ liệu nhóm {} sang {}.", name2, to_name())}</li>
                        <li>"Kiểm tra đủ: so số dòng hai bên."</li>
                        <li>{move || format!(
                            "Đủ thì nhóm {} đổi sang {}. Thiếu thì xóa bản chép dở và chép lại từ đầu, tối đa 3 lần; vẫn thiếu thì dừng, nhóm vẫn ở {}.",
                            name3, to_name(), from_name2
                        )}</li>
                    </ol>
                </div>
                <div class="flex items-start gap-2 rounded-[10px] bg-ui-warn-bg px-3 py-2.5 text-[0.8125rem] text-ui-warn-ink" data-testid="canh-bao-chi-xem">
                    <span>"⚠ Trong lúc chuyển, " {item.app.clone()} " " <b>"chỉ xem"</b> {format!(": {phrase}. Chuyển xong tự mở lại.")}</span>
                </div>
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" data-main="" class=MAIN_BTN disabled=move || !can_start()
                        on:click=move |_| {
                            if let Some(to) = target.get_untracked() {
                                error.set(None);
                                start.dispatch(to);
                            }
                        }>
                        {move || if starting.get() { "Đang bắt đầu…" } else { "Bắt đầu chuyển" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
