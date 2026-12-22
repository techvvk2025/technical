//! Cài đặt → Nguồn dữ liệu → Hồ sơ kỹ thuật (ADMIN): link Sheet, tên tab, thư mục Drive gốc, ngưỡng "sắp hết hạn", kiểm tra kết nối.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::api::*;

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const SUBMIT_CLASS: &str = "h-11 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const SECONDARY_CLASS: &str = "h-11 rounded-xl border border-white/10 px-5 text-sm text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";

fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        other => other.to_string(),
    }
}

/// `loaded` do trang Nguồn dữ liệu tạo (cùng lý do với `SuaChuaSourcePanel`, L032).
#[component]
pub fn HoSoSourcePanel(loaded: Resource<Result<SettingsView, ServerFnError>>) -> impl IntoView {
    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || loaded.get().map(|r| match r {
                    Ok(v) => view! { <Form v=v /> }.into_any(),
                    Err(e) => view! { <p class="text-sm text-rose-300" role="alert">{err_text(&e)}</p> }.into_any(),
                })}
            </Transition>
        </div>
    }
}

#[component]
fn Form(v: SettingsView) -> impl IntoView {
    let sheet = RwSignal::new(v.sheet.clone());
    let tab = RwSignal::new(v.tab.clone());
    let folder = RwSignal::new(v.folder.clone());
    let soon = RwSignal::new(v.soon_days.to_string());
    let busy = RwSignal::new(false);
    let note = RwSignal::new(None::<(bool, String)>);
    let lines = RwSignal::new(Vec::<CheckLine>::new());
    // Lưu chỉ sáng khi có thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let snap = move || (sheet.get(), tab.get(), folder.get(), soon.get());
    let goc = RwSignal::new(untrack(snap));
    let doi = Memo::new(move |_| goc.with(|g| *g != snap()));

    let save = move |_| {
        let Ok(days) = soon.get_untracked().trim().parse::<i64>() else {
            note.set(Some((false, "Số ngày \"sắp hết hạn\" phải là một số.".into())));
            return;
        };
        busy.set(true);
        note.set(None);
        spawn_local(async move {
            let r = hoso_settings_save(sheet.get_untracked(), tab.get_untracked(), folder.get_untracked(), days).await;
            busy.set(false);
            match r {
                Ok(s) => {
                    sheet.set(s.sheet);
                    tab.set(s.tab);
                    folder.set(s.folder);
                    soon.set(s.soon_days.to_string());
                    goc.set(untrack(snap));
                    note.set(Some((true, "Đã lưu. Bấm Kiểm tra kết nối để chắc chắn Sheet và thư mục đã chia sẻ đúng.".into())));
                }
                Err(e) => note.set(Some((false, err_text(&e)))),
            }
        });
    };
    let check = move |_| {
        busy.set(true);
        note.set(None);
        lines.set(Vec::new());
        spawn_local(async move {
            let r = hoso_check(sheet.get_untracked(), tab.get_untracked(), folder.get_untracked()).await;
            busy.set(false);
            match r {
                Ok(l) => lines.set(l),
                Err(e) => note.set(Some((false, err_text(&e)))),
            }
        });
    };

    view! {
        <h3 class="text-sm font-semibold text-white">"Nguồn dữ liệu Hồ sơ kỹ thuật"</h3>
        <p class="mb-4 mt-1 text-sm text-slate-400">
            "Chia sẻ cả Google Sheet và thư mục Drive gốc cho tài khoản dịch vụ dưới đây với quyền Người chỉnh sửa, rồi dán link (hoặc ID) vào các ô. "
            "Cần bật Google Drive API cho dự án chứa tài khoản dịch vụ."
        </p>
        {v.sa_email.clone().map(|m| view! {
            <p class="mb-4 rounded-xl border border-white/10 bg-slate-950/60 px-3.5 py-2.5 text-xs text-slate-300">
                "Tài khoản dịch vụ: "
                <span class="select-all font-mono text-cyan-200">{m}</span>
            </p>
        })}
        <div class="grid gap-4 sm:grid-cols-2">
            <div class="sm:col-span-2">
                <label class=LABEL_CLASS for="hs-sheet">"Link hoặc ID Google Sheet"</label>
                <input id="hs-sheet" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || sheet.get() on:input=move |ev| sheet.set(event_target_value(&ev)) />
            </div>
            <div>
                <label class=LABEL_CLASS for="hs-tab">"Tên tab"</label>
                <input id="hs-tab" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || tab.get() on:input=move |ev| tab.set(event_target_value(&ev)) />
            </div>
            <div>
                <label class=LABEL_CLASS for="hs-soon">"Sắp hết hạn khi còn ≤ (ngày)"</label>
                <input id="hs-soon" class=INPUT_CLASS type="number" min="1" max="365" prop:value=move || soon.get() on:input=move |ev| soon.set(event_target_value(&ev)) />
            </div>
            <div class="sm:col-span-2">
                <label class=LABEL_CLASS for="hs-folder">"Link hoặc ID thư mục Drive gốc"</label>
                <input id="hs-folder" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || folder.get() on:input=move |ev| folder.set(event_target_value(&ev)) />
            </div>
        </div>
        <div class="mt-4 flex flex-wrap gap-3">
            <button type="button" class=SUBMIT_CLASS disabled=move || busy.get() || !doi.get() on:click=save>
                {move || if busy.get() { "Đang xử lý…" } else { "Lưu" }}
            </button>
            <button type="button" class=SECONDARY_CLASS disabled=move || busy.get() on:click=check>"Kiểm tra kết nối"</button>
        </div>
        {move || note.get().map(|(ok, m)| view! {
            <p class=if ok { "mt-4 rounded-xl border border-emerald-400/30 bg-emerald-400/10 px-3.5 py-2.5 text-sm text-emerald-200" } else { "mt-4 rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200" } role="alert">{m}</p>
        })}
        {move || {
            let l = lines.get();
            (!l.is_empty()).then(|| view! {
                <ul class="mt-4 space-y-1.5 rounded-xl border border-white/10 bg-slate-950/60 p-4 text-sm">
                    {l.into_iter().map(|c| {
                        let (icon, cls) = match c.level.as_str() {
                            "ok" => ("✔", "text-emerald-300"),
                            "warn" => ("⚠", "text-amber-300"),
                            _ => ("✖", "text-rose-300"),
                        };
                        view! { <li class=cls>{format!("{icon} {}", c.text)}</li> }
                    }).collect_view()}
                </ul>
            })
        }}
    }
}
