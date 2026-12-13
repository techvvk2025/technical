//! Trang `/ho-so` (danh sách theo hạn) và `/ho-so/:key` (xem file của một hạng mục), cùng cửa sổ "Thêm file / hồ sơ".

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{Redirect, A};
use leptos_router::hooks::use_params_map;

use super::api::*;
use super::logic::{fold, kind_class, suggested_end, Ymd};
use super::upload;
use crate::components::app_header::AppHeader;
use crate::state::{feature_visible, FeaturesContext, UserContext};

fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        other => other.to_string(),
    }
}

/// Khung chung: thanh menu của app + nền giấy; chỉ cho người đã đăng nhập.
#[component]
fn Protected(children: ChildrenFn) -> impl IntoView {
    let user = expect_context::<UserContext>();
    view! {
        <div class="flex min-h-screen flex-col">
            <AppHeader />
            <div class="ho-so">
                <div class="hs-page">
                    <Suspense fallback=|| view! { <p class="hs-loading">"ĐANG TẢI…"</p> }>
                        {move || match user.0.get() {
                            None => ().into_any(),
                            Some(Ok(Some(_))) => children().into_any(),
                            Some(Ok(None)) => view! { <Redirect path="/login" /> }.into_any(),
                            Some(Err(_)) => view! { <p class="hs-note err">"Không tải được thông tin tài khoản. Hãy tải lại trang."</p> }.into_any(),
                        }}
                    </Suspense>
                </div>
            </div>
        </div>
    }
}

// ================================================================ Danh sách

#[component]
pub fn HoSoListPage() -> impl IntoView {
    view! { <Protected><ListInner /></Protected> }
}

#[component]
fn ListInner() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let list = Resource::new(move || version.get(), |_| hoso_list());
    // Some(khóa) = đang mở cửa sổ thêm file (khóa rỗng = chưa chọn hạng mục)
    let add = RwSignal::new(None::<String>);
    view! {
        <div class="hs-head">
            <h1>"HỒ SƠ KỸ THUẬT"</h1>
        </div>
        <Suspense fallback=|| view! { <p class="hs-loading">"ĐANG TẢI DANH SÁCH…"</p> }>
            {move || list.get().map(|r| match r {
                Ok(v) => view! { <ListBody v=v add=add /> }.into_any(),
                Err(e) => view! { <p class="hs-note err" role="alert">{err_text(&e)}</p> }.into_any(),
            })}
        </Suspense>
        {move || add.get().map(|k| view! {
            <AddDialog
                init=k
                on_close=Callback::new(move |_| add.set(None))
                on_saved=Callback::new(move |_| version.update(|n| *n += 1))
            />
        })}
    }
}

