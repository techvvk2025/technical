//! Đọc file bảng tính (xlsx, xlsm, xls, ods) thành lưới chữ để trình xem file trong app hiện ra.
//! Chỉ đọc giá trị ô (không công thức, không định dạng). Bảng lớn bị cắt bớt và có cờ `cat_bot`.

use serde::Serialize;
use std::io::Cursor;

pub const MAX_SHEETS: usize = 30;
pub const MAX_ROWS: usize = 3000;
pub const MAX_COLS: usize = 80;

#[derive(Debug, Serialize, PartialEq)]
pub struct Trang {
    pub ten: String,
    pub dong: Vec<Vec<String>>,
    /// Bảng có nhiều hơn MAX_ROWS dòng hoặc MAX_COLS cột: phần thừa không hiện.
    pub cat_bot: bool,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct BangTinh {
    pub trang: Vec<Trang>,
    /// Có nhiều hơn MAX_SHEETS trang tính.
    pub cat_bot_trang: bool,
}

fn o_chu(d: &calamine::Data) -> String {
    use calamine::Data;
    match d {
        Data::Empty => String::new(),
        Data::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", *f as i64),
        Data::DateTime(dt) => match dt.as_datetime() {
            Some(x) if x.time() == chrono::NaiveTime::MIN => x.format("%d/%m/%Y").to_string(),
            Some(x) => x.format("%d/%m/%Y %H:%M").to_string(),
            None => d.to_string(),
        },
        Data::Error(_) => "#LỖI".to_string(),
        _ => d.to_string(),
    }
}

pub fn doc(bytes: Vec<u8>) -> Result<BangTinh, String> {
    doc_toi_da(bytes, MAX_ROWS, MAX_COLS)
}

pub fn doc_toi_da(bytes: Vec<u8>, max_rows: usize, max_cols: usize) -> Result<BangTinh, String> {
    use calamine::Reader;
    let mut wb = calamine::open_workbook_auto_from_rs(Cursor::new(bytes))
        .map_err(|_| "Không đọc được file bảng tính này (file hỏng hoặc định dạng không hỗ trợ).".to_string())?;
    let names = wb.sheet_names().to_vec();
    let mut trang = Vec::new();
    for ten in names.iter().take(MAX_SHEETS) {
        let Ok(range) = wb.worksheet_range(ten) else {
            trang.push(Trang { ten: ten.clone(), dong: vec![], cat_bot: false });
            continue;
        };
        // Bắt đầu từ A1 để số dòng/cột khớp với Excel
        let (h, w) = match range.end() {
            Some((r, c)) => (r as usize + 1, c as usize + 1),
            None => (0, 0),
        };
        let cat_bot = h > max_rows || w > max_cols;
        let (h, w) = (h.min(max_rows), w.min(max_cols));
        let mut dong = vec![vec![String::new(); w]; h];
        for (r, c, d) in range.used_cells() {
            if r < h && c < w {
                dong[r][c] = o_chu(d);
            }
        }
        // Bỏ dòng trống ở cuối và cột trống ở bên phải
        while dong.last().is_some_and(|r| r.iter().all(|s| s.is_empty())) {
            dong.pop();
        }
        let rong = dong.iter().map(|r| r.iter().rposition(|s| !s.is_empty()).map_or(0, |i| i + 1)).max().unwrap_or(0);
        for r in dong.iter_mut() {
            r.truncate(rong);
        }
        trang.push(Trang { ten: ten.clone(), dong, cat_bot });
    }
    Ok(BangTinh { trang, cat_bot_trang: names.len() > MAX_SHEETS })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xlsx() -> Vec<u8> {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet();
        ws.set_name("Thiết bị").unwrap();
        ws.write(0, 0, "Tên").unwrap();
        ws.write(0, 1, "Số lượng").unwrap();
        ws.write(1, 0, "Máy bơm <b>").unwrap();
        ws.write(1, 1, 3).unwrap();
        ws.write(2, 1, 2.5).unwrap();
        let ws2 = wb.add_worksheet();
        ws2.set_name("Trống").unwrap();
        wb.save_to_buffer().unwrap()
    }

    #[test]
    fn reads_every_sheet_as_text() {
        let b = doc(xlsx()).unwrap();
        assert_eq!(b.trang.len(), 2);
        assert_eq!(b.trang[0].ten, "Thiết bị");
        assert_eq!(b.trang[0].dong, vec![vec!["Tên", "Số lượng"], vec!["Máy bơm <b>", "3"], vec!["", "2.5"]]);
        assert!(!b.trang[0].cat_bot);
        assert!(b.trang[1].dong.is_empty());
        assert!(!b.cat_bot_trang);
    }

    #[test]
    fn cuts_rows_beyond_the_limit() {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet();
        ws.write((MAX_ROWS + 5) as u32, 0, "cuối").unwrap();
        ws.write(0, 0, "đầu").unwrap();
        let b = doc(wb.save_to_buffer().unwrap()).unwrap();
        assert!(b.trang[0].cat_bot);
        assert_eq!(b.trang[0].dong.len(), 1);
    }

    #[test]
    fn rejects_garbage() {
        assert!(doc(b"khong phai excel".to_vec()).is_err());
    }
}
