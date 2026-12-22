//! LOGIC: file Excel của thẻ "Số lượng thiết bị dùng cho tiệc". Chỉ có chữ người dùng thấy trên màn hình: không có
//! ID thiết bị, cột ẩn, kiểu đếm hay nhóm. (Xuất PDF làm ở trình duyệt: in bảng đang xem, `giao_dien/ccdc`.)

use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};

use crate::event_visual::api::ccdc::{CcdcView, KetQua, CHUA_DU_LIEU};

/// Tiêu đề cột số (giống tiêu đề trên màn hình).
pub fn ten_cot(c: &crate::event_visual::api::ccdc::CotCcdc) -> String {
    if c.kieu == "tiec" {
        let buoi = if c.sang == Some(false) { "☾" } else { "☀" };
        [format!("{buoi} {}", c.sanh), c.ten.clone(), c.phu.clone()].into_iter().filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join(" · ")
    } else {
        c.ten.clone()
    }
}

/// Chữ của ô Kết quả: "Đủ", "Thiếu N" (bảng thu gọn: "-N", người dùng chọn 20/12/2026) hoặc "Chưa đủ dữ liệu".
pub fn ket_qua(k: KetQua, gon: bool) -> String {
    match k {
        KetQua::Thieu(n) if gon => format!("-{n}"),
        KetQua::Thieu(n) => format!("Thiếu {n}"),
        KetQua::ChuaDuLieu => CHUA_DU_LIEU.to_string(),
        KetQua::Du => "Đủ".to_string(),
    }
}

pub fn excel(v: &CcdcView) -> Result<Vec<u8>, String> {
    let xe = |e: rust_xlsxwriter::XlsxError| format!("không tạo được file Excel: {e}");
    let mut wb = Workbook::new();
    let sh = wb.add_worksheet();
    sh.set_name("CHECKS-CC-DC").map_err(xe)?;
    let border = Color::RGB(0xCBD5E1);
    let title = Format::new().set_bold().set_font_size(14.0);
    let head = Format::new()
        .set_bold()
        .set_text_wrap()
        .set_background_color(Color::RGB(0xE3EFEE))
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
        .set_border(FormatBorder::Thin)
        .set_border_color(border);
    let cell = Format::new().set_border(FormatBorder::Thin).set_border_color(border);
    let num = cell.clone().set_align(FormatAlign::Center);

    sh.write_string_with_format(0, 0, "CHECKS-CC-DC – Số lượng thiết bị dùng cho tiệc", &title).map_err(xe)?;
    let bp = if v.bo_phan.is_empty() {
        "Tất cả bộ phận".to_string()
    } else {
        v.bo_phan_chon.iter().find(|b| b.ma == v.bo_phan).map(|b| b.ten.clone()).unwrap_or_else(|| v.bo_phan.clone())
    };
    sh.write_string(1, 0, format!("{} · Bộ phận: {bp}", v.nhan_ngay)).map_err(xe)?;

    let mut row = 3u32;
    let red = num.clone().set_bold().set_font_color(Color::RGB(0xB4410C));
    if v.gon {
        // Bảng thu gọn: Thiết bị · Số lượng trong kho · (Tổng SL Sáng · Kết quả) · (Chiều · Kết quả) · (Ngày · Kết quả)
        let mut headers = vec!["Thiết bị".to_string(), "Số lượng trong kho".to_string()];
        for c in &v.cot {
            headers.push(c.ten.clone());
            headers.push("Kết quả".to_string());
        }
        for (i, h) in headers.iter().enumerate() {
            sh.write_string_with_format(row, i as u16, h, &head).map_err(xe)?;
            sh.set_column_width(i as u16, if i == 0 { 30.0 } else { 14.0 }).map_err(xe)?;
        }
        for h in &v.hang {
            row += 1;
            sh.write_string_with_format(row, 0, &h.ten, &cell).map_err(xe)?;
            sh.write_number_with_format(row, 1, h.kho as f64, &num).map_err(xe)?;
            let mut c = 1u16;
            for (s, k) in h.so.iter().zip(h.o_ket_qua()) {
                c += 1;
                match s {
                    Some(n) if *n != 0 => sh.write_number_with_format(row, c, *n as f64, &num).map_err(xe)?,
                    _ => sh.write_string_with_format(row, c, "–", &num).map_err(xe)?,
                };
                c += 1;
                sh.write_string_with_format(row, c, ket_qua(k, true), if matches!(k, KetQua::Thieu(_)) { &red } else { &num }).map_err(xe)?;
            }
        }
    } else {
        let mut headers = vec!["Thiết bị".to_string()];
        headers.extend(v.cot.iter().map(ten_cot));
        headers.push("Có trong kho".to_string());
        headers.extend(v.ket_qua_cot.iter().map(|k| format!("Kết quả {k}")));
        for (i, h) in headers.iter().enumerate() {
            sh.write_string_with_format(row, i as u16, h, &head).map_err(xe)?;
            sh.set_column_width(i as u16, if i == 0 { 30.0 } else { 16.0 }).map_err(xe)?;
        }
        for h in &v.hang {
            row += 1;
            let mut c = 0u16;
            sh.write_string_with_format(row, c, &h.ten, &cell).map_err(xe)?;
            for s in &h.so {
                c += 1;
                match s {
                    Some(n) if *n != 0 => sh.write_number_with_format(row, c, *n as f64, &num).map_err(xe)?,
                    _ => sh.write_string_with_format(row, c, "–", &num).map_err(xe)?,
                };
            }
            c += 1;
            sh.write_number_with_format(row, c, h.kho as f64, &num).map_err(xe)?;
            for k in h.o_ket_qua() {
                c += 1;
                sh.write_string_with_format(row, c, ket_qua(k, false), &num).map_err(xe)?;
            }
        }
    }
    if !v.thieu.is_empty() {
        row += 2;
        sh.write_string_with_format(row, 0, "Tiệc chưa có trong tiêu chuẩn, cần bổ sung:", &Format::new().set_bold()).map_err(xe)?;
        for t in &v.thieu {
            row += 1;
            sh.write_string(row, 0, format!("{} · {} · {} · {} · thiếu: {} ({})", t.ngay, t.buoi, t.ten, t.loai, t.bo_phan.join(", "), t.ly_do)).map_err(xe)?;
        }
    }
    sh.set_freeze_panes(4, 1).map_err(xe)?;
    wb.save_to_buffer().map_err(xe)
}

