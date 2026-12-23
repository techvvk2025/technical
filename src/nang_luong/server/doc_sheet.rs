//! Đổi các ô của Google Sheet thành từng ngày số liệu. Thuần: không database, không mạng.
//! App chỉ đọc số có sẵn trong Sheet, không tự tính lại tổng.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde_json::Value;

use crate::api::import::IssueDto;
use crate::api::sheet_sources::HeaderReport;
use crate::api::sheet_sync::SyncColumn;
use crate::nang_luong::cot::{FileNangLuong, COT_NGAY, COT_NGUOI_NHAP, COT_SU_KIEN};
use crate::server::import::report::IssueCode;
use crate::server::import::text::clean;
use crate::server::sheet_sync::hints;
use crate::server::sheet_sync::parse::{header_report_for, missing_columns_text, norm_header, parse_date, split_header};
use crate::server::sheets::column_letter;

#[derive(Clone, Debug, PartialEq)]
pub struct NgaySo {
    pub ngay: NaiveDate,
    pub su_kien: String,
    pub nguoi_nhap: String,
    pub so: Vec<Option<f64>>,
}

#[derive(Debug, Default)]
pub struct KetQua {
    /// Mỗi ngày một dòng, cũ trước
    pub ngay: Vec<NgaySo>,
    pub cot: Vec<SyncColumn>,
    pub loi: Vec<IssueDto>,
    /// Dòng có dữ liệu (không tính dòng trống)
    pub tong_dong: usize,
    pub dong_trong: usize,
    pub dong_loi: usize,
}

/// Chữ của một ô (để so tiêu đề và hiện ở Chi tiết lỗi).
fn chu(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => clean(s),
        Some(other) => other.to_string(),
    }
}

/// Bảng chữ của cả vùng đọc: tìm hàng tiêu đề.
pub fn bang_chu(rows: &[Vec<Value>]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|c| chu(Some(c))).collect()).collect()
}

/// Google đếm ngày từ 30/12/1899; ô ngày thật là số, ô ngày gõ chữ là "14/12/2026".
fn doc_ngay(v: Option<&Value>) -> Option<NaiveDate> {
    match v {
        Some(Value::Number(n)) => {
            let so = n.as_f64()?;
            // 01/01/2000 .. 31/12/2100
            (36526.0..73416.0)
                .contains(&so)
                .then(|| NaiveDate::from_ymd_opt(1899, 12, 30))
                .flatten()?
                .checked_add_signed(chrono::Duration::days(so as i64))
        }
        Some(Value::String(s)) => parse_date(s),
        _ => None,
    }
}

#[derive(Debug, PartialEq)]
enum O {
    Trong,
    So(f64),
    /// Ô là chữ đọc được hai cách ("3.379"): app hiểu theo kiểu Việt Nam, nhắc người dùng
    Doan(f64),
    Sai,
}

fn doc_so(v: Option<&Value>) -> O {
    let s = match v {
        None | Some(Value::Null) => return O::Trong,
        Some(Value::Number(n)) => return n.as_f64().filter(|x| x.is_finite()).map_or(O::Sai, O::So),
        Some(Value::String(s)) => s,
        Some(_) => return O::Sai,
    };
    let s: String = s.chars().filter(|c| !c.is_whitespace() && *c != 'đ' && *c != '₫').collect();
    if s.is_empty() || s == "-" {
        return O::Trong;
    }
    let (am, than) = s.strip_prefix('-').map_or((false, s.as_str()), |r| (true, r));
    if !than.chars().any(|c| c.is_ascii_digit()) || !than.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return O::Sai;
    }
    let (cham, phay) = (than.matches('.').count(), than.matches(',').count());
    // Dấu đứng sau cùng là dấu thập phân khi có cả hai loại dấu; một loại dấu lặp lại là dấu ngăn hàng nghìn
    let thap_phan = match (cham, phay) {
        (0, 0) => None,
        (_, 0) if cham > 1 => None,
        (0, _) if phay > 1 => None,
        (1, 0) => (than.rsplit('.').next().map(str::len) != Some(3)).then_some('.'),
        (0, 1) => Some(','),
        _ => than.chars().rev().find(|c| !c.is_ascii_digit()),
    };
    if thap_phan.is_some_and(|c| than.matches(c).count() > 1) {
        return O::Sai;
    }
    let sach: String = than.chars().filter_map(|c| if Some(c) == thap_phan { Some('.') } else { c.is_ascii_digit().then_some(c) }).collect();
    let Ok(so) = sach.parse::<f64>() else { return O::Sai };
    let so = if am { -so } else { so };
    let mot_dau_ba_so = cham + phay == 1 && than.rsplit(['.', ',']).next().map(str::len) == Some(3);
    if mot_dau_ba_so { O::Doan(so) } else { O::So(so) }
}

