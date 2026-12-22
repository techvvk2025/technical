//! Cài đặt → Nguồn dữ liệu → Sửa chữa (ADMIN): link Sheet, tên tab, thư mục Drive chứa ảnh, chu kỳ tự đồng bộ, kiểm tra kết nối,
//! kiểm tra dữ liệu + "Đồng bộ app" (Sheet → app) / "Đồng bộ sheet" (app → Sheet), và danh sách hạng mục dùng trong form báo sửa (S3: đã bỏ danh mục Khu vực; bảng `repair_areas` giữ nguyên dữ liệu cũ).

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

/// `loaded` (và `reload` để nạp lại) do trang Nguồn dữ liệu tạo: tạo Resource ở đây (bên trong khối đổi theo tab) thì thứ tự
/// Resource giữa máy chủ và trình duyệt lệch nhau, mở thẳng / F5 trang này lỗi hydrate và mọi nút không bấm được (L032).
#[component]
pub fn SuaChuaSourcePanel(loaded: Resource<Result<SettingsView, ServerFnError>>, reload: RwSignal<u32>) -> impl IntoView {
    // Thông báo nằm ở đây (không nằm trong Form) để không mất khi Form được dựng lại sau khi tải lại số liệu
    let note = RwSignal::new(None::<(bool, String)>);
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
    // Lưu chỉ sáng khi có thay đổi so với đã lưu
    let goc = (v.sheet.clone(), v.tab.clone(), v.folder.clone(), v.interval_minutes.map(|m| m.to_string()).unwrap_or_default());
    let doi = Memo::new(move |_| (sheet.get(), tab.get(), folder.get(), interval.get()) != goc);
    // "Kiểm tra dữ liệu" so theo cấu hình đã lưu: còn thay đổi chưa lưu thì nhắc Lưu, không gọi máy chủ (L031)
    let unsaved = move || {
        let changed = doi.get_untracked();
        if changed {
            note.set(Some((false, "Có thay đổi chưa lưu. Bấm Lưu trước rồi kiểm tra lại.".into())));
        }
        changed
    };
    let check = move |_| {
        busy.set(true);
        note.set(None);
        lines.set(Vec::new());
        spawn_local(async move {
            let r = suachua_settings_check(sheet.get_untracked(), tab.get_untracked(), folder.get_untracked()).await;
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
    // Sửa ô nào thì kết quả kiểm tra cũ không còn đúng
    let edited = move || {
        lines.set(Vec::new());
        data.set(None);
        note.set(None);
    };
    let check_data = move |_| {
        if unsaved() {
            return;
        }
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
                <input id="sc-sheet" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || sheet.get() on:input=move |ev| { sheet.set(event_target_value(&ev)); edited() } />
            </div>
            <div>
                <label class=LABEL_CLASS for="sc-tab">"Tên tab"</label>
                <input id="sc-tab" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || tab.get() on:input=move |ev| { tab.set(event_target_value(&ev)); edited() } />
            </div>
            <div>
                <label class=LABEL_CLASS for="sc-interval">"Tự đồng bộ (đọc Sheet, nhập dòng mới)"</label>
                <select id="sc-interval" class=INPUT_CLASS prop:value=move || interval.get() on:change=move |ev| { interval.set(event_target_value(&ev)); edited() }>
                    <option class="bg-slate-900" value="">"Chỉ ghi khi có thay đổi"</option>
                    {CHOICES.iter().map(|m| view! { <option class="bg-slate-900" value=m.to_string() selected=v.interval_minutes == Some(*m)>{interval_label(*m)}</option> }).collect_view()}
                </select>
            </div>
            <div class="sm:col-span-2">
                <label class=LABEL_CLASS for="sc-folder">"Link hoặc ID thư mục Drive chứa ảnh (ảnh xếp vào năm-tháng / mã thiết bị)"</label>
                <input id="sc-folder" class=INPUT_CLASS type="text" autocomplete="off" prop:value=move || folder.get() on:input=move |ev| { folder.set(event_target_value(&ev)); edited() } />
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

        <div class="mt-6">
            <Categories items=v.categories.clone() />
        </div>
    }
}

const O_NHO: &str = "h-9 w-full min-w-0 rounded-lg border border-white/10 bg-slate-900/70 px-2.5 text-sm text-white focus:border-cyan-400 focus:outline-none disabled:opacity-60";
/// Bảng gọn trên máy tính; điện thoại mỗi hạng mục hai hàng (Tên · ⋯ rồi Nguồn · Đúng tên · Vị trí).
const HANG: &str = "grid grid-cols-[minmax(0,1fr)_4.5rem_4.5rem] items-center gap-x-2 gap-y-1.5 sm:grid-cols-[minmax(0,1fr)_220px_80px_70px_72px]";

/// Các ô sửa được của một hạng mục (Tên · Nguồn dữ liệu · Đúng tên · Vị trí), `on_change` chạy khi đổi xong một ô.
#[component]
fn CategoryFields(c: RwSignal<Category>, on_change: Callback<()>) -> impl IntoView {
    let no_source = move || c.with(|c| c.source.is_empty());
    view! {
        <input class=format!("{O_NHO} col-span-2 sm:col-span-1") aria-label="Tên hạng mục" placeholder="Tên hạng mục mới" maxlength="60" prop:value=move || c.with(|c| c.name.clone())
            on:input=move |ev| c.update(|c| c.name = event_target_value(&ev)) on:change=move |_| on_change.run(()) />
        <select class=format!("{O_NHO} order-1 sm:order-none") aria-label="Nguồn dữ liệu"
            on:change=move |ev| { let v = event_target_value(&ev); c.update(|c| { c.exact_name &= !v.is_empty(); c.source = v; }); on_change.run(()) }>
            <option class="bg-slate-900" value="" selected=no_source>"(để trống)"</option>
            <option class="bg-slate-900" value=SOURCE_EQUIPMENT selected=move || !no_source()>"Danh sách thiết bị"</option>
        </select>
        <label class="order-1 flex items-center justify-center gap-1.5 text-xs text-slate-300 sm:order-none" title="Bắt buộc chọn đúng tên trong nguồn (chỉ khi có nguồn)">
            <input type="checkbox" aria-label="Đúng tên" disabled=no_source prop:checked=move || c.with(|c| c.exact_name)
                on:change=move |ev| { c.update(|c| c.exact_name = event_target_checked(&ev)); on_change.run(()) } />
            <span class="sm:hidden">"Đúng tên"</span>
        </label>
        <label class="order-1 flex items-center justify-center gap-1.5 text-xs text-slate-300 sm:order-none" title="Bắt buộc nhập vị trí">
            <input type="checkbox" aria-label="Vị trí" prop:checked=move || c.with(|c| c.requires_location)
                on:change=move |ev| { c.update(|c| c.requires_location = event_target_checked(&ev)); on_change.run(()) } />
            <span class="sm:hidden">"Vị trí"</span>
        </label>
    }
}

/// Thẻ Hạng mục sửa chữa: mỗi hạng mục một dòng, sửa ô nào lưu ngay ô đó; "⋯" để ngừng / dùng lại; dòng cuối thêm mới.
#[component]
fn Categories(items: Vec<Category>) -> impl IntoView {
    // Danh sách tự tải lại sau khi lưu, không dựng lại cả trang (giữ link Sheet / thư mục đang gõ chưa lưu)
    let items = RwSignal::new(items);
    let empty = || Category { id: String::new(), name: String::new(), requires_location: false, is_active: true, source: String::new(), exact_name: false };
    let new = RwSignal::new(empty());
    let note = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let count = move || items.with(|v| v.iter().filter(|c| c.is_active).count());
    // Lưu lỗi (vd trùng tên): báo lỗi và tải lại để ô trở về giá trị đang lưu
    let save = move |c: Category| {
        busy.set(true);
        spawn_local(async move {
            let adding = c.id.is_empty();
            let error = match suachua_category_save(c.id, c.name, c.source, c.exact_name, c.requires_location, c.is_active).await {
                Ok(o) if o.ok => String::new(),
                Ok(o) => o.message,
                Err(e) => err_text(&e),
            };
            let ok = error.is_empty();
            let _ = note.try_set(error);
            let _ = busy.try_set(false);
            // Thêm mới bị lỗi thì giữ chữ đang gõ
            if ok || !adding {
                if ok && adding {
                    let _ = new.try_set(empty());
                }
                match suachua_settings_get().await {
                    Ok(v) => { let _ = items.try_set(v.categories); }
                    Err(e) => { let _ = note.try_set(err_text(&e)); }
                }
            }
        });
    };
    view! {
        <div data-testid="hang-muc-sua-chua">
            <h4 class="mb-2 text-sm font-semibold text-white">"Hạng mục sửa chữa "<span class="font-normal text-slate-400">{count}</span></h4>
            <div class=format!("{HANG} mb-1 hidden px-3 text-xs text-slate-400 sm:grid")>
                <span>"Tên hạng mục"</span><span>"Nguồn dữ liệu"</span><span class="text-center">"Đúng tên"</span><span class="text-center">"Vị trí"</span><span></span>
            </div>
            <ul class="space-y-1.5">
                {move || items.get().into_iter().map(|item| {
                    let active = item.is_active;
                    let c = RwSignal::new(item);
                    let menu = RwSignal::new(false);
                    view! {
                        <li class=format!("{HANG} rounded-xl border border-white/10 px-3 py-1.5 {}", if active { "" } else { "opacity-60 [&_input]:line-through" })>
                            <CategoryFields c=c on_change=Callback::new(move |_| save(c.get_untracked())) />
                            <span class="relative justify-self-end">
                                <button type="button" class=SMALL_BTN aria-label="Thêm thao tác" aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|m| *m = !*m)>"⋯"</button>
                                {move || menu.get().then(|| view! {
                                    <div class="absolute right-0 top-10 z-20 min-w-36 rounded-xl border border-white/10 bg-slate-900 p-1 shadow-xl">
                                        <button type="button" class="w-full rounded-lg px-3 py-2 text-left text-sm text-slate-200 hover:bg-white/10" disabled=move || busy.get()
                                            on:click=move |_| { menu.set(false); c.update(|c| c.is_active = !active); save(c.get_untracked()); }>{if active { "Ngừng dùng" } else { "Dùng lại" }}</button>
                                    </div>
                                })}
                            </span>
                        </li>
                    }
                }).collect_view()}
                <li class=format!("{HANG} rounded-xl border border-dashed border-white/20 px-3 py-1.5")>
                    <CategoryFields c=new on_change=Callback::new(|_| ()) />
                    <button type="button" class=SMALL_BTN disabled=move || busy.get() || new.with(|c| c.name.trim().is_empty()) on:click=move |_| save(new.get_untracked())>"Thêm"</button>
                </li>
            </ul>
            {move || { let n = note.get(); (!n.is_empty()).then(|| view! { <p class="mt-1 text-xs text-rose-300" role="alert">{n}</p> }) }}
        </div>
    }
}