#[component]
fn ListBody(v: ListView, add: RwSignal<Option<String>>) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    if !v.configured {
        return view! {
            <div class="hs-note info">
                "Chưa khai báo nguồn dữ liệu cho Hồ sơ kỹ thuật. Quản trị viên vào "
                <A href="/settings?tab=sources">"Cài đặt → Nguồn dữ liệu → Hồ sơ kỹ thuật"</A>
                " để nhập link Google Sheet và thư mục Drive."
            </div>
        }
        .into_any();
    }
    if let Some(p) = v.problem.clone() {
        return view! { <p class="hs-note err" role="alert">{p}</p> }.into_any();
    }
    let filter = RwSignal::new("all".to_string());
    let kind = RwSignal::new(String::new());
    let q = RwSignal::new(String::new());
    let rows = StoredValue::new(v.rows.clone());
    let can_add = v.can_add;
    let c = v.counts.clone();
    let soon_days = v.soon_days;
    let kinds = v.kinds.clone();

    let shown = move || {
        let f = filter.get();
        let k = kind.get();
        let needle = fold(&q.get());
        rows.with_value(|rs| {
            rs.iter()
                .filter(|r| f == "all" || r.status == f)
                .filter(|r| k.is_empty() || fold(&r.kind) == fold(&k))
                .filter(|r| needle.is_empty() || fold(&format!("{} {} {} {}", r.name, r.kind, r.stt, r.note)).contains(&needle))
                .cloned()
                .collect::<Vec<_>>()
        })
    };

    let sum = move |label: String, n: usize, key: &'static str, cls: &'static str| {
        view! {
            <button
                type="button"
                class=move || format!("hs-sumbtn {cls}{}", if filter.get() == key { " on" } else { "" })
                on:click=move |_| filter.set(key.to_string())
            >
                {n}
                <small>{label}</small>
            </button>
        }
    };
    let chip = move |label: &'static str, key: &'static str| {
        view! {
            <button
                type="button"
                class=move || format!("hs-chip{}", if filter.get() == key { " on" } else { "" })
                on:click=move |_| filter.set(key.to_string())
            >
                {label}
            </button>
        }
    };
    let show_add = move || can_add && feature_visible(features, Some("hoso.add"));

    view! {
        <div class="hs-bar">
            <span class="hs-foot" style="margin:0">{format!("Hôm nay {} · sắp hết hạn = còn ≤ {} ngày", v.today, soon_days)}</span>
            {move || show_add().then(|| view! {
                <button type="button" class="hs-btn fill" style="margin-left:auto" on:click=move |_| add.set(Some(String::new()))>
                    "＋ THÊM FILE / HỒ SƠ"
                </button>
            })}
        </div>
        <div class="hs-sum">
            {sum("ĐÃ HẾT HẠN".to_string(), c.expired, "r", "r")}
            {sum(format!("SẮP HẾT HẠN (≤ {soon_days} ngày)"), c.soon, "a", "a")}
            {sum("CÒN HIỆU LỰC".to_string(), c.valid, "g", "g")}
            {(c.no_date > 0).then(|| sum("CHƯA CÓ HẠN".to_string(), c.no_date, "n", "t"))}
            {sum("TỔNG HỒ SƠ".to_string(), c.total, "all", "t")}
        </div>
        <div class="hs-bar">
            <input
                class="hs-in"
                type="search"
                placeholder="🔍 Tìm theo tên hồ sơ…"
                prop:value=move || q.get()
                on:input=move |ev| q.set(event_target_value(&ev))
            />
            {chip("TẤT CẢ", "all")}
            {chip("HẾT HẠN", "r")}
            {chip("SẮP HẾT HẠN", "a")}
            {chip("CÒN HIỆU LỰC", "g")}
            <select class="hs-sel" on:change=move |ev| kind.set(event_target_value(&ev))>
                <option value="">"Loại hồ sơ: Tất cả"</option>
                {kinds.into_iter().map(|k| view! { <option value=k.clone()>{k.clone()}</option> }).collect_view()}
            </select>
        </div>
        <div class="hs-list">
            <div class="hs-cols">
                <span>"STT"</span><span>"DANH MỤC"</span><span>"LOẠI"</span><span>"TẦN SUẤT"</span><span>"HIỆU LỰC ĐẾN"</span><span>"TÌNH TRẠNG"</span><span></span>
            </div>
            {move || {
                let items = shown();
                if items.is_empty() {
                    view! { <p class="hs-empty">"Không có hồ sơ nào khớp bộ lọc."</p> }.into_any()
                } else {
                    items.into_iter().map(|r| row_view(r, show_add(), add)).collect_view().into_any()
                }
            }}
        </div>
        <p class="hs-foot">
            "Thứ tự: hết hạn (lâu nhất trước) → sắp hết hạn → còn hiệu lực. Màu và số ngày do app tính từ cột \"Ngày kết thúc\" theo ngày hôm nay."
        </p>
    }
    .into_any()
}

