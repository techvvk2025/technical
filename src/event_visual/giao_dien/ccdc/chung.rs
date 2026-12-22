//! GIAO DIỆN dùng chung của CHECKS-CC-DC: lớp Tailwind, nhãn bộ phận, tải file Excel và in PDF trên trình duyệt.

use crate::event_visual::api::ccdc::{BoPhanCcdc, CcdcView, CotCcdc, KetQua, CHUA_DU_LIEU};
use leptos::prelude::*;

pub const KHUNG: &str = "rounded-xl border border-ui-line bg-ui-surface";
pub const NUT: &str = "inline-flex min-h-9 cursor-pointer items-center rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink hover:bg-ui-chip-soft disabled:cursor-default disabled:opacity-50";
pub const NUT_CHINH: &str = "inline-flex min-h-9 cursor-pointer items-center rounded-lg border border-ui-accent bg-ui-accent px-4 text-sm font-semibold text-white hover:bg-ui-accent-2 disabled:cursor-default disabled:opacity-50";
pub const O_SO: &str = "h-8 w-16 rounded-md border border-ui-line-strong bg-ui-surface px-2 text-center text-sm disabled:bg-ui-chip-soft";
pub const O_CHU: &str = "h-8 w-full min-w-0 rounded-md border border-ui-line-strong bg-ui-surface px-2 text-sm";
pub const TH: &str = "px-2 py-2 text-left text-xs font-semibold text-ui-muted";
pub const NUT_XOA: &str = "inline-flex size-8 cursor-pointer items-center justify-center rounded-md border border-[#f0c9bb] bg-[#fdf1ec] text-ui-danger hover:bg-[#fbe3d9] disabled:cursor-default disabled:opacity-40";

/// Nhãn bộ phận theo màu của bộ phận (trang Bộ phận); mã chưa có trong danh sách thì nhãn xám ghi mã.
#[component]
pub fn NhanBoPhan(ma: String, ds: Vec<BoPhanCcdc>) -> impl IntoView {
    let (ten, mau) = ds.iter().find(|b| b.ma == ma).map(|b| (b.ten.clone(), b.mau.clone())).unwrap_or((ma, "#8a9098".to_string()));
    let style = format!("color:{mau};background:{mau}1f");
    view! { <span class="inline-flex h-[22px] items-center whitespace-nowrap rounded-md px-2 text-xs font-semibold" style=style>{ten}</span> }
}

/// Nút thu gọn của khung dạng bảng ở thẻ Cài đặt (người dùng chọn 2c, 21/12/2026): "Ẩn ▴" khi đang mở, "Hiện ▾" khi
/// đang thu gọn. Mở trang thì mọi khung thu gọn (`mo` khởi tạo `false`).
#[component]
pub fn NutAnHien(mo: RwSignal<bool>) -> impl IntoView {
    view! {
        <button
            type="button"
            class="inline-flex min-h-8 cursor-pointer items-center rounded-md border border-ui-line-strong bg-ui-surface px-2 text-xs text-ui-ink-2 hover:bg-ui-chip-soft"
            aria-expanded=move || mo.get().to_string()
            data-testid="nut-an-hien"
            on:click=move |_| mo.update(|m| *m = !*m)
        >
            {move || if mo.get() { "Ẩn ▴" } else { "Hiện ▾" }}
        </button>
    }
}

/// Lời nhắn sau khi lưu: `Ok` xanh, `Err` đỏ.
#[component]
pub fn LoiNhan(msg: RwSignal<Option<Result<String, String>>>) -> impl IntoView {
    move || {
        msg.get().map(|m| match m {
            Ok(t) => view! { <span class="text-sm text-ui-ok">{t}</span> }.into_any(),
            Err(t) => view! { <span class="text-sm text-ui-danger">{t}</span> }.into_any(),
        })
    }
}

pub fn so_hien(n: Option<i32>) -> String {
    match n {
        Some(n) if n != 0 => n.to_string(),
        _ => "–".to_string(),
    }
}

pub fn so_nhap(s: &str) -> Option<i32> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        t.parse().ok()
    }
}

