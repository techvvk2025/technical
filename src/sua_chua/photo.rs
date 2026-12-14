//! Chọn ảnh, nén ảnh ngay trên trình duyệt (tối đa 1600 px, JPEG) rồi gửi `POST /sua-chua/anh`.
//! Chỉ chạy trên trình duyệt; phía server các hàm này không làm gì (giao diện chỉ gọi khi người dùng bấm).

/// Ảnh đã chọn và nén (giữ đối tượng Blob của trình duyệt).
#[derive(Clone)]
pub struct Picked {
    pub name: String,
    /// Địa chỉ tạm để xem trước (`blob:`)
    pub preview: String,
    #[cfg(feature = "hydrate")]
    blob: web_sys::Blob,
}

#[cfg(feature = "hydrate")]
const MAX_SIDE: f64 = 1600.0;

#[cfg(feature = "hydrate")]
async fn compress(file: &web_sys::File) -> Result<web_sys::Blob, String> {
    use wasm_bindgen::{closure::Closure, JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::js_sys::Promise;

    let window = web_sys::window().ok_or("Không mở được trình duyệt.")?;
    let bmp: web_sys::ImageBitmap = JsFuture::from(window.create_image_bitmap_with_blob(file).map_err(|_| "Không đọc được ảnh.".to_string())?)
        .await
        .map_err(|_| "Không đọc được ảnh (định dạng không hỗ trợ).".to_string())?
        .dyn_into()
        .map_err(|_| "Không đọc được ảnh.".to_string())?;
    let (w, h) = (bmp.width() as f64, bmp.height() as f64);
    let scale = (MAX_SIDE / w.max(h)).min(1.0);
    let (cw, ch) = ((w * scale).round().max(1.0), (h * scale).round().max(1.0));
    let canvas: web_sys::HtmlCanvasElement = window
        .document()
        .ok_or("Không mở được trang.")?
        .create_element("canvas")
        .map_err(|_| "Không xử lý được ảnh.".to_string())?
        .dyn_into()
        .map_err(|_| "Không xử lý được ảnh.".to_string())?;
    canvas.set_width(cw as u32);
    canvas.set_height(ch as u32);
    let ctx: web_sys::CanvasRenderingContext2d = canvas
        .get_context("2d")
        .map_err(|_| "Không xử lý được ảnh.".to_string())?
        .ok_or("Không xử lý được ảnh.")?
        .dyn_into()
        .map_err(|_| "Không xử lý được ảnh.".to_string())?;
    ctx.draw_image_with_image_bitmap_and_dw_and_dh(&bmp, 0.0, 0.0, cw, ch).map_err(|_| "Không vẽ được ảnh.".to_string())?;
    bmp.close();
    let promise = Promise::new(&mut |resolve, _reject| {
        let cb = Closure::once_into_js(move |b: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &b);
        });
        let _ = canvas.to_blob_with_type_and_encoder_options(cb.unchecked_ref(), "image/jpeg", &JsValue::from_f64(0.8));
    });
    let blob = JsFuture::from(promise).await.map_err(|_| "Không nén được ảnh.".to_string())?;
    blob.dyn_into::<web_sys::Blob>().map_err(|_| "Không nén được ảnh.".to_string())
}

/// Lấy các ảnh vừa chọn từ sự kiện `change` của ô chọn file (tối đa `room` ảnh), nén từng ảnh.
#[cfg(feature = "hydrate")]
pub async fn pick(input: web_sys::HtmlInputElement, room: usize) -> Result<Vec<Picked>, String> {
    let mut files = Vec::new();
    if let Some(list) = input.files() {
        for i in 0..list.length() {
            if let Some(f) = list.get(i) {
                files.push(f);
            }
        }
    }
    // Cho phép chọn lại đúng ảnh đó lần sau
    input.set_value("");
    if files.len() > room {
        return Err(format!("Chỉ thêm được {room} ảnh nữa."));
    }
    let mut out = Vec::new();
    for f in files {
        let blob = compress(&f).await?;
        let preview = web_sys::Url::create_object_url_with_blob(&blob).unwrap_or_default();
        out.push(Picked { name: f.name(), preview, blob });
    }
    Ok(out)
}

/// Gửi một ảnh. Trả về (đã lên Google Drive?, thông báo).
#[cfg(feature = "hydrate")]
pub async fn upload(repair_id: &str, stage: &str, p: &Picked) -> Result<(bool, String), String> {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::js_sys::{self, Reflect};

    let url = format!("/sua-chua/anh?repair={}&stage={}", String::from(js_sys::encode_uri_component(repair_id)), stage);
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_body(&p.blob);
    let resp = JsFuture::from(leptos::prelude::window().fetch_with_str_and_init(&url, &init))
        .await
        .map_err(|_| "Không gửi được ảnh. Kiểm tra kết nối mạng.".to_string())?;
    let resp: web_sys::Response = resp.dyn_into().map_err(|_| "Phản hồi không hợp lệ.".to_string())?;
    let is_json = resp.headers().get("content-type").ok().flatten().is_some_and(|c| c.contains("json"));
    if !is_json {
        return Err(if resp.status() == 413 { "Ảnh quá lớn.".to_string() } else { "Không có quyền hoặc phiên đăng nhập đã hết hạn. Hãy tải lại trang.".to_string() });
    }
    let text = JsFuture::from(resp.text().map_err(|_| "Phản hồi không hợp lệ.".to_string())?).await.map_err(|_| "Phản hồi không hợp lệ.".to_string())?.as_string().unwrap_or_default();
    let parsed = js_sys::JSON::parse(&text).map_err(|_| "Phản hồi không hợp lệ.".to_string())?;
    let get = |k: &str| Reflect::get(&parsed, &JsValue::from_str(k)).ok();
    let ok = get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let message = get("message").and_then(|v| v.as_string()).unwrap_or_default();
    let on_drive = get("on_drive").and_then(|v| v.as_bool()).unwrap_or(false);
    if ok { Ok((on_drive, message)) } else { Err(message) }
}

#[cfg(not(feature = "hydrate"))]
pub async fn upload(_repair_id: &str, _stage: &str, _p: &Picked) -> Result<(bool, String), String> {
    Err("Chỉ gửi được từ trình duyệt.".to_string())
}

/// Số ảnh gửi thất bại và lời nhắn của ảnh lỗi đầu tiên.
pub async fn upload_all(repair_id: &str, stage: &str, picks: &[Picked]) -> (usize, Option<String>) {
    let mut failed = 0;
    let mut first = None;
    for p in picks {
        if let Err(m) = upload(repair_id, stage, p).await {
            failed += 1;
            first.get_or_insert(m);
        }
    }
    (failed, first)
}

/// Dùng trong `on:change` của ô chọn file.
pub async fn pick_from_event(ev: leptos::ev::Event, room: usize) -> Result<Vec<Picked>, String> {
    #[cfg(feature = "hydrate")]
    {
        let input = leptos::prelude::event_target::<web_sys::HtmlInputElement>(&ev);
        pick(input, room).await
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (ev, room);
        Err("Chỉ chọn được ảnh từ trình duyệt.".to_string())
    }
}
