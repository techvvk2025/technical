//! "Thêm khóa" / "Thay khóa" dialog (mockups `_Them`, `_Dan`): key name, upload a .json file or paste its text, a trial
//! read that shows the email before saving, then "Lưu và kiểm tra" (the server asks Google before it keeps the key).
//!
//! The key text lives only in the `raw` signal of this dialog: it goes browser → server (trial read, save) and nowhere
//! else; it is cleared before the dialog closes and is never shown again.
//! Late callbacks (timer, trial read answer, blur) can run after the dialog is gone, so they use `try_*` and stop early.

use std::time::Duration;

use leptos::prelude::*;

use crate::api::google_keys::{add_google_key, preview_google_key, replace_google_key};
use crate::browser::{read_picked_file, PickError};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions, DialogSize};
use super::super::chung::{CANCEL_BTN, ERROR_BOX, FIELD, KeyDialog, KeysCtx, LABEL, MAIN_BTN, NETWORK_ERROR, app_labels};

/// A key file is ~2.3 KB; anything over this is not a key file (same limit as the server).
const MAX_FILE_BYTES: f64 = 64.0 * 1024.0;
const PASTE_DELAY: Duration = Duration::from_millis(600);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    File,
    Paste,
}

/// State of the trial read under the file / text box.
#[derive(Clone, Debug, PartialEq)]
enum Preview {
    Idle,
    Checking,
    /// The key is readable: its email.
    Readable(String),
    /// The server refused to read it: reason shown after "Chưa dùng được khóa này:".
    Rejected(String),
    /// A problem found in the browser (wrong file type, too big): the whole sentence.
    BadFile(String),
}

/// "2,3 KB" style size (comma as decimal mark).
fn size_text(bytes: u64) -> String {
    let kb = bytes as f64 / 1024.0;
    format!("{kb:.1} KB").replace('.', ",")
}

fn seg_class(on: bool) -> &'static str {
    if on {
        "min-h-[2.125rem] rounded-[7px] border-0 bg-ui-surface px-3.5 text-[0.8125rem] font-semibold text-ui-accent shadow-[0_1px_2px_rgba(0,0,0,0.12)]"
    } else {
        "min-h-[2.125rem] rounded-[7px] border-0 bg-transparent px-3.5 text-[0.8125rem] text-ui-ink-3"
    }
}