fn row_view(r: ItemRow, can_add: bool, add: RwSignal<Option<String>>) -> impl IntoView {
    let href = format!("/ho-so/{}", r.key);
    let key = r.key.clone();
    let note = r.note.clone();
    view! {
        <div class=format!("hs-row {}", r.status)>
            <div class="hs-stt">{r.stt.clone()}</div>
            <div class="hs-name">
                <b>{r.name.clone()}</b>
                {(!r.priority.is_empty()).then(|| view! { <span class=format!("hs-pr {}", r.priority_class)>{r.priority.clone()}</span> })}
                {(!note.is_empty()).then(|| view! { <small>{note}</small> })}
            </div>
            <div class="hs-kind"><span class=format!("hs-ty {}", kind_class(&r.kind))>{r.kind.clone()}</span></div>
            <div class="hs-freq">{r.freq.clone()}</div>
            <div class="hs-end">{if r.end.is_empty() { "—".to_string() } else { r.end.clone() }}</div>
            <div class="hs-st"><span class=format!("hs-pill {}", r.status)>{r.label.clone()}</span></div>
            <div class="hs-act">
                <A href=href attr:class="hs-btn fill">"XEM HỒ SƠ ▸"</A>
                {can_add.then(|| view! {
                    <button type="button" class="hs-btn" on:click=move |_| add.set(Some(key.clone()))>"＋ FILE"</button>
                })}
            </div>
        </div>
    }
}

// ================================================================ Cửa sổ thêm file / hồ sơ

/// Khung cửa sổ (nằm giữa màn hình) và tải dữ liệu chọn từ Sheet.
#[component]
fn AddDialog(init: String, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let opts = Resource::new(|| (), |_| hoso_add_options());
    view! {
        <div class="hs-modal" role="dialog" aria-modal="true">
            <div class="hs-dim" on:click=move |_| on_close.run(())></div>
            <div class="hs-dlg">
                <h2>"THÊM FILE / HỒ SƠ"</h2>
                <Suspense fallback=|| view! { <p class="hs-loading">"ĐANG TẢI…"</p> }>
                    {
                        let init = init.clone();
                        move || {
                            let init = init.clone();
                            opts.get().map(move |r| match r {
                                Ok(o) => view! { <AddForm o=o init=init on_close=on_close on_saved=on_saved /> }.into_any(),
                                Err(e) => view! {
                                    <p class="hs-note err" role="alert">{err_text(&e)}</p>
                                    <div class="hs-act2"><button type="button" class="hs-btn" on:click=move |_| on_close.run(())>"ĐÓNG"</button></div>
                                }
                                .into_any(),
                            })
                        }
                    }
                </Suspense>
            </div>
        </div>
    }
}

fn mb_text(bytes: f64) -> String {
    if bytes < 1_048_576.0 {
        format!("{} KB", (bytes / 1024.0).ceil() as u64)
    } else {
        format!("{:.1} MB", bytes / 1_048_576.0).replace('.', ",")
    }
}

