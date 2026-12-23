//! Cửa sổ "Thêm hướng dẫn" (Tên * · Nhóm * · Mã thiết bị · Phiên bản · Ghi chú · File *) và "+ File" (file mới cho một
//! hướng dẫn có sẵn). Gửi `POST /ho-so/huong-dan/them`; Ngày cập nhật = ngày lưu (server ghi).

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::components::toast::Toasts;
use crate::ho_so::api::*;
use crate::ho_so::giao_dien::khung::err_text;
use crate::ho_so::logic::{fold, too_large_text, MAX_UPLOAD_BYTES};
use crate::ho_so::upload;

/// Cửa sổ đang mở: thêm hướng dẫn mới, hoặc thêm file cho hướng dẫn `HdRow`.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Mo {
    Moi,
    File(HdRow),
}

#[component]
pub(super) fn ThemHuongDan(mo: Mo, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let title = match &mo { Mo::Moi => "Thêm hướng dẫn", Mo::File(_) => "Thêm file hướng dẫn" };
    let body = match mo {
        Mo::Moi => {
            let opts = Resource::new(|| (), |_| hoso_hd_options());
            view! {
                <Suspense fallback=|| view! { <p class="hs-loading">"Đang tải…"</p> }>
                    {move || opts.get().map(|r| match r {
                        Ok(o) => view! { <Form o=Some(o) row=None on_close=on_close on_saved=on_saved /> }.into_any(),
                        Err(e) => view! {
                            <p class="hs-note err" role="alert">{err_text(&e)}</p>
                            <div class="hd-act2"><button type="button" class="hd-btn" on:click=move |_| on_close.run(())>"Đóng"</button></div>
                        }
                        .into_any(),
                    })}
                </Suspense>
            }
            .into_any()
        }
        Mo::File(r) => view! { <Form o=None row=Some(r) on_close=on_close on_saved=on_saved /> }.into_any(),
    };
    view! {
        <div class="hs-modal hd" role="dialog" aria-modal="true">
            <div class="hs-dim" on:click=move |_| on_close.run(())></div>
            <div class="hs-dlg hd-dlg">
                <h2>{title}</h2>
                {body}
            </div>
        </div>
    }
}

