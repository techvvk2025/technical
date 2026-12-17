use leptos::prelude::window;

/// Chuyển trang và tải lại toàn bộ (không phải chuyển trang trong ứng dụng).
/// Dùng sau khi đăng nhập/đăng xuất để mọi trạng thái người dùng được nạp mới. Chỉ gọi phía trình duyệt.
pub fn hard_navigate(path: &str) {
    let _ = window().location().set_href(path);
}

/// Giới hạn kích thước file nhập (khớp với giới hạn ở server).
pub const MAX_FILE_BYTES: f64 = 500_000.0;

/// Đọc file vừa được chọn trong ô `<input type="file">` đã phát sinh sự kiện `ev`.
/// Kết quả (tên file, nội dung văn bản UTF-8) được trả qua `on_done`.
/// Chỉ có tác dụng trên trình duyệt; phía server hàm này không làm gì.
pub fn read_chosen_file(
    ev: leptos::ev::Event,
    on_done: impl FnOnce(Result<Option<(String, String)>, String>) + 'static,
) {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen_futures::JsFuture;

        let input = leptos::prelude::event_target::<web_sys::HtmlInputElement>(&ev);
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            on_done(Ok(None));
            return;
        };
        let name = file.name();
        if file.size() > MAX_FILE_BYTES {
            on_done(Err(format!(
                "File quá lớn (tối đa {} KB). Hãy kiểm tra lại: file nhập chỉ nên chứa bảng dữ liệu.",
                (MAX_FILE_BYTES / 1000.0) as u32
            )));
            return;
        }
        leptos::task::spawn_local(async move {
            let result = match JsFuture::from(file.text()).await {
                Ok(value) => match value.as_string() {
                    Some(text) => Ok(Some((name, text))),
                    None => Err("Không đọc được nội dung file.".to_string()),
                },
                Err(_) => Err("Không đọc được file. Hãy thử lưu lại dạng CSV UTF-8.".to_string()),
            };
            on_done(result);
        });
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (ev, on_done);
    }
}

/// Đánh dấu trang đã hydrate xong (CSS dùng để tắt thanh tải lúc khởi động). Chỉ chạy trên trình duyệt.
pub fn mark_hydrated() {
    #[cfg(feature = "hydrate")]
    {
        if let Some(root) = leptos::prelude::document().document_element() {
            let _ = root.set_attribute("data-hydrated", "1");
        }
    }
}

/// Hiện băng "Tải lại trang" cố định ở đáy màn hình sau khi ứng dụng bị panic.
/// Dùng DOM thuần, không closure Rust (sau panic module WASM không còn chạy được). Không được panic ở đây.
/// `rel="external"` để bộ định tuyến của Leptos không chặn cú bấm (nếu không link chỉ "chuyển trang" trong ứng dụng đã chết).
pub fn show_crash_banner() {
    #[cfg(feature = "hydrate")]
    {
        let doc = leptos::prelude::document();
        if doc.get_element_by_id("crash-banner").is_some() {
            return;
        }
        if let Some(root) = doc.document_element() {
            let _ = root.set_attribute("data-hydrated", "error");
        }
        if let (Ok(el), Some(body)) = (doc.create_element("div"), doc.body()) {
            let _ = el.set_attribute("id", "crash-banner");
            let _ = el.set_attribute("class", "crash-banner");
            let _ = el.set_attribute("role", "alert");
            el.set_inner_html(
                "Ứng dụng gặp lỗi hoặc vừa được cập nhật. <a href=\"\" rel=\"external\">Tải lại trang</a>",
            );
            let _ = body.append_child(&el);
        }
    }
}

/// Cuộn phần tử đầu tiên khớp `selector` vào khung nhìn (dùng cho thông báo lỗi trong hộp thoại dài).
pub fn scroll_into_view(selector: &str) {
    #[cfg(feature = "hydrate")]
    {
        if let Ok(Some(el)) = leptos::prelude::document().query_selector(selector) {
            el.scroll_into_view_with_bool(false);
        }
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = selector;
    }
}

/// Bottom edge (px from the viewport top) of the phone top bar `header.mobile-top-bar`; 0 when it is hidden (>= 768px),
/// missing, or scrolled out of view. Browser only; on the server it is always 0.
pub fn top_bar_bottom() -> f64 {
    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::JsCast;
        if let Ok(Some(el)) = leptos::prelude::document().query_selector("header.mobile-top-bar") {
            if let Ok(el) = el.dyn_into::<web_sys::HtmlElement>() {
                if el.offset_height() > 0 {
                    let bottom = f64::from(el.offset_top() + el.offset_height()) - window().scroll_y().unwrap_or(0.0);
                    return bottom.max(0.0);
                }
            }
        }
    }
    0.0
}

/// Copies `text` to the system clipboard and reports the outcome through `done(true|false)`.
/// `false` when the browser has no clipboard API (plain http, old browser) or refuses the write. Nothing is logged.
/// The Clipboard bindings of web-sys are unstable, so the call goes through `Reflect`. Server side: `done(false)`.
pub fn copy_text(text: &str, done: impl FnOnce(bool) + 'static) {
    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::{JsCast, JsValue};
        use web_sys::js_sys::{Function, Promise, Reflect};

        let write = || -> Option<Promise> {
            let navigator = Reflect::get(&window(), &JsValue::from_str("navigator")).ok()?;
            let clipboard = Reflect::get(&navigator, &JsValue::from_str("clipboard")).ok()?;
            if clipboard.is_undefined() || clipboard.is_null() {
                return None;
            }
            let write_text: Function = Reflect::get(&clipboard, &JsValue::from_str("writeText")).ok()?.dyn_into().ok()?;
            write_text.call1(&clipboard, &JsValue::from_str(text)).ok()?.dyn_into::<Promise>().ok()
        };
        match write() {
            Some(promise) => leptos::task::spawn_local(async move {
                done(wasm_bindgen_futures::JsFuture::from(promise).await.is_ok());
            }),
            None => done(false),
        }
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = text;
        done(false);
    }
}

/// Selects the whole text of the first element matching `selector` (so the user can copy by hand).
pub fn select_text(selector: &str) {
    #[cfg(feature = "hydrate")]
    {
        if let Ok(Some(el)) = leptos::prelude::document().query_selector(selector) {
            if let Ok(Some(selection)) = window().get_selection() {
                let _ = selection.select_all_children(&el);
            }
        }
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = selector;
    }
}
