//! Cài đặt → Nguồn dữ liệu → Sửa chữa (ADMIN): link Sheet, tên tab, thư mục Drive chứa ảnh, chu kỳ tự đồng bộ, kiểm tra kết nối,
//! kiểm tra dữ liệu + "Đồng bộ app" (Sheet → app) / "Đồng bộ sheet" (app → Sheet), và danh sách hạng mục / khu vực dùng trong form báo sửa.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::api::*;

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const SUBMIT_CLASS: &str = "h-11 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const SECONDARY_CLASS: &str = "h-11 rounded-xl border border-white/10 px-5 text-sm text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const SMALL_BTN: &str = "h-9 rounded-xl border border-white/10 px-3 text-xs text-slate-200 transition hover:bg-white/10 disabled:opacity-60";

/// Chu kỳ chọn được (phút), khớp `server::sync_schedule::INTERVAL_CHOICES`.
const CHOICES: [i32; 9] = [5, 15, 30, 60, 180, 360, 720, 1440, 10080];

fn interval_label(m: i32) -> String {
    match m {
        m if m < 60 => format!("Mỗi {m} phút"),
        m if m < 1440 => format!("Mỗi {} giờ", m / 60),
        1440 => "Mỗi ngày".to_string(),
        m => format!("Mỗi {} ngày", m / 1440),
    }
}

fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        other => other.to_string(),
    }
}

/// Kết quả "Kiểm tra dữ liệu" gần nhất (None = chưa kiểm hoặc vừa đồng bộ).
#[derive(Clone, Copy)]
struct DataCheckState(RwSignal<Option<DataCheck>>);

#[component]
pub fn SuaChuaSourcePanel() -> impl IntoView {
    let reload = RwSignal::new(0u32);
    // Thông báo nằm ở đây (không nằm trong Form) để không mất khi Form được dựng lại sau khi tải lại số liệu
    let note = RwSignal::new(None::<(bool, String)>);
    let loaded = Resource::new(move || reload.get(), |_| suachua_settings_get());
    provide_context(DataCheckState(RwSignal::new(None)));
    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || loaded.get().map(|r| match r {
                    Ok(v) => view! { <Form v=v reload=reload note=note /> }.into_any(),
                    Err(e) => view! { <p class="text-sm text-rose-300" role="alert">{err_text(&e)}</p> }.into_any(),
                })}
            </Transition>
        </div>
    }
}

