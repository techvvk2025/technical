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

/// Why a chosen key file was not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickError {
    /// The file name does not end with the wanted extension (case-insensitive).
    WrongType,
    /// Bigger than `max_bytes`.
    TooLarge,
    Unreadable,
}

/// A file chosen in an `<input type="file">`: name, size in bytes and UTF-8 text.
#[derive(Clone, Debug)]
pub struct PickedFile {
    pub name: String,
    pub bytes: u64,
    pub text: String,
}

/// Reads the file chosen in the `<input type="file">` that fired `ev`, after checking the extension (`ext` like `.json`)
/// and the size (`max_bytes`) from the file's metadata, before its content is read. The input is cleared afterwards so the
/// same file can be chosen again. `Ok(None)` = nothing chosen. Browser only; on the server `on_done` is never called.
pub fn read_picked_file(
    ev: leptos::ev::Event,
    ext: &'static str,
    max_bytes: f64,
    on_done: impl FnOnce(Result<Option<PickedFile>, PickError>) + 'static,
) {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen_futures::JsFuture;

        let input = leptos::prelude::event_target::<web_sys::HtmlInputElement>(&ev);
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            on_done(Ok(None));
            return;
        };
        input.set_value("");
        let name = file.name();
        if !name.to_lowercase().ends_with(ext) {
            on_done(Err(PickError::WrongType));
            return;
        }
        if file.size() > max_bytes {
            on_done(Err(PickError::TooLarge));
            return;
        }
        let bytes = file.size() as u64;
        leptos::task::spawn_local(async move {
            let result = match JsFuture::from(file.text()).await {
                Ok(value) => match value.as_string() {
                    Some(text) => Ok(Some(PickedFile { name, bytes, text })),
                    None => Err(PickError::Unreadable),
                },
                Err(_) => Err(PickError::Unreadable),
            };
            on_done(result);
        });
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (ev, ext, max_bytes, on_done);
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

/// Khóa sessionStorage ghi lúc app tự tải lại sau lỗi (ms từ 1970).
#[cfg(feature = "hydrate")]
const KHOA_TU_TAI_LAI: &str = "tu_tai_lai_luc";
/// Trong khoảng này sau một lần tự tải lại, lỗi nữa thì không tự tải lại (chống vòng lặp).
#[cfg(feature = "hydrate")]
const CHAN_TAI_LAI_MS: f64 = 5.0 * 60.0 * 1000.0;

/// Sau khi ứng dụng bị panic: tự tải lại trang MỘT lần (người dùng chọn 2b, 20/12/2026; trước đây hiện băng
/// "Tải lại trang" ở đáy màn hình). Đã tự tải lại trong 5 phút trước đó thì không làm gì (không băng, không tải lại).
/// Chỉ gọi hàm web-sys, không closure Rust (sau panic module WASM không còn chạy được). Không được panic ở đây.
pub fn reload_after_crash() {
    #[cfg(feature = "hydrate")]
    {
        let doc = leptos::prelude::document();
        if let Some(root) = doc.document_element() {
            let _ = root.set_attribute("data-hydrated", "error");
        }
        let w = window();
        let now = js_sys::Date::now();
        let store = w.session_storage().ok().flatten();
        let truoc = store.as_ref().and_then(|s| s.get_item(KHOA_TU_TAI_LAI).ok().flatten()).and_then(|v| v.parse::<f64>().ok());
        if truoc.is_some_and(|t| now - t >= 0.0 && now - t < CHAN_TAI_LAI_MS) {
            return;
        }
        // Không ghi được sessionStorage thì không tự tải lại (không biết đã tải lần nào chưa: tránh vòng lặp).
        let Some(store) = store else { return };
        if store.set_item(KHOA_TU_TAI_LAI, &now.to_string()).is_err() {
            return;
        }
        let _ = w.location().reload();
    }
}

/// Khối trên cố định khi cuộn (`.dau-co-dinh`, người dùng chọn 1a, 20/12/2026): đo chiều cao từng khối và ghi vào biến
/// CSS `--dau-cao` của phần tử cha, để khung bảng (`.bang-cuon`) vừa phần màn hình còn lại dưới khối đó
/// (`style/tailwind.css`). Đo lại mỗi khi trang đổi nội dung (MutationObserver) hoặc đổi cỡ cửa sổ. Gọi một lần khi app chạy.
pub fn watch_sticky_heads() {
    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::{closure::Closure, JsCast};
        fn do_lai() {
            let Ok(list) = leptos::prelude::document().query_selector_all(".dau-co-dinh") else { return };
            for i in 0..list.length() {
                let Some(el) = list.item(i).and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok()) else { continue };
                let Some(cha) = el.parent_element().and_then(|p| p.dyn_into::<web_sys::HtmlElement>().ok()) else { continue };
                let cao = format!("{}px", el.offset_height());
                let style = cha.style();
                if style.get_property_value("--dau-cao").ok().as_deref() != Some(cao.as_str()) {
                    let _ = style.set_property("--dau-cao", &cao);
                }
            }
        }
        let cb = Closure::<dyn FnMut()>::new(do_lai);
        if let Ok(obs) = web_sys::MutationObserver::new(cb.as_ref().unchecked_ref()) {
            let opts = web_sys::MutationObserverInit::new();
            opts.set_child_list(true);
            opts.set_subtree(true);
            opts.set_character_data(true);
            if let Some(body) = leptos::prelude::document().body() {
                let _ = obs.observe_with_options(&body, &opts);
            }
        }
        let _ = window().add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
        cb.forget();
        do_lai();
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