#[component]
fn AddForm(o: AddOptions, init: String, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let items = StoredValue::new(o.items.clone());
    let max_mb = o.max_mb;
    let today_iso = Ymd::parse(&o.today).map(|d| d.iso()).unwrap_or_default();
    let preselect = o.items.iter().any(|i| i.key == init).then(|| init.clone()).unwrap_or_default();

    let tab = RwSignal::new(if o.items.is_empty() { "new" } else { "renew" });
    let item_key = RwSignal::new(preselect);
    let file: StoredValue<Option<upload::Picked>, LocalStorage> = StoredValue::new_local(None);
    let file_info = RwSignal::new(None::<(String, f64)>);
    let start = RwSignal::new(today_iso);
    let end = RwSignal::new(String::new());
    let end_touched = RwSignal::new(false);
    let price = RwSignal::new(String::new());
    let new_name = RwSignal::new(String::new());
    let new_kind = RwSignal::new(o.kinds.first().cloned().unwrap_or_default());
    let new_prio = RwSignal::new(o.priorities.first().map(|p| p.label.clone()).unwrap_or_default());
    let new_freq = RwSignal::new(String::new());
    let new_note = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let done = RwSignal::new(false);
    let msg = RwSignal::new(None::<(bool, String)>);

    // Ngày kết thúc gợi ý = ngày bắt đầu + tần suất, cho tới khi người dùng tự sửa ô này.
    Effect::new(move |_| {
        let s = start.get();
        let t = tab.get();
        let key = item_key.get();
        let nf = new_freq.get();
        if end_touched.get_untracked() {
            return;
        }
        let freq = if t == "renew" { items.with_value(|it| it.iter().find(|i| i.key == key).map(|i| i.freq.clone()).unwrap_or_default()) } else { nf };
        if let Some(e) = Ymd::parse(&s).and_then(|d| suggested_end(d, &freq)) {
            end.set(e.iso());
        }
    });

    let selected = move || {
        let key = item_key.get();
        items.with_value(|it| it.iter().find(|i| i.key == key).cloned())
    };

    let plan = move || {
        let size = file_info.get().map(|(n, _)| n).unwrap_or_else(|| "(chưa chọn file)".to_string());
        if tab.get() == "renew" {
            match selected() {
                Some(i) => format!(
                    "Sẽ lưu \"{size}\" vào thư mục {} / {} trên Drive (file cũ giữ nguyên, thành BẢN CŨ), rồi cập nhật dòng của hạng mục này trong Sheet: Ngày bắt đầu, Ngày kết thúc, File (chip Drive mới){}. Các ô khác và công thức không đụng tới.",
                    i.kind, i.name, if price.get().trim().is_empty() { "" } else { ", Đơn giá" }
                ),
                None => "Chọn hạng mục cần gia hạn để xem app sẽ làm gì.".to_string(),
            }
        } else {
            format!(
                "Sẽ tạo thư mục {} / {} (nếu chưa có), lưu \"{size}\" vào đó và thêm một dòng mới ở cuối Sheet (STT tự tăng). Ô Tình trạng do công thức của Sheet tự tính.",
                new_kind.get(), if new_name.get().trim().is_empty() { "(tên hạng mục)".to_string() } else { new_name.get() }
            )
        }
    };

    let submit = move |_| {
        if busy.get_untracked() {
            return;
        }
        let renew = tab.get_untracked() == "renew";
        let Some((fname, size)) = file_info.get_untracked() else {
            msg.set(Some((false, "Chưa chọn file.".into())));
            return;
        };
        if size > (max_mb as f64) * 1_048_576.0 {
            msg.set(Some((false, format!("File lớn hơn {max_mb} MB."))));
            return;
        }
        let name = if renew {
            match selected() {
                Some(i) => i.name,
                None => {
                    msg.set(Some((false, "Chưa chọn hạng mục.".into())));
                    return;
                }
            }
        } else {
            let n = new_name.get_untracked();
            if n.trim().is_empty() {
                msg.set(Some((false, "Chưa nhập tên hạng mục.".into())));
                return;
            }
            n
        };
        if start.get_untracked().is_empty() || end.get_untracked().is_empty() {
            msg.set(Some((false, "Chưa nhập đủ ngày bắt đầu và ngày kết thúc.".into())));
            return;
        }
        let Some(picked) = file.get_value() else { return };
        let meta = upload::Meta {
            mode: if renew { "renew" } else { "new" }.to_string(),
            file_name: fname,
            start: start.get_untracked(),
            end: end.get_untracked(),
            price: price.get_untracked(),
            key: item_key.get_untracked(),
            name,
            kind: new_kind.get_untracked(),
            priority: new_prio.get_untracked(),
            freq: new_freq.get_untracked(),
            note: new_note.get_untracked(),
        };
        busy.set(true);
        msg.set(None);
        spawn_local(async move {
            let res = upload::send(&picked, &meta).await;
            busy.set(false);
            match res {
                Ok((true, m, _)) => {
                    msg.set(Some((true, m)));
                    done.set(true);
                    on_saved.run(());
                }
                Ok((false, m, _)) => msg.set(Some((false, m))),
                Err(m) => msg.set(Some((false, m))),
            }
        });
    };

    let picker = view! {
        <label>"FILE"</label>
        <div class="hs-drop">
            <input
                type="file"
                accept=".pdf,.png,.jpg,.jpeg,.gif,.webp,.doc,.docx,.xls,.xlsx,image/*"
                on:change=move |ev| {
                    if let Some((p, n, s)) = upload::pick(ev) {
                        file.set_value(Some(p));
                        file_info.set(Some((n, s)));
                        msg.set(None);
                    }
                }
            />
            <div class="hs-foot" style="margin-top:6px">
                {move || match file_info.get() {
                    Some((n, s)) => format!("📎 {n} · {}", mb_text(s)),
                    None => format!("PDF, ảnh, Word, Excel · tối đa {max_mb} MB. Trên điện thoại có thể chụp ảnh trực tiếp."),
                }}
            </div>
        </div>
    };
    let dates = view! {
        <label>"NGÀY BẮT ĐẦU"</label>
        <input class="hs-in short" type="date" prop:value=move || start.get() on:input=move |ev| start.set(event_target_value(&ev)) />
        <label>"NGÀY KẾT THÚC"</label>
        <div>
            <input
                class="hs-in short"
                type="date"
                prop:value=move || end.get()
                on:input=move |ev| {
                    end_touched.set(true);
                    end.set(event_target_value(&ev));
                }
            />
            <span class="hs-foot" style="margin-left:8px">{move || if end_touched.get() { "(đã sửa tay)" } else { "(tự tính theo tần suất, sửa được)" }}</span>
        </div>
        <label>"ĐƠN GIÁ (nếu có)"</label>
        <input class="hs-in short" type="text" inputmode="numeric" placeholder="3.200.000" prop:value=move || price.get() on:input=move |ev| price.set(event_target_value(&ev)) />
    };

    view! {
        <p class="hs-sub">"Chọn hạng mục có sẵn để gia hạn / thêm file, hoặc tạo hạng mục mới."</p>
        <div class="hs-tabs">
            <button type="button" class=move || format!("hs-tab{}", if tab.get() == "renew" { " on" } else { "" }) on:click=move |_| tab.set("renew")>
                "GIA HẠN / THÊM FILE"
            </button>
            <button type="button" class=move || format!("hs-tab{}", if tab.get() == "new" { " on" } else { "" }) on:click=move |_| tab.set("new")>
                "HẠNG MỤC MỚI"
            </button>
        </div>
        <div class="hs-fg">
            {move || if tab.get() == "renew" {
                view! {
                    <label>"HẠNG MỤC"</label>
                    <select class="hs-sel" prop:value=move || item_key.get() on:change=move |ev| item_key.set(event_target_value(&ev))>
                        <option value="">"— chọn hạng mục —"</option>
                        {items.with_value(|it| it.iter().map(|i| {
                            let selected = i.key == item_key.get_untracked();
                            view! { <option value=i.key.clone() selected=selected>{format!("{} › {}", i.kind, i.name)}</option> }
                        }).collect_view())}
                    </select>
                    {move || selected().map(|i| view! {
                        <label>"HIỆU LỰC HIỆN TẠI"</label>
                        <span>{if i.end.is_empty() { "chưa có hạn".to_string() } else { format!("đến {} · tần suất {}", i.end, if i.freq.is_empty() { "—".to_string() } else { i.freq }) }}</span>
                    })}
                }
                .into_any()
            } else {
                let kinds = o.kinds.clone();
                let prios = o.priorities.clone();
                let freqs = o.freqs.clone();
                view! {
                    <label>"LOẠI HỒ SƠ"</label>
                    <select class="hs-sel" prop:value=move || new_kind.get() on:change=move |ev| new_kind.set(event_target_value(&ev))>
                        {kinds.into_iter().map(|k| view! { <option value=k.clone()>{k.clone()}</option> }).collect_view()}
                    </select>
                    <label>"TÊN HẠNG MỤC"</label>
                    <input class="hs-in" type="text" maxlength="100" placeholder="VD: Hệ thống PCCC" prop:value=move || new_name.get() on:input=move |ev| new_name.set(event_target_value(&ev)) />
                    {(!prios.is_empty()).then(move || view! {
                        <label>"MỨC ĐỘ ƯU TIÊN"</label>
                        <select class="hs-sel" prop:value=move || new_prio.get() on:change=move |ev| new_prio.set(event_target_value(&ev))>
                            {prios.into_iter().map(|p| view! { <option value=p.label.clone()>{p.label.clone()}</option> }).collect_view()}
                        </select>
                    })}
                    <label>"TẦN SUẤT"</label>
                    <div>
                        <input class="hs-in short" type="text" list="hs-freqs" placeholder="VD: 1 năm" prop:value=move || new_freq.get() on:input=move |ev| new_freq.set(event_target_value(&ev)) />
                        <datalist id="hs-freqs">{freqs.into_iter().map(|f| view! { <option value=f.clone()></option> }).collect_view()}</datalist>
                    </div>
                }
                .into_any()
            }}
            {dates}
            {move || (tab.get() == "new").then(|| view! {
                <label>"GHI CHÚ"</label>
                <input class="hs-in" type="text" prop:value=move || new_note.get() on:input=move |ev| new_note.set(event_target_value(&ev)) />
            })}
            {picker}
        </div>
        <div class="hs-plan">{plan}</div>
        {move || msg.get().map(|(ok, m)| view! { <p class=if ok { "hs-note ok" } else { "hs-note err" } role="alert">{m}</p> })}
        <div class="hs-act2">
            <button type="button" class="hs-btn" on:click=move |_| on_close.run(())>{move || if done.get() { "ĐÓNG" } else { "HỦY" }}</button>
            {move || (!done.get()).then(|| view! {
                <button type="button" class="hs-btn fill" prop:disabled=move || busy.get() on:click=submit>
                    {move || if busy.get() { "ĐANG TẢI LÊN…" } else { "LƯU VÀO SHEET & DRIVE" }}
                </button>
            })}
        </div>
    }
}