fn van_de(dong: usize, cot: usize, muc: &str, noi_dung: String, cau: String, ma: IssueCode) -> IssueDto {
    IssueDto {
        line: dong,
        severity: muc.to_string(),
        message: cau,
        cell: format!("{}{dong}", column_letter(cot)),
        content: noi_dung,
        code: ma.as_str().to_string(),
        hint: hints::hint(ma).to_string(),
    }
}

/// Kết quả so hàng tiêu đề với các cột cần có; `None` = không có hàng tiêu đề để so.
pub fn bao_cao_cot(f: &FileNangLuong, rows: &[Vec<String>], header_row: i32) -> Option<HeaderReport> {
    split_header(rows, header_row).ok().map(|(h, _)| header_report_for(&f.cot_sheet(), h))
}

/// Đọc cả vùng. `Err` = không đồng bộ được (thiếu cột, không có hàng tiêu đề, không có ngày nào).
pub fn doc(f: &FileNangLuong, rows: &[Vec<Value>], header_row: i32, today: NaiveDate) -> Result<KetQua, String> {
    let dau = bang_chu(&rows[..rows.len().min(header_row.max(0) as usize)]);
    let (tieu_de, _) = split_header(&dau, header_row)?;
    let tim = |ten: &str| tieu_de.iter().position(|h| norm_header(h) == norm_header(ten));
    let can = f.cot_sheet();
    let thieu: Vec<&str> = can.iter().map(|(ten, _)| *ten).filter(|ten| tim(ten).is_none()).collect();
    if !thieu.is_empty() {
        return Err(missing_columns_text(&thieu, tieu_de));
    }
    let vi_tri = |ten: &str| tim(ten).expect("đã kiểm đủ cột");
    let mut kq = KetQua {
        cot: can.iter().map(|(ten, _)| { let i = vi_tri(ten); SyncColumn { expected: ten.to_string(), letter: column_letter(i), header: tieu_de[i].clone() } }).collect(),
        ..Default::default()
    };
    let (c_ngay, c_nguoi) = (vi_tri(COT_NGAY), vi_tri(COT_NGUOI_NHAP));
    let c_su_kien = f.co_su_kien.then(|| vi_tri(COT_SU_KIEN));
    let c_so: Vec<usize> = f.so.iter().map(|c| vi_tri(c.sheet)).collect();
    // (dòng trong Sheet, số liệu) theo ngày; ngày lặp lại thì dòng dưới thay dòng trên
    let mut theo_ngay: BTreeMap<NaiveDate, (usize, NgaySo)> = BTreeMap::new();

    for (i, r) in rows.iter().enumerate().skip(header_row as usize) {
        let dong = i + 1;
        let cac_o: Vec<O> = c_so.iter().map(|c| doc_so(r.get(*c))).collect();
        let nguoi_nhap = chu(r.get(c_nguoi));
        // Dòng chưa nhập: Sheet hay điền sẵn ngày, đơn giá và kéo sẵn công thức; chỉ số đồng hồ còn trống, tổng không có
        let chua_nhap = f.nhap.iter().all(|n| matches!(cac_o[*n], O::Trong))
            && !matches!(cac_o[f.tong], O::So(x) | O::Doan(x) if x > 0.0);
        if chua_nhap {
            kq.dong_trong += 1;
            continue;
        }
        kq.tong_dong += 1;
        let chu_ngay = chu(r.get(c_ngay));
        let Some(ngay) = doc_ngay(r.get(c_ngay)) else {
            kq.dong_loi += 1;
            kq.loi.push(van_de(dong, c_ngay, "ERROR", chu_ngay, "Ngày không hợp lệ: dòng này không được đồng bộ".into(), IssueCode::BadDate));
            continue;
        };
        if ngay > today {
            kq.dong_loi += 1;
            kq.loi.push(van_de(dong, c_ngay, "ERROR", ngay.format("%d/%m/%Y").to_string(), "Ngày chưa tới: dòng này không được đồng bộ".into(), IssueCode::FutureDate));
            continue;
        }
        for (k, o) in cac_o.iter().enumerate() {
            let (cot, ten) = (c_so[k], f.so[k].sheet);
            match o {
                O::Trong if k == f.tong => {
                    kq.loi.push(van_de(dong, cot, "WARNING", String::new(), format!("Thiếu {ten}: vẫn đồng bộ, Tổng quan không tính ngày này"), IssueCode::MissingValue));
                }
                O::Sai => {
                    kq.loi.push(van_de(dong, cot, "WARNING", chu(r.get(cot)), format!("{ten} không phải số: để trống ô này"), IssueCode::Other));
                }
                O::Doan(x) => {
                    let doc = crate::nang_luong::logic::viet_so(*x, crate::nang_luong::cot::So::Luong);
                    kq.loi.push(van_de(dong, cot, "WARNING", chu(r.get(cot)), format!("{ten} là chữ, không phải số: app đọc là {doc}"), IssueCode::Other));
                }
                _ => {}
            }
        }
        let so = cac_o.iter().map(|o| if let O::So(x) | O::Doan(x) = o { Some(*x) } else { None }).collect();
        let moi = NgaySo { ngay, su_kien: c_su_kien.map(|c| chu(r.get(c))).unwrap_or_default(), nguoi_nhap, so };
        if let Some((cu, _)) = theo_ngay.insert(ngay, (dong, moi)) {
            kq.loi.push(van_de(dong, c_ngay, "WARNING", ngay.format("%d/%m/%Y").to_string(), format!("Trùng ngày với dòng {cu}: app lấy dòng này, bỏ dòng {cu}"), IssueCode::Other));
        }
    }
    if theo_ngay.is_empty() {
        return Err("Không đọc được dòng nào có ngày hợp lệ và có số liệu, giữ nguyên dữ liệu cũ.".to_string());
    }
    kq.ngay = theo_ngay.into_values().map(|(_, n)| n).collect();
    kq.loi.sort_by_key(|l| l.severity != "ERROR");
    Ok(kq)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nang_luong::cot::{DIEN, FILES, NUOC_CAP};
    use serde_json::json;

    fn homnay() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 23).unwrap()
    }
    fn d(m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, day).unwrap()
    }
    fn hang(v: Value) -> Vec<Value> {
        v.as_array().unwrap().clone()
    }

    #[test]
    fn doc_so_chu_va_so() {
        for (v, o) in [
            (json!(3379), O::So(3379.0)),
            (json!(12.5), O::So(12.5)),
            (json!(""), O::Trong),
            (json!(" - "), O::Trong),
            (json!("3.379"), O::Doan(3379.0)),
            (json!("3,379"), O::Doan(3.379)),
            (json!("7.184.600 đ"), O::So(7184600.0)),
            (json!("1.234,5"), O::So(1234.5)),
            (json!("1,234.5"), O::So(1234.5)),
            (json!("12,5"), O::So(12.5)),
            (json!("-3"), O::So(-3.0)),
            (json!("#REF!"), O::Sai),
            (json!("12 Kw"), O::Sai),
            (json!("1.2,3.4"), O::Sai),
            (json!(true), O::Sai),
        ] {
            assert_eq!(doc_so(Some(&v)), o, "{v}");
        }
        assert_eq!(doc_so(None), O::Trong);
    }

    #[test]
    fn doc_ngay_so_va_chu() {
        assert_eq!(doc_ngay(Some(&json!(46370))), Some(d(12, 14)));
        assert_eq!(doc_ngay(Some(&json!("14/12/2026"))), Some(d(12, 14)));
        for v in [json!(12), json!("31/02/2026"), json!("Tổng"), json!("")] {
            assert_eq!(doc_ngay(Some(&v)), None, "{v}");
        }
    }

    fn nuoc() -> Vec<Vec<Value>> {
        vec![
            // có cột CHỈ SỐ CỦ (không dùng), tiêu đề xuống dòng và chữ thường
            hang(json!(["Ngày", "CHỈ SỐ CỦ", "CHỈ SỐ\nMỚI", "TỔNG/M3", "ĐƠN GIÁ", "THÀNH TIỀN", "USER NHẬP"])),
            hang(json!([46357, 100, 150, 50, 15700, 785000, "ktv01"])),
            hang(json!(["02/12/2026", 150, 210, "", 15700, "", "ktv02"])),
            hang(json!(["hôm qua", 210, 260, 50, 15700, 785000, "ktv02"])),
            hang(json!([46357, 100, 155, 55, 15700, 863500, "ktv03"])),
            hang(json!([])),
            // điền sẵn ngày + công thức, chưa nhập chỉ số
            hang(json!([46382, 260, "", -260, 15700, -4082000, ""])),
            hang(json!([46500, 260, 300, 40, 15700, 628000, "ktv01"])),
        ]
    }

    #[test]
    fn doc_ca_sheet() {
        let kq = doc(&FILES[NUOC_CAP], &nuoc(), 1, homnay()).unwrap();
        assert_eq!((kq.tong_dong, kq.dong_trong, kq.dong_loi), (5, 2, 2));
        assert_eq!(kq.ngay.len(), 2);
        assert_eq!(kq.ngay[0], NgaySo { ngay: d(12, 1), su_kien: String::new(), nguoi_nhap: "ktv03".into(), so: vec![Some(155.0), Some(55.0), Some(15700.0), Some(863500.0)] });
        assert_eq!(kq.ngay[1].so, [Some(210.0), None, Some(15700.0), None]);
        let loi: Vec<_> = kq.loi.iter().map(|l| (l.severity.as_str(), l.cell.as_str(), l.message.as_str())).collect();
        assert_eq!(
            loi,
            [
                ("ERROR", "A4", "Ngày không hợp lệ: dòng này không được đồng bộ"),
                ("ERROR", "A8", "Ngày chưa tới: dòng này không được đồng bộ"),
                ("WARNING", "D3", "Thiếu TỔNG/M3: vẫn đồng bộ, Tổng quan không tính ngày này"),
                ("WARNING", "A5", "Trùng ngày với dòng 2: app lấy dòng này, bỏ dòng 2"),
            ]
        );
        assert_eq!(kq.cot[1], SyncColumn { expected: "CHỈ SỐ MỚI".into(), letter: "C".into(), header: "CHỈ SỐ MỚI".into() });
    }

    #[test]
    fn thieu_cot_thi_khong_dong_bo() {
        let e = doc(&FILES[DIEN], &nuoc(), 1, homnay()).unwrap_err();
        assert!(e.starts_with("Không tìm thấy cột bắt buộc: SỰ KIỆN, CHỈ SỐ THẤP ĐIỂM"), "{e}");
        let r = bao_cao_cot(&FILES[NUOC_CAP], &bang_chu(&nuoc()), 1).unwrap();
        assert_eq!((r.expected, r.matched), (6, 6));
        assert!(doc(&FILES[NUOC_CAP], &nuoc(), 0, homnay()).is_err());
        assert!(doc(&FILES[NUOC_CAP], &nuoc()[..1], 1, homnay()).unwrap_err().starts_with("Không đọc được dòng nào"));
    }
}