/// Base64 chuẩn (RFC 4648, có dấu `=`), để trình duyệt tải bằng đường dẫn data:.
pub fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_chuan() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn excel_khong_co_id() {
        use crate::event_visual::api::ccdc::*;
        let v = CcdcView {
            pham_vi: "ngay".into(),
            ngay: "2026-12-14".into(),
            nhan_ngay: "Thứ 2, 14/12/2026".into(),
            truoc: String::new(),
            sau: String::new(),
            hom_nay: String::new(),
            bo_phan: "KT".into(),
            bo_phan_chon: vec![BoPhanCcdc { ma: "KT".into(), ten: "Kỹ thuật".into(), mau: "#000000".into() }],
            tat_ca: false,
            tiec: vec![],
            tiec_chon: Some(1),
            gon: false,
            cot: vec![CotCcdc { kieu: "tiec".into(), sang: Some(true), sanh: "FELIX 3".into(), ten: "Tiệc thử".into(), phu: "Tiệc cưới".into() }],
            ket_qua_cot: vec!["☀ Sáng".into()],
            hang: vec![HangCcdc { ten: "Loa full".into(), so: vec![Some(4)], kho: 2, ket_qua: vec![2], chua_du: vec![false] }],
            thieu: vec![],
        };
        let bytes = excel(&v).unwrap();
        assert!(bytes.starts_with(b"PK"));
        assert_eq!(ten_cot(&v.cot[0]), "☀ FELIX 3 · Tiệc thử · Tiệc cưới");
        assert_eq!(ket_qua(KetQua::Thieu(2), false), "Thiếu 2");
        assert_eq!(ket_qua(KetQua::Du, false), "Đủ");

        // bảng thu gọn
        let gon = CcdcView {
            tiec_chon: None,
            gon: true,
            cot: ["Tổng SL Sáng", "Tổng SL Chiều", "Tổng SL Ngày"]
                .iter()
                .map(|t| CotCcdc { kieu: "tong".into(), sang: None, sanh: String::new(), ten: t.to_string(), phu: String::new() })
                .collect(),
            ket_qua_cot: vec!["Tổng SL Sáng".into(), "Tổng SL Chiều".into(), "Tổng SL Ngày".into()],
            hang: vec![HangCcdc { ten: "Loa full".into(), so: vec![Some(4), Some(1), Some(5)], kho: 4, ket_qua: vec![0, 0, 1], chua_du: vec![false, true, true] }],
            ..v
        };
        assert!(excel(&gon).unwrap().starts_with(b"PK"));
        assert_eq!(ket_qua(KetQua::Thieu(3), true), "-3");
        assert_eq!(ket_qua(KetQua::Du, true), "Đủ");
        // thiếu thì vẫn báo thiếu dù còn tiệc chưa tính được
        assert_eq!(gon.hang[0].o_ket_qua().collect::<Vec<_>>(), [KetQua::Du, KetQua::ChuaDuLieu, KetQua::Thieu(1)]);
    }
}