#[component]
pub(in super::super) fn ThemThayKhoa(target: KeyDialog, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<KeysCtx>();
    let replacing = match &target {
        KeyDialog::Replace(k) => Some(k.clone()),
        KeyDialog::Add => None,
    };
    let is_replace = replacing.is_some();
    let replacing_id = replacing.as_ref().map(|k| k.id.clone());
    let old_email = replacing.as_ref().map(|k| k.email.clone()).unwrap_or_default();
    let old_apps = replacing.as_ref().map(|k| app_labels(&k.apps)).unwrap_or_default();
    let fixed_name = replacing.as_ref().map(|k| k.name.clone()).unwrap_or_default();

    let name = RwSignal::new(String::new());
    let mode = RwSignal::new(Mode::File);
    let raw = RwSignal::new(String::new());
    let file_label = RwSignal::new(None::<(String, String)>);
    let preview = RwSignal::new(Preview::Idle);
    let save_error = RwSignal::new(None::<String>);
    // Text of the last trial read (so blur right after the timer does not read the same text twice)
    let last_read = RwSignal::new(String::new());
    // Bumped on every keystroke: a timer only fires when no later keystroke happened
    let typing = RwSignal::new(0u32);

    // Trial read of the current text: the answer is dropped when the text changed meanwhile or the dialog is gone.
    let read_now = {
        let replacing_id = replacing_id.clone();
        Callback::new(move |_: ()| {
            let Some(text) = raw.try_get_untracked() else { return };
            if text.trim().is_empty() {
                last_read.try_set(String::new());
                preview.try_set(Preview::Idle);
                return;
            }
            if last_read.try_get_untracked().as_deref() == Some(text.as_str()) {
                return;
            }
            last_read.try_set(text.clone());
            preview.try_set(Preview::Checking);
            let replacing_id = replacing_id.clone();
            leptos::task::spawn_local(async move {
                let result = preview_google_key(text.clone(), replacing_id).await;
                let Some(current) = raw.try_get_untracked() else { return };
                if current != text {
                    return;
                }
                let next = match result {
                    Ok(Ok(email)) => Preview::Readable(email),
                    Ok(Err(reason)) => Preview::Rejected(reason),
                    Err(_) => Preview::Rejected(NETWORK_ERROR.to_string()),
                };
                preview.try_set(next);
            });
        })
    };

    let reset_text = move || {
        raw.set(String::new());
        file_label.set(None);
        last_read.set(String::new());
        preview.set(Preview::Idle);
        save_error.set(None);
    };

    let on_file = move |ev: leptos::ev::Event| {
        read_picked_file(ev, ".json", MAX_FILE_BYTES, move |result| {
            // The dialog may be closed before the file is read
            if raw.try_get_untracked().is_none() {
                return;
            }
            match result {
                Ok(None) => {}
                Ok(Some(file)) => {
                    save_error.try_set(None);
                    file_label.try_set(Some((file.name, size_text(file.bytes))));
                    last_read.try_set(String::new());
                    raw.try_set(file.text);
                    read_now.run(());
                }
                Err(e) => {
                    raw.try_set(String::new());
                    file_label.try_set(None);
                    last_read.try_set(String::new());
                    let msg = match e {
                        PickError::WrongType => "Sai loại file: chọn file .json tải từ Google Cloud.",
                        PickError::TooLarge => "File quá lớn, không phải file khóa.",
                        PickError::Unreadable => "Không đọc được file này. Thử chọn lại file .json.",
                    };
                    preview.try_set(Preview::BadFile(msg.to_string()));
                }
            }
        });
    };

    let save_name = fixed_name.clone();
    let save = {
        let replacing_id = replacing_id.clone();
        Action::new(move |_: &()| {
            let replacing_id = replacing_id.clone();
            let text = raw.get_untracked();
            let key_name = name.get_untracked().trim().to_string();
            async move {
                match replacing_id {
                    Some(id) => replace_google_key(id, text).await,
                    None => add_google_key(key_name, text).await,
                }
            }
        })
    };
    let pending = save.pending();
    Effect::new(move |_| match save.value().get() {
        Some(Ok(r)) if r.ok => {
            // Clear the key text first, then close
            raw.set(String::new());
            let shown = if is_replace { save_name.clone() } else { name.get_untracked().trim().to_string() };
            let verb = if is_replace { "Đã thay khóa" } else { "Đã thêm khóa" };
            toasts.push(true, format!("{verb} {shown}"));
            ctx.keys_rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(r)) => save_error.set(Some(r.message)),
        Some(Err(_)) => save_error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    let close = Callback::new(move |_: ()| {
        raw.try_set(String::new());
        on_close.run(());
    });

    let can_save = move || {
        !pending.get()
            && matches!(preview.get(), Preview::Readable(_))
            && (is_replace || !name.get().trim().is_empty())
    };

    let title = match &replacing {
        Some(k) => format!("Thay khóa \"{}\"", k.name),
        None => "Thêm khóa Google".to_string(),
    };
    let lock_note = if is_replace {
        view! {
            "🔒 Sau khi lưu, nội dung khóa được cất trong cơ sở dữ liệu và " <b>"không hiển thị lại"</b>
            ". Các ứng dụng đang dùng khóa này dùng khóa mới ngay."
        }
        .into_any()
    } else {
        view! {
            "🔒 Sau khi lưu, nội dung khóa được cất trong cơ sở dữ liệu và " <b>"không hiển thị lại"</b>
            ". Khóa mới chưa dùng cho ứng dụng nào; chọn ở bảng \"Cài đặt ứng dụng dùng khóa\"."
        }
        .into_any()
    };

    view! {
        <Dialog title=title on_close=close size=DialogSize::Wide>
            <div class="flex flex-col gap-3.5 px-5 pb-5 pt-4">
                <label class="block">
                    <span class=LABEL>
                        "Tên khóa "
                        {(!is_replace).then(|| view! { <span class="font-normal text-ui-muted">"(tự đặt, đổi được sau)"</span> })}
                    </span>
                    {if is_replace {
                        view! { <div class="flex h-10 items-center rounded-lg border border-ui-line bg-ui-chip-soft px-3 text-sm" data-testid="ten-khoa-co-dinh">{fixed_name.clone()}</div> }.into_any()
                    } else {
                        view! {
                            <input
                                type="text"
                                class=FIELD
                                maxlength="60"
                                autocomplete="off"
                                data-testid="ten-khoa"
                                prop:value=move || name.get()
                                on:input=move |ev| name.set(event_target_value(&ev))
                            />
                        }
                        .into_any()
                    }}
                </label>

                <div>
                    <span class=LABEL>"Cách thêm"</span>
                    <div role="group" aria-label="Cách thêm khóa" class="inline-flex gap-0.5 rounded-[9px] bg-ui-chip p-[3px]">
                        <button
                            type="button"
                            aria-pressed=move || (mode.get() == Mode::File).to_string()
                            class=move || seg_class(mode.get() == Mode::File)
                            on:click=move |_| {
                                if mode.get_untracked() != Mode::File {
                                    mode.set(Mode::File);
                                    reset_text();
                                }
                            }
                        >
                            "⬆ Tải file .json"
                        </button>
                        <button
                            type="button"
                            aria-pressed=move || (mode.get() == Mode::Paste).to_string()
                            class=move || seg_class(mode.get() == Mode::Paste)
                            on:click=move |_| {
                                if mode.get_untracked() != Mode::Paste {
                                    mode.set(Mode::Paste);
                                    reset_text();
                                }
                            }
                        >
                            "📋 Dán nội dung"
                        </button>
                    </div>
                </div>

                {move || match mode.get() {
                    Mode::File => view! {
                        <div>
                            <span class=LABEL>"File khóa"</span>
                            <div class="relative flex min-h-[4rem] items-center justify-between gap-3 rounded-[10px] border border-dashed border-ui-line-strong bg-ui-chip-soft px-3.5 py-3">
                                // The input covers the box: a click or a dropped file both reach it. "Bỏ file" sits above it.
                                <input
                                    type="file"
                                    accept=".json,application/json"
                                    class="absolute inset-0 z-0 size-full cursor-pointer opacity-0"
                                    aria-label="Chọn file khóa .json"
                                    data-testid="file-khoa"
                                    on:change=on_file
                                />
                                {move || match file_label.get() {
                                    Some((file_name, size)) => view! {
                                        <span class="pointer-events-none flex min-w-0 items-center gap-2.5">
                                            <span class="text-[1.375rem]" aria-hidden="true">"📄"</span>
                                            <span class="min-w-0">
                                                <b class="block break-all text-sm">{file_name}</b>
                                                <span class="block text-xs text-ui-muted">{format!("{size} · bấm hoặc kéo file khác vào đây để đổi")}</span>
                                            </span>
                                        </span>
                                    }.into_any(),
                                    None => view! {
                                        <span class="pointer-events-none text-[0.8125rem] text-ui-muted">"Bấm hoặc kéo file .json vào đây"</span>
                                    }.into_any(),
                                }}
                                {move || file_label.get().map(|_| view! {
                                    <button
                                        type="button"
                                        class="relative z-10 min-h-[1.875rem] whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft"
                                        on:click=move |_| reset_text()
                                    >
                                        "✕ Bỏ file"
                                    </button>
                                })}
                            </div>
                            <p class="m-0 mt-1.5 text-xs text-ui-muted">
                                "Lấy file trên Google Cloud Console → IAM và quản trị → Tài khoản dịch vụ → chọn tài khoản → Khóa → Thêm khóa → JSON."
                            </p>
                        </div>
                    }.into_any(),
                    Mode::Paste => view! {
                        <div>
                            <span class=LABEL>"Nội dung khóa"</span>
                            <textarea
                                rows="7"
                                spellcheck="false"
                                autocomplete="off"
                                aria-label="Nội dung khóa"
                                data-testid="dan-khoa"
                                class="box-border w-full resize-y rounded-lg border bg-ui-surface px-2.5 py-2 font-mono text-xs leading-[1.45] text-ui-ink focus:outline-none"
                                class=("border-[#d9734f]", move || matches!(preview.get(), Preview::Rejected(_)))
                                class=("border-ui-line-strong", move || !matches!(preview.get(), Preview::Rejected(_)))
                                aria-invalid=move || matches!(preview.get(), Preview::Rejected(_)).to_string()
                                prop:value=move || raw.get()
                                on:input=move |ev| {
                                    raw.set(event_target_value(&ev));
                                    save_error.set(None);
                                    // Read after the typing stops, not on every key
                                    let n = typing.get_untracked().wrapping_add(1);
                                    typing.set(n);
                                    set_timeout(
                                        move || {
                                            if typing.try_get_untracked() == Some(n) {
                                                read_now.run(());
                                            }
                                        },
                                        PASTE_DELAY,
                                    );
                                }
                                on:blur=move |_| {
                                    // Leaving the box reads at once (the timer then finds the same text and does nothing)
                                    if raw.try_get_untracked().is_some() {
                                        read_now.run(());
                                    }
                                }
                            ></textarea>
                            <p class="m-0 mt-1.5 text-xs text-ui-muted">"Mở file .json bằng Notepad, chọn tất cả, chép và dán toàn bộ vào đây."</p>
                        </div>
                    }.into_any(),
                }}

                {move || match preview.get() {
                    Preview::Idle => ().into_any(),
                    Preview::Checking => view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">"Đang đọc khóa…"</p> }.into_any(),
                    Preview::Readable(email) => view! {
                        <div class="flex flex-wrap items-center gap-2" role="status" data-testid="doc-duoc">
                            <span class="inline-flex h-6 items-center rounded-full bg-[#e5f2ea] px-2.5 text-xs font-semibold text-[#1d5e37]">"✔ Đọc được khóa"</span>
                            <span class="text-[0.8125rem]">"Email: " <span class="break-all font-mono text-xs">{email}</span></span>
                        </div>
                    }.into_any(),
                    Preview::Rejected(reason) => view! {
                        <div class=ERROR_BOX role="alert" data-testid="khong-doc-duoc"><b>"✖ Chưa dùng được khóa này: "</b>{reason}</div>
                    }.into_any(),
                    Preview::BadFile(text) => view! {
                        <div class=ERROR_BOX role="alert" data-testid="khong-doc-duoc"><b>"✖ "</b>{text}</div>
                    }.into_any(),
                }}

                {move || {
                    // Replacing with another email: the new account must be given access again
                    let Preview::Readable(email) = preview.get() else { return ().into_any() };
                    if !is_replace || email.eq_ignore_ascii_case(&old_email) {
                        return ().into_any();
                    }
                    let who = if old_apps.is_empty() { "các ứng dụng dùng khóa này".to_string() } else { old_apps.join(", ") };
                    view! {
                        <div class="flex items-start gap-2 rounded-[10px] bg-ui-warn-bg px-3 py-2.5 text-[0.8125rem] text-ui-warn-ink" data-testid="canh-bao-email">
                            <span>
                                {format!("⚠ Email mới khác email cũ — phải chia sẻ lại Sheet / thư mục Drive của {who} cho ")}
                                <span class="break-all font-mono text-xs">{email}</span>
                                "."
                            </span>
                        </div>
                    }.into_any()
                }}

                <div class="flex items-start gap-2 rounded-[10px] bg-ui-accent-bg-soft px-3 py-2.5 text-[0.8125rem] text-ui-accent">
                    <span>{lock_note}</span>
                </div>

                <p class=ERROR_BOX class:hidden=move || save_error.get().is_none() role="alert" data-testid="loi-luu">{move || save_error.get()}</p>

                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| close.run(())>"Hủy"</button>
                    <button
                        type="button"
                        data-main=""
                        class=MAIN_BTN
                        disabled=move || !can_save()
                        on:click=move |_| {
                            save_error.set(None);
                            save.dispatch(());
                        }
                    >
                        {move || if pending.get() { "Đang kiểm tra…" } else { "Lưu và kiểm tra" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