fn thoat(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn ten_cot(c: &CotCcdc) -> String {
    if c.kieu == "tiec" {
        let buoi = if c.sang == Some(false) { "☾" } else { "☀" };
        format!("{buoi} {}<br>{}<br><small>{}</small>", thoat(&c.sanh), thoat(&c.ten), thoat(&c.phu))
    } else {
        thoat(&c.ten)
    }
}

/// Trang in của bảng đang xem (người dùng chọn "Lưu dưới dạng PDF" trong hộp in của trình duyệt).
pub fn html_in(v: &CcdcView, bo_phan: &str) -> String {
    let mut h = String::from(
        "<html><head><meta charset=\"utf-8\"><title>CHECKS-CC-DC</title><style>body{font-family:'Be Vietnam Pro',system-ui,sans-serif;color:#16202a;margin:24px}\
         h1{font-size:20px;margin:0 0 4px}p{margin:0 0 12px;font-size:13px}table{border-collapse:collapse;font-size:12px}\
         th,td{border:1px solid #cbd5e1;padding:4px 6px;text-align:center}td:first-child,th:first-child{text-align:left}\
         th{background:#e3efee}.thieu{color:#b4410c;font-weight:700}ul{font-size:12px}</style></head><body>",
    );
    h.push_str("<h1>CHECKS-CC-DC – Số lượng thiết bị dùng cho tiệc</h1>");
    h.push_str(&format!("<p>{} · Bộ phận: {}</p>", thoat(&v.nhan_ngay), thoat(bo_phan)));
    if v.gon {
        // Bảng thu gọn: Thiết bị · Số lượng trong kho · (Tổng SL Sáng · kết quả) · (Chiều) · (Ngày)
        h.push_str("<table><tr><th>Thiết bị</th><th>Số lượng trong kho</th>");
        for c in &v.cot {
            h.push_str(&format!("<th colspan=\"2\">{}</th>", thoat(&c.ten)));
        }
        h.push_str("</tr>");
        for r in &v.hang {
            h.push_str(&format!("<tr><td>{}</td><td>{}</td>", thoat(&r.ten), r.kho));
            for (s, k) in r.so.iter().zip(r.o_ket_qua()) {
                h.push_str(&format!("<td>{}</td>", so_hien(*s)));
                h.push_str(&match k {
                    KetQua::Thieu(n) => format!("<td class=\"thieu\">-{n}</td>"),
                    KetQua::ChuaDuLieu => format!("<td>{CHUA_DU_LIEU}</td>"),
                    KetQua::Du => "<td>Đủ</td>".to_string(),
                });
            }
            h.push_str("</tr>");
        }
    } else {
    h.push_str("<table><tr><th>Thiết bị</th>");
    for c in &v.cot {
        h.push_str(&format!("<th>{}</th>", ten_cot(c)));
    }
    h.push_str("<th>Có trong kho</th>");
    for k in &v.ket_qua_cot {
        h.push_str(&format!("<th>Kết quả {}</th>", thoat(k)));
    }
    h.push_str("</tr>");
    for r in &v.hang {
        h.push_str(&format!("<tr><td>{}</td>", thoat(&r.ten)));
        for s in &r.so {
            h.push_str(&format!("<td>{}</td>", so_hien(*s)));
        }
        h.push_str(&format!("<td>{}</td>", r.kho));
        for k in r.o_ket_qua() {
            h.push_str(&match k {
                KetQua::Thieu(n) => format!("<td class=\"thieu\">Thiếu {n}</td>"),
                KetQua::ChuaDuLieu => format!("<td>{CHUA_DU_LIEU}</td>"),
                KetQua::Du => "<td>Đủ</td>".to_string(),
            });
        }
        h.push_str("</tr>");
    }
    }
    h.push_str("</table>");
    if !v.thieu.is_empty() {
        h.push_str("<p style=\"margin-top:12px\"><b>Tiệc chưa có trong tiêu chuẩn, cần bổ sung:</b></p><ul>");
        for t in &v.thieu {
            h.push_str(&format!(
                "<li>{} · {} · {} · {} · thiếu: {}</li>",
                thoat(&t.ngay),
                thoat(&t.buoi),
                thoat(&t.ten),
                thoat(&t.loai),
                thoat(&t.bo_phan.join(", "))
            ));
        }
        h.push_str("</ul>");
    }
    h.push_str("</body></html>");
    h
}

/// Mở cửa sổ in với `html` (phải gọi ngay trong lúc bấm nút để trình duyệt không chặn cửa sổ).
pub fn in_pdf(html: &str) {
    #[cfg(feature = "hydrate")]
    {
        if let Ok(Some(w)) = window().open_with_url_and_target("", "_blank") {
            if let Some(el) = w.document().and_then(|d| d.document_element()) {
                el.set_inner_html(html);
                let _ = w.print();
            }
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = html;
}

/// Tải file từ nội dung base64 (đường dẫn data:).
pub fn tai_file(ten: &str, base64: &str) {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsCast;
        let Some(doc) = window().document() else { return };
        let Ok(a) = doc.create_element("a") else { return };
        let _ = a.set_attribute("href", &format!("data:application/vnd.openxmlformats-officedocument.spreadsheetml.sheet;base64,{base64}"));
        let _ = a.set_attribute("download", ten);
        if let Some(body) = doc.body() {
            let _ = body.append_child(&a);
            if let Ok(el) = a.clone().dyn_into::<web_sys::HtmlElement>() {
                el.click();
            }
            let _ = body.remove_child(&a);
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (ten, base64);
}

/// Hỏi lại trước khi xóa.
pub fn hoi(cau: &str) -> bool {
    #[cfg(feature = "hydrate")]
    {
        window().confirm_with_message(cau).unwrap_or(false)
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = cau;
        false
    }
}
