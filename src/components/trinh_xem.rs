//! Trình xem file trong app (PDF, ảnh, Word .docx, bảng tính), dùng chung cho Lịch tiệc và Hồ sơ kỹ thuật.
//!
//! Phần hiển thị nằm ở `public/xem/xem.js` (pdf.js, docx-preview, jszip để sẵn trong `public/xem/`, không CDN).
//! Component này chỉ dựng khung: xem.js tự nhận khung `.tx-khung[data-tx-url]` khi nó xuất hiện và tự dọn khi nó bị gỡ.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::ui::TheoQuyen;

/// - `loai`: "pdf", "anh", "word" hoặc "bang" (bảng tính: `url` trả JSON, xem `server::doc_bang`).
/// - `url`: đường dẫn lấy file (cùng origin, cần đăng nhập).
/// - `dong`: có → TOÀN MÀN HÌNH, thanh trên chỉ có nút "✕ Đóng" (về đường dẫn này) và tên file;
///   không có → khung nhúng trong trang.
/// - `tai`: đường dẫn tải file, hiện ở nút "Tải file ⬇" của dải báo lỗi khi file không mở được.
/// - `nut_tai` + `quyen_tai`: nút "Tải file ⬇" trên thanh toàn màn hình, chỉ hiện với người có quyền đó.
#[component]
pub fn TrinhXem(
    #[prop(into)] loai: String,
    #[prop(into)] url: String,
    #[prop(into)] ten: String,
    #[prop(optional, into)] dong: Option<String>,
    #[prop(optional, into)] tai: Option<String>,
    #[prop(optional, into)] nut_tai: Option<String>,
    #[prop(default = "")] quyen_tai: &'static str,
) -> impl IntoView {
    let toan = dong.is_some();
    let cls = if toan { "tx-vo tx-man" } else { "tx-vo tx-nhung" };
    view! {
        <div class=cls>
            {dong.map(|href| {
                let (t1, t2) = (ten.clone(), ten.clone());
                view! {
                    <div class="tx-bar">
                        <A href=href attr:class="tx-dong">"✕ Đóng"</A>
                        <span class="tx-ten" title=t1>{t2}</span>
                        {nut_tai.map(|href| view! {
                            <TheoQuyen feature=quyen_tai>
                                <a class="tx-dong tx-tai" rel="external" download="" href=href.clone()>"Tải file ⬇"</a>
                            </TheoQuyen>
                        })}
                    </div>
                }
            })}
            <div class="tx-khung" data-tx-loai=loai data-tx-url=url data-tx-tai=tai aria-label=ten></div>
            // Thanh thu phóng: − · mức % · + · Vừa khung (mức % do xem.js ghi vào)
            <div class="tx-zoom">
                <button type="button" data-tx-zoom="-" aria-label="Thu nhỏ">"−"</button>
                <span class="tx-pt" aria-live="polite"></span>
                <button type="button" data-tx-zoom="+" aria-label="Phóng to">"+"</button>
                <button type="button" class="vua" data-tx-zoom="1">"Vừa khung"</button>
            </div>
        </div>
    }
}
