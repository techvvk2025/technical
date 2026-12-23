//! Cửa sổ "Thêm file / hồ sơ".

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::components::toast::Toasts;
use crate::components::ui::DateInput;
use crate::ho_so::api::*;
use crate::ho_so::logic::{suggested_end, too_large_text, Ymd};
use crate::ho_so::upload;
use super::khung::err_text;

/// Khung cửa sổ (nằm giữa màn hình) và tải dữ liệu chọn từ Sheet.
#[component]
pub(super) fn AddDialog(init: String, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let opts = Resource::new(|| (), |_| hoso_add_options());
    view! {
        <div class="hs-modal" role="dialog" aria-modal="true">
            <div class="hs-dim" on:click=move |_| on_close.run(())></div>
            <div class="hs-dlg">
                <h2>"Thêm file / hồ sơ"</h2>
                <Suspense fallback=|| view! { <p class="hs-loading">"Đang tải…"</p> }>
                    {
                        let init = init.clone();
                        move || {
                            let init = init.clone();
                            opts.get().map(move |r| match r {
                                Ok(o) => view! { <AddForm o=o init=init on_close=on_close on_saved=on_saved /> }.into_any(),
                                Err(e) => view! {
                                    <p class="hs-note err" role="alert">{err_text(&e)}</p>
                                    <div class="hs-act2"><button type="button" class="hs-btn" on:click=move |_| on_close.run(())>"Đóng"</button></div>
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

    let (can_renew, can_new) = (o.can_renew, o.can_new);
    let tab = RwSignal::new(if can_new && (o.items.is_empty() || !can_renew) { "new" } else { "renew" });
    let item_key = RwSignal::new(preselect);
    let file: StoredValue<Option<upload::Picked>, LocalStorage> = StoredValue::new_local(None);
    let file_info = RwSignal::new(None::<(String, f64)>);
    let start = RwSignal::new(today_iso);
    let end = RwSignal::new(String::new());
    let end_touched = RwSignal::new(false);
    // Ngày kết thúc app vừa gợi ý: ô khác giá trị này nghĩa là người dùng đã tự sửa
    let suggested = StoredValue::new(String::new());
    let price = RwSignal::new(String::new());
    let new_name = RwSignal::new(String::new());
    let new_kind = RwSignal::new(o.kinds.first().cloned().unwrap_or_default());
    let new_prio = RwSignal::new(o.priorities.first().map(|p| p.label.clone()).unwrap_or_default());
    let new_freq = RwSignal::new(String::new());
    let new_note = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let toasts = expect_context::<Toasts>();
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
            suggested.set_value(e.iso());
            end.set(e.iso());
        }
    });
    Effect::new(move |_| {
        if end.get() != suggested.get_value() {
            end_touched.set(true);
        }
    });

    let selected = move || {
        let key = item_key.get();
        items.with_value(|it| it.iter().find(|i| i.key == key).cloned())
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
        // giới hạn không hiện trên giao diện; chỉ báo khi bấm Lưu (cùng câu với server)
        if size > (max_mb as f64) * 1_048_576.0 {
            msg.set(Some((false, too_large_text(max_mb))));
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
            let res = upload::send(&picked, &meta, max_mb).await;
            busy.set(false);
            match res {
                Ok((true, m, _)) => {
                    // Lưu xong là đóng form; dải "Đang đưa lên Google" ở trang cho biết phần còn lại
                    toasts.push(true, m);
                    on_saved.run(());
                    on_close.run(());
                }
                Ok((false, m, _)) => msg.set(Some((false, m))),
                Err(m) => msg.set(Some((false, m))),
            }
        });
    };

    let picker = view! {
        <label>"File *"</label>
        <div class="hs-file">
            <label class="hs-btn hs-chon">
                "Chọn file / chụp ảnh"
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
            </label>
            {move || file_info.get().map(|(n, s)| view! { <span class="hs-fname">{format!("{n} · {}", mb_text(s))}</span> })}
        </div>
    };
    // Hai ô ngày xếp 2 cột trên điện thoại (`.hs-doi`, `.hs-o` chỉ có tác dụng ở màn hình hẹp).
    let dates = view! {
        <div class="hs-doi">
            <div class="hs-o">
                <label for="hs-bat-dau">"Ngày bắt đầu *"</label>
                <div class="hs-ngay"><DateInput value=start id="hs-bat-dau" /></div>
            </div>
            <div class="hs-o">
                <label for="hs-ket-thuc">"Ngày kết thúc *"</label>
                <div class="hs-ngay"><DateInput value=end id="hs-ket-thuc" /></div>
            </div>
        </div>
    };
    let price_box = move || view! {
        <div class="hs-o">
            <label for="hs-gia">"Đơn giá"</label>
            <input id="hs-gia" class="hs-in short" type="text" inputmode="numeric" placeholder="3.200.000" prop:value=move || price.get() on:input=move |ev| price.set(event_target_value(&ev)) />
        </div>
    };

    view! {
        <div class="hs-tabs">
            {can_renew.then(|| view! {
                <button type="button" class=move || format!("hs-tab{}", if tab.get() == "renew" { " on" } else { "" }) on:click=move |_| tab.set("renew")>
                    "Gia hạn / thêm file"
                </button>
            })}
            {can_new.then(|| view! {
                <button type="button" class=move || format!("hs-tab{}", if tab.get() == "new" { " on" } else { "" }) on:click=move |_| tab.set("new")>
                    "Hạng mục mới"
                </button>
            })}
        </div>
        <div class="hs-fg">
            {move || if tab.get() == "renew" {
                view! {
                    <label>"Hạng mục *"</label>
                    <select class="hs-sel" prop:value=move || item_key.get() on:change=move |ev| item_key.set(event_target_value(&ev))>
                        <option value="">"— chọn hạng mục —"</option>
                        {items.with_value(|it| it.iter().map(|i| {
                            let selected = i.key == item_key.get_untracked();
                            view! { <option value=i.key.clone() selected=selected>{format!("{} › {}", i.kind, i.name)}</option> }
                        }).collect_view())}
                    </select>
                    {move || selected().map(|i| view! {
                        <label>"Hiệu lực hiện tại"</label>
                        <span>{if i.end.is_empty() { "chưa có hạn".to_string() } else { format!("đến {} · tần suất {}", i.end, if i.freq.is_empty() { "—".to_string() } else { i.freq }) }}</span>
                    })}
                }
                .into_any()
            } else {
                let kinds = o.kinds.clone();
                let prios = o.priorities.clone();
                let freqs = o.freqs.clone();
                view! {
                    <label>"Loại hồ sơ *"</label>
                    <select class="hs-sel" prop:value=move || new_kind.get() on:change=move |ev| new_kind.set(event_target_value(&ev))>
                        {kinds.into_iter().map(|k| view! { <option value=k.clone()>{k.clone()}</option> }).collect_view()}
                    </select>
                    {(!prios.is_empty()).then(move || view! {
                        <label>"Mức độ ưu tiên"</label>
                        <select class="hs-sel" prop:value=move || new_prio.get() on:change=move |ev| new_prio.set(event_target_value(&ev))>
                            {prios.into_iter().map(|p| view! { <option value=p.label.clone()>{p.label.clone()}</option> }).collect_view()}
                        </select>
                    })}
                    <label>"Tên hạng mục *"</label>
                    <input class="hs-in" type="text" maxlength="100" placeholder="VD: Hệ thống PCCC" prop:value=move || new_name.get() on:input=move |ev| new_name.set(event_target_value(&ev)) />
                    <div class="hs-doi">
                        <div class="hs-o">
                            <label for="hs-tan-suat">"Tần suất"</label>
                            <div>
                                <input id="hs-tan-suat" class="hs-in short" type="text" list="hs-freqs" placeholder="VD: 1 năm" prop:value=move || new_freq.get() on:input=move |ev| new_freq.set(event_target_value(&ev)) />
                                <datalist id="hs-freqs">{freqs.into_iter().map(|f| view! { <option value=f.clone()></option> }).collect_view()}</datalist>
                            </div>
                        </div>
                        {price_box()}
                    </div>
                }
                .into_any()
            }}
            {dates}
            {move || (tab.get() == "renew").then(price_box)}
            {move || (tab.get() == "new").then(|| view! {
                <label>"Ghi chú"</label>
                <input class="hs-in" type="text" prop:value=move || new_note.get() on:input=move |ev| new_note.set(event_target_value(&ev)) />
            })}
            {picker}
        </div>
        {move || msg.get().map(|(ok, m)| view! { <p class=if ok { "hs-note ok" } else { "hs-note err" } role="alert">{m}</p> })}
        <div class="hs-act2">
            <button type="button" class="hs-btn" on:click=move |_| on_close.run(())>"Hủy"</button>
            <button type="button" class="hs-btn fill" prop:disabled=move || busy.get() on:click=submit>
                {move || if busy.get() { "Đang lưu…" } else { "Lưu" }}
            </button>
        </div>
    }
}

// ================================================================ Xem một hạng mục
