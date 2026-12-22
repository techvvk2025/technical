//! Tải file lên từ trình duyệt: chọn file trong ô `<input type="file">` rồi gửi `POST /ho-so/them?meta=<JSON>` với thân là chính file.
//! Chỉ chạy trên trình duyệt; phía server các hàm này không làm gì (giao diện chỉ gọi khi người dùng bấm).

/// File người dùng đã chọn (giữ đối tượng File của trình duyệt).
#[derive(Clone)]
pub struct Picked {
    #[cfg(feature = "hydrate")]
    file: web_sys::File,
}

/// Thông tin gửi kèm file (mọi giá trị là chuỗi; phía server kiểm tra lại toàn bộ).
#[derive(Clone, Default)]
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub struct Meta {
    pub mode: String,
    pub file_name: String,
    pub start: String,
    pub end: String,
    pub price: String,
    pub key: String,
    pub name: String,
    pub kind: String,
    pub priority: String,
    pub freq: String,
    pub note: String,
}

/// Kết quả: (thành công?, thông báo, khóa dòng).
pub type Outcome = (bool, String, Option<String>);

/// Lấy file vừa chọn từ sự kiện `change` của ô chọn file: (file, tên, kích thước byte).
pub fn pick(ev: leptos::ev::Event) -> Option<(Picked, String, f64)> {
    #[cfg(feature = "hydrate")]
    {
        let input = leptos::prelude::event_target::<web_sys::HtmlInputElement>(&ev);
        let file = input.files().and_then(|f| f.get(0))?;
        let (name, size) = (file.name(), file.size());
        Some((Picked { file }, name, size))
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = ev;
        None
    }
}

#[cfg(feature = "hydrate")]
/// `max_mb`: giới hạn dung lượng, chỉ để báo lỗi khi máy chủ từ chối thân yêu cầu quá lớn (mã 413).
pub async fn send(p: &Picked, m: &Meta, max_mb: usize) -> Result<Outcome, String> {
    let fields = [
        ("mode", &m.mode), ("file_name", &m.file_name), ("start", &m.start), ("end", &m.end), ("price", &m.price), ("key", &m.key),
        ("name", &m.name), ("kind", &m.kind), ("priority", &m.priority), ("freq", &m.freq), ("note", &m.note),
    ];
    send_fields("/ho-so/them", &fields.map(|(k, v)| (k, v.as_str())), p, max_mb).await
}

#[cfg(feature = "hydrate")]
/// Gửi file tới `path?meta=<JSON của fields>` (thân yêu cầu là chính file). Dùng chung cho Hồ sơ và Hướng dẫn vận hành.
pub async fn send_fields(path: &str, fields: &[(&str, &str)], p: &Picked, max_mb: usize) -> Result<Outcome, String> {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::js_sys::{self, Reflect};

    let obj = js_sys::Object::new();
    for (k, v) in fields {
        let _ = Reflect::set(&obj, &JsValue::from_str(k), &JsValue::from_str(v));
    }
    let json = js_sys::JSON::stringify(&obj).map_err(|_| "Không tạo được yêu cầu.".to_string())?;
    let url = format!("{path}?meta={}", String::from(js_sys::encode_uri_component(&String::from(json))));

    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_body(&p.file);
    let window = leptos::prelude::window();
    let resp = JsFuture::from(window.fetch_with_str_and_init(&url, &init))
        .await
        .map_err(|_| "Không gửi được file. Kiểm tra kết nối mạng rồi thử lại.".to_string())?;
    let resp: web_sys::Response = resp.dyn_into().map_err(|_| "Phản hồi không hợp lệ.".to_string())?;
    let is_json = resp.headers().get("content-type").ok().flatten().is_some_and(|c| c.contains("json"));
    if !is_json {
        return Err(if resp.status() == 413 {
            crate::ho_so::logic::too_large_text(max_mb)
        } else {
            "Không có quyền thực hiện hoặc phiên đăng nhập đã hết hạn. Hãy tải lại trang.".to_string()
        });
    }
    let text = JsFuture::from(resp.text().map_err(|_| "Phản hồi không hợp lệ.".to_string())?)
        .await
        .map_err(|_| "Phản hồi không hợp lệ.".to_string())?
        .as_string()
        .unwrap_or_default();
    let parsed = js_sys::JSON::parse(&text).map_err(|_| "Phản hồi không hợp lệ.".to_string())?;
    let get = |k: &str| Reflect::get(&parsed, &JsValue::from_str(k)).ok();
    let ok = get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let message = get("message").and_then(|v| v.as_string()).unwrap_or_default();
    let key = get("key").and_then(|v| v.as_string());
    Ok((ok, message, key))
}

#[cfg(not(feature = "hydrate"))]
pub async fn send(_p: &Picked, _m: &Meta, _max_mb: usize) -> Result<Outcome, String> {
    Err("Chỉ gửi được từ trình duyệt.".to_string())
}

#[cfg(not(feature = "hydrate"))]
pub async fn send_fields(_path: &str, _fields: &[(&str, &str)], _p: &Picked, _max_mb: usize) -> Result<Outcome, String> {
    Err("Chỉ gửi được từ trình duyệt.".to_string())
}
