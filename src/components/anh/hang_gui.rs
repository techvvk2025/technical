//! Gửi ảnh ngầm: form lưu xong phần chữ là đóng ngay, ảnh gửi tiếp phía sau, có dòng "Đang gửi ảnh 1/3…" góc màn hình.
//! Mất mạng thì tự gửi lại; máy chủ từ chối thì báo câu lỗi. Đang gửi mà đóng trang thì trình duyệt hỏi lại (`ket-noi.js`).

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::nen::{gui, tham_so, Picked, MAT_MANG};
use crate::components::toast::Toasts;

/// Số lần gửi mỗi ảnh khi mất mạng, và số giây chờ trước lần sau.
const CHO: [u64; 4] = [2, 5, 10, 20];

#[derive(Clone, Copy)]
pub struct HangGuiAnh {
    /// Số lượt form đang gửi ảnh
    dang: RwSignal<usize>,
    /// Tăng mỗi khi một lượt gửi xong: trang đang hiện ảnh đọc lại
    xong: RwSignal<u32>,
}

impl HangGuiAnh {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self { dang: RwSignal::new(0), xong: RwSignal::new(0) }
    }

    /// Đọc trong nguồn của Resource để tải lại khi có ảnh mới gửi xong.
    pub fn theo_doi(&self) -> u32 {
        self.xong.get()
    }

    fn danh_dau(&self, them: bool) {
        self.dang.update(|n| *n = if them { *n + 1 } else { n.saturating_sub(1) });
        #[cfg(feature = "hydrate")]
        if let Some(goc) = document().document_element() {
            let _ = if self.dang.get_untracked() > 0 { goc.set_attribute("data-dang-gui", "1") } else { goc.remove_attribute("data-dang-gui") };
        }
    }

    /// Gửi `picks` tới `url` (đã có `?`). `ten`: tên phiếu/mục để báo khi có ảnh không gửi được.
    pub fn gui(&self, url: String, picks: Vec<Picked>, ten: String, toasts: Toasts) {
        if picks.is_empty() {
            return;
        }
        let hang = *self;
        hang.danh_dau(true);
        spawn_local(async move {
            let tong = picks.len();
            let (mut hong, mut loi) = (0, None::<String>);
            for (i, p) in picks.iter().enumerate() {
                let dong = toasts.giu(format!("Đang gửi ảnh {}/{tong}…", i + 1));
                // Cùng một mã cho mọi lần gửi lại: máy chủ nhận rồi mà trả lời bị mất thì không lưu ảnh 2 lần
                let dia_chi = format!("{url}&lan={}", tham_so(&ma_lan()));
                let mut kq = gui(&dia_chi, p).await;
                for giay in CHO {
                    if !matches!(&kq, Err(m) if m == MAT_MANG) {
                        break;
                    }
                    cho(giay).await;
                    kq = gui(&dia_chi, p).await;
                }
                toasts.bo(dong);
                if let Err(m) = kq {
                    hong += 1;
                    loi.get_or_insert(m);
                }
            }
            hang.danh_dau(false);
            hang.xong.update(|n| *n += 1);
            if hong > 0 {
                toasts.push(false, format!("{ten}: {hong} ảnh chưa gửi được ({}). Mở phiếu và bấm “Thêm ảnh”.", loi.unwrap_or_default().trim_end_matches('.')));
            }
        });
    }
}

fn ma_lan() -> String {
    #[cfg(feature = "hydrate")]
    {
        use web_sys::js_sys::{Date, Math};
        format!("{:x}{:x}", Date::now() as u64, (Math::random() * 1e15) as u64)
    }
    #[cfg(not(feature = "hydrate"))]
    String::new()
}

async fn cho(giay: u64) {
    #[cfg(feature = "hydrate")]
    {
        use web_sys::js_sys::Promise;
        let p = Promise::new(&mut |xong, _| {
            let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&xong, (giay * 1000) as i32);
        });
        let _ = wasm_bindgen_futures::JsFuture::from(p).await;
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = giay;
}