#[component]
fn Form(v: SettingsView, reload: RwSignal<u32>, note: RwSignal<Option<(bool, String)>>) -> impl IntoView {
    let sheet = RwSignal::new(v.sheet.clone());
    let tab = RwSignal::new(v.tab.clone());
    let folder = RwSignal::new(v.folder.clone());
    let interval = RwSignal::new(v.interval_minutes.map(|m| m.to_string()).unwrap_or_default());
    let busy = RwSignal::new(false);
    let lines = RwSignal::new(Vec::<CheckLine>::new());

    let save = move |_| {
        busy.set(true);
        note.set(None);
        spawn_local(async move {
            let minutes = interval.get_untracked().parse::<i32>().ok();
            let r = suachua_settings_save(sheet.get_untracked(), tab.get_untracked(), folder.get_untracked(), minutes).await;
            busy.set(false);
            match r {
                Ok(s) => {
                    sheet.set(s.sheet);
                    tab.set(s.tab);
                    folder.set(s.folder);
                    note.set(Some((true, "Đã lưu. Bấm “Kiểm tra kết nối” để chắc chắn Sheet và thư mục đã chia sẻ đúng.".into())));
                    reload.update(|n| *n += 1);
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
            let r = suachua_settings_check().await;
            busy.set(false);
            match r {
                Ok(l) => lines.set(l),
                Err(e) => note.set(Some((false, err_text(&e)))),
            }
        });
    };
    // "Kiểm tra dữ liệu" (người dùng chọn 2c, 21/12/2026): trước khi bấm, cả "Đồng bộ app" và "Đồng bộ sheet" đều mờ.
    // Kết quả nằm ở trang (không nằm trong Form) để bấm đồng bộ xong (tải lại số liệu) vẫn biết đã kiểm hay chưa.
    let data = expect_context::<DataCheckState>().0;
    let check_data = move |_| {
        busy.set(true);
        note.set(None);
        data.set(None);
        spawn_local(async move {
            let r = suachua_check_data().await;
            busy.set(false);
            match r {
                Ok(d) => data.set(Some(d)),
                Err(e) => note.set(Some((false, err_text(&e)))),
            }
        });
    };
    let sync = move |sheet: bool| {
        busy.set(true);
        note.set(None);
        spawn_local(async move {
            let r = if sheet { suachua_sync_sheet().await } else { suachua_sync_app().await };
            busy.set(false);
            match r {
                Ok(o) => {
                    // đã đồng bộ chiều này: phải kiểm tra lại mới sáng
                    data.set(None);
                    note.set(Some((o.ok, o.message)));
                    reload.update(|n| *n += 1);
                }
                Err(e) => note.set(Some((false, err_text(&e)))),
            }
        });
    };
    let app_sang = Signal::derive(move || data.with(|d| d.as_ref().is_some_and(|d| d.ok && d.sheet_new > 0)));
    let sheet_sang = Signal::derive(move || data.with(|d| d.as_ref().is_some_and(|d| d.ok && d.app_pending > 0)));
    // Lưu chỉ sáng khi có thay đổi so với đã lưu
    let goc = (v.sheet.clone(), v.tab.clone(), v.folder.clone(), v.interval_minutes.map(|m| m.to_string()).unwrap_or_default());
    let doi = Memo::new(move |_| (sheet.get(), tab.get(), folder.get(), interval.get()) != goc);

    let last = v.last_sync_at.clone();
    let last_ok = v.last_sync_ok;
    let last_msg = v.last_sync_message.clone();
    let last_auto = v.last_sync_auto;
    let next = v.next_sync_at.clone();

    view! {
        <h3 class="text-sm font-semibold text-white">"Sửa chữa: Google Sheet và thư mục ảnh"</h3>
        <p class="mb-4 mt-1 text-sm text-slate-400">
            "Mọi yêu cầu luôn lưu trong app và được ghi ra Google Sheet bên dưới theo mẫu tiêu đề của bộ phận (cột nhận theo tên tiêu đề, cột còn thiếu được tự thêm ở cuối). "
            "Dòng mới do người khác nhập vào Sheet (ví dụ Google Form) được nhập vào app, và ảnh lưu trong thư mục Drive riêng này. "
            "Chia sẻ cả Sheet và thư mục cho tài khoản dịch vụ dưới đây với quyền Người chỉnh sửa."
        </p>
        {v.sa_email.clone().map(|m| view! {
            <p class="mb-4 rounded-xl border border-white/10 bg-slate-950/60 px-3.5 py-2.5 text-xs text-slate-300">
                "Tài khoản dịch vụ: "<span class="select-all font-mono text-cyan-200">{m}</span>
            </p>
        })}
        <div class="grid gap-4 sm:grid-cols-2">
            <div class="sm:col-span-2">
                <label class=LABEL_CLASS for="sc-sheet">"Link hoặc ID Google Sheet"</label>
                <input id="sc-sheet" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || sheet.get() on:input=move |ev| sheet.set(event_target_value(&ev)) />
            </div>
            <div>
                <label class=LABEL_CLASS for="sc-tab">"Tên tab"</label>
                <input id="sc-tab" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || tab.get() on:input=move |ev| tab.set(event_target_value(&ev)) />
            </div>
            <div>
                <label class=LABEL_CLASS for="sc-interval">"Tự đồng bộ (đọc Sheet, nhập dòng mới)"</label>
                <select id="sc-interval" class=INPUT_CLASS prop:value=move || interval.get() on:change=move |ev| interval.set(event_target_value(&ev))>
                    <option class="bg-slate-900" value="">"Chỉ ghi khi có thay đổi"</option>
                    {CHOICES.iter().map(|m| view! { <option class="bg-slate-900" value=m.to_string() selected=v.interval_minutes == Some(*m)>{interval_label(*m)}</option> }).collect_view()}
                </select>
            </div>
            <div class="sm:col-span-2">
                <label class=LABEL_CLASS for="sc-folder">"Link hoặc ID thư mục Drive chứa ảnh (ảnh xếp vào năm-tháng / mã thiết bị)"</label>
                <input id="sc-folder" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || folder.get() on:input=move |ev| folder.set(event_target_value(&ev)) />
            </div>
        </div>
        <div class="mt-4 flex flex-wrap gap-3">
            <button type="button" class=SUBMIT_CLASS disabled=move || busy.get() || !doi.get() on:click=save>{move || if busy.get() { "Đang xử lý…" } else { "Lưu" }}</button>
            <button type="button" class=SECONDARY_CLASS disabled=move || busy.get() on:click=check>"Kiểm tra kết nối"</button>
            <span class="flex flex-wrap items-center gap-2 rounded-xl border border-white/10 p-1">
                <button type="button" class=SMALL_BTN data-testid="kiem-tra-du-lieu" disabled=move || busy.get() on:click=check_data title="Đọc Sheet và so với dữ liệu trong app (không ghi gì)">"Kiểm tra dữ liệu"</button>
                <button type="button" class=SECONDARY_CLASS data-testid="dong-bo-app" disabled=move || busy.get() || !app_sang.get() on:click=move |_| sync(false) title="Sheet → app: nhập dòng mới do người khác nhập vào Sheet">"Đồng bộ app"</button>
                <button type="button" class=SECONDARY_CLASS data-testid="dong-bo-sheet" disabled=move || busy.get() || !sheet_sang.get() on:click=move |_| sync(true) title="App → Sheet: ghi các yêu cầu có thay đổi lên Sheet, tải ảnh chờ lên Drive">"Đồng bộ sheet"</button>
            </span>
        </div>
        {move || data.get().map(|d| view! {
            <p class=if d.ok { "mt-2 text-xs text-slate-300" } else { "mt-2 text-xs text-rose-300" } data-testid="ket-qua-kiem-tra-du-lieu">{d.message}</p>
        })}
        <div class="mt-4 space-y-1 rounded-xl border border-white/10 bg-slate-950/60 p-4 text-xs text-slate-300">
            <p>
                "Lần gần nhất: "
                {match (last, last_ok) {
                    (Some(t), Some(true)) => format!("{t} ({}) · thành công", if last_auto { "tự động" } else { "bấm tay" }),
                    (_, Some(false)) => format!("lỗi ({})", if last_auto { "tự động" } else { "bấm tay" }),
                    _ => "chưa chạy".to_string(),
                }}
            </p>
            {last_msg.map(|m| view! { <p class=if last_ok == Some(false) { "text-rose-300" } else { "text-slate-400" }>{m}</p> })}
            {next.map(|n| view! { <p>"Lần tự động kế tiếp: "{n}</p> })}
            <p>{format!("Chưa ghi lên Sheet: {} yêu cầu · Ảnh chờ tải lên Drive: {}", v.dirty, v.pending_photos)}</p>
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

        <div class="mt-6 grid gap-6 lg:grid-cols-2">
            <Categories items=v.categories.clone() reload=reload />
            <Areas items=v.areas.clone() reload=reload />
        </div>
    }
}

#[component]
fn Categories(items: Vec<Category>, reload: RwSignal<u32>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let requires = RwSignal::new(false);
    let note = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let add = move |_| {
        busy.set(true);
        spawn_local(async move {
            match suachua_category_save(String::new(), name.get_untracked(), requires.get_untracked(), true).await {
                Ok(o) if o.ok => {
                    name.set(String::new());
                    note.set(String::new());
                    reload.update(|n| *n += 1);
                }
                Ok(o) => note.set(o.message),
                Err(e) => note.set(err_text(&e)),
            }
            busy.set(false);
        });
    };
    view! {
        <div>
            <h4 class="mb-2 text-sm font-semibold text-white">"Hạng mục sửa chữa"</h4>
            <ul class="space-y-1.5">
                {items.into_iter().map(|c| {
                    let (id, nm, req, act) = (c.id.clone(), c.name.clone(), c.requires_location, c.is_active);
                    let (id2, nm2) = (id.clone(), nm.clone());
                    view! {
                        <li class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-white/10 px-3 py-2 text-sm">
                            <span class=if act { "text-slate-200" } else { "text-slate-500 line-through" }>{nm.clone()}{req.then(|| " · bắt buộc vị trí")}</span>
                            <span class="flex gap-1.5">
                                <button type="button" class=SMALL_BTN on:click=move |_| { let (id, nm) = (id.clone(), nm.clone()); spawn_local(async move { let _ = suachua_category_save(id, nm, !req, act).await; reload.update(|n| *n += 1); }); }>{if req { "Bỏ bắt buộc vị trí" } else { "Bắt buộc vị trí" }}</button>
                                <button type="button" class=SMALL_BTN on:click=move |_| { let (id, nm) = (id2.clone(), nm2.clone()); spawn_local(async move { let _ = suachua_category_save(id, nm, req, !act).await; reload.update(|n| *n += 1); }); }>{if act { "Ẩn" } else { "Hiện" }}</button>
                            </span>
                        </li>
                    }
                }).collect_view()}
            </ul>
            <div class="mt-2 flex flex-wrap items-center gap-2">
                <input class=format!("{INPUT_CLASS} !h-10 min-w-0 flex-1") placeholder="Tên hạng mục mới" maxlength="60" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                <label class="flex items-center gap-1.5 text-xs text-slate-300"><input type="checkbox" prop:checked=move || requires.get() on:change=move |ev| requires.set(event_target_checked(&ev)) />"Bắt buộc vị trí"</label>
                <button type="button" class=SMALL_BTN disabled=move || busy.get() || name.with(|n| n.trim().is_empty()) on:click=add>"Thêm"</button>
            </div>
            {move || { let n = note.get(); (!n.is_empty()).then(|| view! { <p class="mt-1 text-xs text-rose-300">{n}</p> }) }}
        </div>
    }
}

#[component]
fn Areas(items: Vec<AreaItem>, reload: RwSignal<u32>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let add = move |_| {
        busy.set(true);
        spawn_local(async move {
            match suachua_area_save(String::new(), name.get_untracked(), true).await {
                Ok(o) if o.ok => {
                    name.set(String::new());
                    note.set(String::new());
                    reload.update(|n| *n += 1);
                }
                Ok(o) => note.set(o.message),
                Err(e) => note.set(err_text(&e)),
            }
            busy.set(false);
        });
    };
    view! {
        <div>
            <h4 class="mb-2 text-sm font-semibold text-white">"Khu vực"</h4>
            <ul class="max-h-64 space-y-1.5 overflow-y-auto">
                {items.into_iter().map(|a| {
                    let (id, nm, act) = (a.id.clone(), a.name.clone(), a.is_active);
                    view! {
                        <li class="flex items-center justify-between gap-2 rounded-xl border border-white/10 px-3 py-2 text-sm">
                            <span class=if act { "text-slate-200" } else { "text-slate-500 line-through" }>{a.name.clone()}</span>
                            <button type="button" class=SMALL_BTN on:click=move |_| { let (id, nm) = (id.clone(), nm.clone()); spawn_local(async move { let _ = suachua_area_save(id, nm, !act).await; reload.update(|n| *n += 1); }); }>{if act { "Ẩn" } else { "Hiện" }}</button>
                        </li>
                    }
                }).collect_view()}
            </ul>
            <div class="mt-2 flex items-center gap-2">
                <input class=format!("{INPUT_CLASS} !h-10 min-w-0 flex-1") placeholder="Tên khu vực mới" maxlength="80" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                <button type="button" class=SMALL_BTN disabled=move || busy.get() || name.with(|n| n.trim().is_empty()) on:click=add>"Thêm"</button>
            </div>
            {move || { let n = note.get(); (!n.is_empty()).then(|| view! { <p class="mt-1 text-xs text-rose-300">{n}</p> }) }}
        </div>
    }
}
