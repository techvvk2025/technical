//! Cửa sổ "Thêm file / hồ sơ".

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::ho_so::api::*;
use crate::ho_so::logic::{suggested_end, Ymd};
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