/// `o` có = hướng dẫn mới; `row` có = thêm file cho hướng dẫn đó.
#[component]
fn Form(o: Option<HdOptions>, row: Option<HdRow>, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let is_new = row.is_none();
    let max_mb = o.as_ref().map(|o| o.max_mb).unwrap_or(MAX_UPLOAD_BYTES / 1_048_576);
    let groups = o.as_ref().map(|o| o.groups.clone()).unwrap_or_default();
    let devices = StoredValue::new(o.map(|o| o.devices).unwrap_or_default());
    let key = StoredValue::new(row.as_ref().map(|r| r.key.clone()).unwrap_or_default());
    let name = RwSignal::new(row.as_ref().map(|r| r.name.clone()).unwrap_or_default());
    let group = RwSignal::new(String::new());
    let device = RwSignal::new(String::new());
    let version = RwSignal::new(row.as_ref().map(|r| r.version.clone()).unwrap_or_default());
    let note = RwSignal::new(String::new());
    let file: StoredValue<Option<upload::Picked>, LocalStorage> = StoredValue::new_local(None);
    let file_info = RwSignal::new(None::<(String, f64)>);
    let busy = RwSignal::new(false);
    let toasts = expect_context::<Toasts>();
    let msg = RwSignal::new(None::<(bool, String)>);

    let submit = move |_| {
        if busy.get_untracked() {
            return;
        }
        let n = name.get_untracked();
        if is_new && n.trim().is_empty() {
            msg.set(Some((false, "Chưa nhập tên hướng dẫn.".into())));
            return;
        }
        if is_new && group.get_untracked().is_empty() {
            msg.set(Some((false, "Chưa chọn nhóm.".into())));
            return;
        }
        let Some((fname, size)) = file_info.get_untracked() else {
            msg.set(Some((false, "Chưa chọn file.".into())));
            return;
        };
        // giới hạn chỉ báo khi bấm Lưu (cùng câu với server)
        if size > (max_mb as f64) * 1_048_576.0 {
            msg.set(Some((false, too_large_text(max_mb))));
            return;
        }
        let Some(picked) = file.get_value() else { return };
        let fields: Vec<(&'static str, String)> = vec![
            ("mode", if is_new { "new" } else { "file" }.to_string()),
            ("file_name", fname),
            ("key", key.get_value()),
            ("name", n),
            ("group", group.get_untracked()),
            ("device", device.get_untracked()),
            ("version", version.get_untracked()),
            ("note", note.get_untracked()),
        ];
        busy.set(true);
        msg.set(None);
        spawn_local(async move {
            let pairs: Vec<(&str, &str)> = fields.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let res = upload::send_fields("/ho-so/huong-dan/them", &pairs, &picked, max_mb).await;
            busy.set(false);
            match res {
                Ok((true, m, _)) => {
                    // Lưu xong là đóng form; dải "Đang đưa lên Google" ở trang cho biết phần còn lại
                    toasts.push(true, m);
                    on_saved.run(());
                    on_close.run(());
                }
                Ok((false, m, _)) | Err(m) => msg.set(Some((false, m))),
            }
        });
    };

    // Mã thiết bị: thiết bị của nhóm đang chọn (chưa chọn nhóm = mọi thiết bị).
    let device_opts = move || {
        let g = fold(&group.get());
        devices.with_value(|ds| {
            ds.iter()
                .filter(|d| g.is_empty() || fold(&d.group) == g)
                .map(|d| view! { <option value=d.code.clone()>{format!("{} · {}", d.code, d.name)}</option> })
                .collect_view()
        })
    };

    let fields = if is_new {
        view! {
            <label for="hd-ten">"Tên hướng dẫn *"</label>
            <input id="hd-ten" class="hd-in" type="text" maxlength="150" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
            <label for="hd-nhom">"Nhóm *"</label>
            <select
                id="hd-nhom"
                class="hd-in"
                on:change=move |ev| {
                    group.set(event_target_value(&ev));
                    device.set(String::new());
                }
            >
                <option value="">"— chọn nhóm —"</option>
                {groups.into_iter().map(|g| view! { <option value=g.clone()>{g.clone()}</option> }).collect_view()}
            </select>
            <label for="hd-tb">"Mã thiết bị"</label>
            <select id="hd-tb" class="hd-in" prop:value=move || device.get() on:change=move |ev| device.set(event_target_value(&ev))>
                <option value="">"— không chọn —"</option>
                {device_opts}
            </select>
        }
        .into_any()
    } else {
        view! {
            <label>"Hướng dẫn"</label>
            <b class="hd-ro">{move || name.get()}</b>
        }
        .into_any()
    };

    view! {
        <div class="hd-fg">
            {fields}
            <label for="hd-pb">"Phiên bản"</label>
            <input id="hd-pb" class="hd-in hd-short" type="text" maxlength="30" placeholder="VD: v1" prop:value=move || version.get() on:input=move |ev| version.set(event_target_value(&ev)) />
            {is_new.then(|| view! {
                <label for="hd-gc">"Ghi chú"</label>
                <input id="hd-gc" class="hd-in" type="text" maxlength="300" prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev)) />
            })}
            <label>"File *"</label>
            <div class="hd-file">
                <label class="hd-btn hd-pick">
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
                {move || file_info.get().map(|(n, _)| view! { <span class="hd-fname">{n}</span> })}
            </div>
        </div>
        {move || msg.get().map(|(ok, m)| view! { <p class=if ok { "hs-note ok" } else { "hs-note err" } role="alert">{m}</p> })}
        <div class="hd-act2">
            <button type="button" class="hd-btn" on:click=move |_| on_close.run(())>"Hủy"</button>
            <button type="button" class="hd-btn fill" prop:disabled=move || busy.get() on:click=submit>
                {move || if busy.get() { "Đang lưu…" } else { "Lưu" }}
            </button>
        </div>
    }
}
