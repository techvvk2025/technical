//! Rê chuột vào một dòng: hiện ảnh thiết bị cạnh con trỏ. Dòng chưa có ảnh thì không hiện gì. Cảm ứng không có rê chuột nên không dùng.

use std::time::Duration;

use leptos::{prelude::*, wasm_bindgen::JsValue};

/// Lướt qua nhanh thì không tải ảnh.
const CHO: Duration = Duration::from_millis(150);
/// Cỡ khung (px): dùng để không tràn mép màn hình.
const RONG: i32 = 288;
const CAO: i32 = 264;

type Anh = (String, String);

#[derive(Clone, Copy)]
pub struct XemNhanh {
    anh: RwSignal<Option<Anh>>,
    cho: RwSignal<(i32, i32)>,
    hen: StoredValue<Option<TimeoutHandle>>,
}

impl XemNhanh {
    pub fn new() -> Self {
        let x = Self { anh: RwSignal::new(None), cho: RwSignal::new((0, 0)), hen: StoredValue::new(None) };
        on_cleanup(move || x.huy());
        x
    }

    fn huy(self) {
        if let Some(h) = self.hen.try_update_value(|h| h.take()).flatten() {
            h.clear();
        }
    }

    pub fn vao(self, anh: Option<Anh>, x: i32, y: i32) {
        self.huy();
        self.cho.set((x, y));
        let Some(anh) = anh else { return };
        let h = set_timeout_with_handle(
            move || {
                let _ = self.anh.try_set(Some(anh));
            },
            CHO,
        );
        self.hen.set_value(h.ok());
    }

    pub fn di(self, x: i32, y: i32) {
        self.cho.set((x, y));
    }

    pub fn ra(self) {
        self.huy();
        self.anh.set(None);
    }
}

/// Góc trái trên của khung: bên phải, dưới con trỏ; hết chỗ thì lật sang trái, đẩy lên.
fn vi_tri((x, y): (i32, i32), (w, h): (i32, i32)) -> (i32, i32) {
    let trai = if x + 20 + RONG + 8 > w { x - 20 - RONG } else { x + 20 };
    (trai.max(8), (y + 16).min(h - CAO - 8).max(8))
}

fn man_hinh() -> (i32, i32) {
    let so = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
    let w = window();
    (so(w.inner_width()), so(w.inner_height()))
}

#[component]
pub fn KhungXemNhanh(xem: XemNhanh) -> impl IntoView {
    move || {
        xem.anh.get().map(|(url, ten)| {
            let cho = move || {
                let (l, t) = vi_tri(xem.cho.get(), man_hinh());
                format!("left:{l}px;top:{t}px;width:{RONG}px")
            };
            view! {
                <figure
                    class="pointer-events-none fixed z-[60] m-0 rounded-xl border border-ui-line bg-ui-surface p-2 shadow-2xl"
                    data-xem-nhanh=""
                    style=cho
                >
                    <img src=url alt=ten.clone() class="block h-52 w-full rounded-lg bg-ui-chip-soft object-contain" />
                    <figcaption class="truncate px-1 pt-1.5 text-xs font-semibold text-ui-ink">{ten}</figcaption>
                </figure>
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khung_khong_tran_man_hinh() {
        let m = (1366, 768);
        assert_eq!(vi_tri((300, 200), m), (320, 216));
        for p in [(1300, 200), (1300, 760), (5, 760), (0, 0)] {
            let (l, t) = vi_tri(p, m);
            assert!(l >= 8 && l + RONG <= m.0 && t >= 8 && t + CAO <= m.1, "{p:?}");
        }
    }
}
