//! Tải file lên từ trình duyệt: chọn file trong ô `<input type="file">` rồi gửi `POST /ho-so/them?meta=<JSON>` với thân là chính file.
//! Chỉ chạy trên trình duyệt; phía server các hàm này không làm gì (giao diện chỉ gọi khi người dùng bấm).

pub use crate::components::gui_tep::{pick, send_fields, Outcome, Picked};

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

#[cfg(feature = "hydrate")]
/// `max_mb`: giới hạn dung lượng, chỉ để báo lỗi khi máy chủ từ chối thân yêu cầu quá lớn (mã 413).
pub async fn send(p: &Picked, m: &Meta, max_mb: usize) -> Result<Outcome, String> {
    let fields = [
        ("mode", &m.mode), ("file_name", &m.file_name), ("start", &m.start), ("end", &m.end), ("price", &m.price), ("key", &m.key),
        ("name", &m.name), ("kind", &m.kind), ("priority", &m.priority), ("freq", &m.freq), ("note", &m.note),
    ];
    send_fields("/ho-so/them", &fields.map(|(k, v)| (k, v.as_str())), p, max_mb).await
}

#[cfg(not(feature = "hydrate"))]
pub async fn send(_p: &Picked, _m: &Meta, _max_mb: usize) -> Result<Outcome, String> {
    Err("Chỉ gửi được từ trình duyệt.".to_string())
}