// ================================================================ Xem một hạng mục

#[component]
pub fn HoSoItemPage() -> impl IntoView {
    view! { <Protected><ItemInner /></Protected> }
}

#[component]
fn ItemInner() -> impl IntoView {
    let params = use_params_map();
    let version = RwSignal::new(0u32);
    let detail = Resource::new(
        move || (params.read().get("key").unwrap_or_default(), version.get()),
        |(k, _)| async move { hoso_item(k).await },
    );
    let add = RwSignal::new(None::<String>);
    view! {
        <Suspense fallback=|| view! { <p class="hs-loading">"ĐANG TẢI HỒ SƠ…"</p> }>
            {move || detail.get().map(|r| match r {
                Ok(d) => view! { <ItemBody d=d add=add /> }.into_any(),
                Err(e) => view! {
                    <p class="hs-note err" role="alert">{err_text(&e)}</p>
                    <A href="/ho-so" attr:class="hs-btn fill">"« QUAY LẠI DANH SÁCH"</A>
                }
                .into_any(),
            })}
        </Suspense>
        {move || add.get().map(|k| view! {
            <AddDialog
                init=k
                on_close=Callback::new(move |_| add.set(None))
                on_saved=Callback::new(move |_| version.update(|n| *n += 1))
            />
        })}
    }
}

#[component]
fn ItemBody(d: ItemDetail, add: RwSignal<Option<String>>) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    let files = StoredValue::new(d.files.clone());
    let sel = RwSignal::new(d.files.first().map(|f| f.id.clone()));
    let key = d.row.key.clone();
    let can_add = d.can_add;
    let show_add = move || can_add && feature_visible(features, Some("hoso.add"));
    let r = d.row.clone();
    let current = StoredValue::new(
        move || sel.get().and_then(|id| files.with_value(|fs| fs.iter().find(|f| f.id == id).cloned())),
    );

    let tree = d
        .tree
        .clone()
        .into_iter()
        .map(|k| {
            let count = format!("{} hạng mục", k.items.len());
            let items = k
                .items
                .into_iter()
                .map(|i| {
                    let cls = if i.key == key { "lv2 on" } else { "lv2" };
                    let href = format!("/ho-so/{}", i.key);
                    let dot = format!("hs-dot {}", i.status);
                    let name = i.name;
                    view! {
                        <A href=href attr:class=cls>
                            <i class=dot></i>
                            {name}
                        </A>
                    }
                })
                .collect_view();
            view! {
                <div class="lv1"><span>{k.kind}</span><span class="hs-cnt">{count}</span></div>
                {items}
            }
        })
        .collect_view();

    let file_rows = d
        .files
        .iter()
        .map(|f| {
            let id = f.id.clone();
            let id2 = f.id.clone();
            view! {
                <button type="button" class=move || format!("hs-fr{}", if sel.get().as_deref() == Some(id.as_str()) { " on" } else { "" }) on:click=move |_| sel.set(Some(id2.clone()))>
                    <span>"📄"</span>
                    <span class="nm">{f.name.clone()}</span>
                    {if f.current { view! { <span class="hs-bd">"HIỆN HÀNH"</span> }.into_any() } else { view! { <span class="hs-bd o">"BẢN CŨ"</span> }.into_any() }}
                    <span class="mt">{format!("{} · {}", f.modified, f.size)}</span>
                </button>
            }
        })
        .collect_view();

    let money = if r.price.is_empty() { "—".to_string() } else { format!("{} đ", r.price) };
    let validity = match (r.start.is_empty(), r.end.is_empty()) {
        (_, true) => "chưa có hạn".to_string(),
        (true, false) => format!("đến {}", r.end),
        (false, false) => format!("{} → {}", r.start, r.end),
    };
    let key_for_add = d.row.key.clone();

    view! {
        <div class="hs-two">
            <div class="hs-tree">
                <div class="hs-tt">"THƯ MỤC HỒ SƠ"</div>
                {tree}
                <p class="hs-foot" style="padding:0 8px">"Chấm màu = tình trạng hạn của hạng mục (lấy từ Sheet). Hạng mục hết hạn nằm lên đầu."</p>
            </div>
            <div>
                <div class="hs-bar2">
                    <A href="/ho-so" attr:class="hs-btn fill">"« QUAY LẠI DANH SÁCH"</A>
                    {move || current.with_value(|c| c()).filter(|f| f.viewable).map(|f| view! {
                        <a class="hs-btn" rel="external" target="_blank" href=format!("/ho-so/tep/{}", f.id)>"MỞ TOÀN MÀN HÌNH ↗"</a>
                    })}
                    {move || current.with_value(|c| c()).map(|f| view! {
                        <a class="hs-btn" rel="external" download="" href=format!("/ho-so/tep/{}?dl=1", f.id)>"TẢI FILE ⬇"</a>
                    })}
                    {move || show_add().then(|| {
                        let k = key_for_add.clone();
                        view! { <button type="button" class="hs-btn" on:click=move |_| add.set(Some(k.clone()))>"＋ FILE / GIA HẠN"</button> }
                    })}
                </div>
                <div class="hs-crumb">
                    <span>"HỒ SƠ KỸ THUẬT › "<b>{r.kind.clone()}</b>" › "<b>{r.name.clone()}</b></span>
                    <span class=format!("hs-pill {}", r.status)>{r.label.clone()}</span>
                </div>
                <div class="hs-kv">
                    <b>"DANH MỤC"</b><span>{r.name.clone()}</span>
                    <b>"LOẠI · MỨC ĐỘ"</b>
                    <span>
                        <span class=format!("hs-ty {}", kind_class(&r.kind))>{r.kind.clone()}</span>
                        " "
                        {(!r.priority.is_empty()).then(|| view! { <span class=format!("hs-pr {}", r.priority_class)>{r.priority.clone()}</span> })}
                    </span>
                    <b>"HIỆU LỰC"</b><span>{format!("{validity}{}", if r.freq.is_empty() { String::new() } else { format!(" · tần suất {}", r.freq) })}</span>
                    <b>"ĐƠN GIÁ"</b><span>{money}</span>
                    {(!r.note.is_empty()).then(|| view! { <b>"GHI CHÚ"</b><span>{r.note.clone()}</span> })}
                    <b>"THƯ MỤC DRIVE"</b><span>{d.folder_path.clone()}</span>
                </div>
                {d.notice.clone().map(|n| view! { <div class="hs-note warn">{n}</div> })}
                {(!d.files.is_empty()).then(|| view! { <div class="hs-flist">{file_rows}</div> })}
                {move || current.with_value(|c| c()).map(|f| if f.viewable {
                    view! {
                        <iframe class="hs-frame" title=f.name.clone() src=format!("/ho-so/tep/{}", f.id)></iframe>
                        <p class="hs-foot">"Nếu điện thoại không hiện PDF trong khung, bấm MỞ TOÀN MÀN HÌNH hoặc TẢI FILE."</p>
                    }
                    .into_any()
                } else {
                    view! { <div class="hs-noview">"Định dạng này không xem trực tiếp trong app được. Bấm TẢI FILE để mở bằng ứng dụng trên máy."</div> }.into_any()
                })}
            </div>
        </div>
    }
}
