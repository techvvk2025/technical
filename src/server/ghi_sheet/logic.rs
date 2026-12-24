//! Phần thuần của ghi ngược lên Google Sheet: vị trí vùng đọc, so ô, lệnh gửi Google. Không database, không mạng.

use chrono::NaiveDate;
use serde_json::{json, Value};

use crate::server::import::text::{clean, key};
use crate::server::sheet_sync::parse::{classify_frequency, Frequency};

/// Các trường thiết bị ghi được lên Sheet: (khóa = tên trường khi ghép cột, tên hiện cho Admin).
pub const TRUONG_THIET_BI: [(&str, &str); 6] = [
    ("name", "Tên"),
    ("group", "Nhóm"),
    ("type_label", "Loại"),
    ("location", "Vị trí"),
    ("model_code", "Mã tài sản"),
    ("frequency", "Tần suất"),
];

/// Khóa của việc đổi ID thiết bị: `code|<nguồn>` (mỗi nguồn một việc, vì một ID có thể nằm ở nhiều Sheet).
pub const MA: &str = "code|";

pub fn la_ma(khoa: &str) -> bool {
    khoa.starts_with(MA)
}

pub fn ten_truong(khoa: &str) -> &'static str {
    if la_ma(khoa) {
        return "ID thiết bị";
    }
    TRUONG_THIET_BI.iter().find(|t| t.0 == khoa).map_or("Nội dung", |t| t.1)
}

/// Góc trên trái của vùng đọc (dòng, cột tính từ 0) và dòng cuối của vùng (nếu vùng có giới hạn).
/// `None` = vùng đặt tên: không biết nằm ở đâu nên không ghi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VungDoc {
    pub dong: usize,
    pub cot: usize,
    pub dong_cuoi: Option<usize>,
}

pub fn vung_doc(range: &str) -> Option<VungDoc> {
    let o = match range.rsplit_once('!') {
        Some((_, o)) => o,
        None => range,
    };
    // "Cột", "Cột + dòng" hoặc chỉ dòng
    let tach = |s: &str| -> Option<(Option<usize>, Option<usize>)> {
        let s = s.trim().replace('$', "").to_ascii_uppercase();
        let chu: String = s.chars().take_while(|c| c.is_ascii_uppercase()).collect();
        let so = &s[chu.len()..];
        if chu.len() > 3 || (chu.is_empty() && so.is_empty()) || !so.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let cot = (!chu.is_empty()).then(|| chu.bytes().fold(0, |n, b| n * 26 + (b - b'A' + 1) as usize) - 1);
        let dong = if so.is_empty() { None } else { Some(so.parse::<usize>().ok()?.checked_sub(1)?) };
        Some((cot, dong))
    };
    let (dau, cuoi) = o.split_once(':')?;
    let ((cot, dong), (_, dong_cuoi)) = (tach(dau)?, tach(cuoi)?);
    Some(VungDoc { dong: dong.unwrap_or(0), cot: cot.unwrap_or(0), dong_cuoi })
}

/// Hai giá trị của một trường có coi là giống nhau không (cùng cách so với lúc đồng bộ Sheet vào app).
pub fn giong(khoa: &str, a: &str, b: &str) -> bool {
    match khoa {
        "group" => key(a) == key(b),
        "frequency" => tan_suat(a) == tan_suat(b),
        _ => clean(a) == clean(b),
    }
}

fn tan_suat(s: &str) -> String {
    match classify_frequency(s) {
        Frequency::Unknown(raw) => raw,
        f => f.label_and_months().0,
    }
}

/// So một ô đang có trên Sheet với giá trị cũ / mới của lần sửa trong app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoO {
    /// Sheet đã có sẵn giá trị mới
    DaCo,
    /// Sheet còn giá trị cũ: ghi được
    GhiDuoc,
    /// Sheet đã bị sửa khác đi
    XungDot,
}

pub fn so_o(khoa: &str, cu: &str, moi: &str, sheet: &str) -> SoO {
    // Đồng bộ không xóa mã tài sản, tần suất trong app khi ô Sheet trống, nên ô trống ở hai cột này không phải "có người sửa"
    let trong_ok = matches!(khoa, "model_code" | "frequency") && clean(sheet).is_empty();
    if giong(khoa, moi, sheet) {
        SoO::DaCo
    } else if trong_ok || giong(khoa, cu, sheet) {
        SoO::GhiDuoc
    } else {
        SoO::XungDot
    }
}

/// Giá trị một ô sẽ ghi. Chữ luôn gửi dạng chữ (không bao giờ thành công thức); ngày gửi số ngày kèm định dạng dd/MM/yyyy.
#[derive(Debug, Clone, PartialEq)]
pub enum O {
    Chu(String),
    Ngay(NaiveDate),
    So(f64),
}

/// Lệnh ghi một ô (dòng, cột tính từ 0): chỉ đổi giá trị ô đó.
pub fn lenh_o(gid: i64, dong: usize, cot: usize, o: &O) -> Value {
    let (o, fields) = match o {
        O::Chu(t) if t.is_empty() => (json!({}), "userEnteredValue"),
        O::Chu(t) => (json!({ "userEnteredValue": { "stringValue": t } }), "userEnteredValue"),
        O::So(n) => (json!({ "userEnteredValue": { "numberValue": n } }), "userEnteredValue"),
        O::Ngay(d) => {
            let so = (*d - NaiveDate::from_ymd_opt(1899, 12, 30).expect("mốc ngày của Google Sheet")).num_days();
            (
                json!({ "userEnteredValue": { "numberValue": so },
                        "userEnteredFormat": { "numberFormat": { "type": "DATE", "pattern": "dd/MM/yyyy" } } }),
                "userEnteredValue,userEnteredFormat.numberFormat",
            )
        }
    };
    json!({ "updateCells": {
        "rows": [{ "values": [o] }], "fields": fields,
        "start": { "sheetId": gid, "rowIndex": dong, "columnIndex": cot },
    } })
}

/// Lệnh thêm một dòng trống ở vị trí `dong`. Chèn dòng (không ghi vào dòng có sẵn) nên không đè lên nội dung ai vừa gõ.
/// `theo_tren`: lấy định dạng của dòng trên (không dùng khi dòng trên là hàng tiêu đề).
pub fn lenh_them_dong(gid: i64, dong: usize, so_dong_tab: usize, theo_tren: bool) -> Value {
    if dong >= so_dong_tab {
        json!({ "appendDimension": { "sheetId": gid, "dimension": "ROWS", "length": dong + 1 - so_dong_tab } })
    } else {
        json!({ "insertDimension": { "range": { "sheetId": gid, "dimension": "ROWS", "startIndex": dong, "endIndex": dong + 1 }, "inheritFromBefore": theo_tren } })
    }
}

pub fn lenh_xoa_dong(gid: i64, dong: usize) -> Value {
    json!({ "deleteDimension": { "range": { "sheetId": gid, "dimension": "ROWS", "startIndex": dong, "endIndex": dong + 1 } } })
}

/// Chép công thức của một ô xuống dòng mới (như kéo công thức xuống bằng tay).
pub fn lenh_chep_cong_thuc(gid: i64, tu_dong: usize, den_dong: usize, cot: usize) -> Value {
    let vung = |d: usize| json!({ "sheetId": gid, "startRowIndex": d, "endRowIndex": d + 1, "startColumnIndex": cot, "endColumnIndex": cot + 1 });
    json!({ "copyPaste": { "source": vung(tu_dong), "destination": vung(den_dong), "pasteType": "PASTE_FORMULA" } })
}

/// Cách điền một cột ở dòng thêm mới, tùy cột đó trên Sheet là chữ hay công thức.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CachDien {
    GiaTri,
    /// Mỗi dòng một công thức: chép công thức dòng trên
    ChepCongThuc,
    /// Một công thức tự tràn cho cả cột: ghi chữ vào sẽ làm hỏng cả cột, nên để trống
    BoTrong,
}

/// `cot` = nội dung công thức của cột từ hàng tiêu đề đến dòng dữ liệu cuối (ô không phải công thức = rỗng).
pub fn cach_dien(cot: &[&str]) -> CachDien {
    let la = |s: &&str| s.starts_with('=');
    let tran = |s: &&str| {
        let s = s.to_uppercase();
        s.starts_with('=') && ["ARRAYFORMULA", "QUERY", "FILTER", "IMPORTRANGE", "SORT", "UNIQUE", "MAP(", "BYROW", "SCAN", "{"].iter().any(|t| s.contains(t))
    };
    let cuoi = cot.last();
    if cuoi.is_some_and(la) && (!cuoi.is_some_and(tran) || cot.len() >= 2 && la(&cot[cot.len() - 2])) {
        CachDien::ChepCongThuc
    } else if cot.iter().any(|s| tran(s)) {
        CachDien::BoTrong
    } else {
        CachDien::GiaTri
    }
}

/// Dấu vân tay `<băm>#<lần thứ n>` tách thành (băm, n).
pub fn tach_van_tay(fp: &str) -> Option<(&str, u32)> {
    let (bam, n) = fp.rsplit_once('#')?;
    Some((bam, n.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vi_tri_vung_doc() {
        let v = |dong, cot, dong_cuoi| Some(VungDoc { dong, cot, dong_cuoi });
        assert_eq!(vung_doc("A:Z"), v(0, 0, None));
        assert_eq!(vung_doc("Lịch sử!A:Z"), v(0, 0, None));
        assert_eq!(vung_doc("'Tab ! lạ'!$C$5:AA200"), v(4, 2, Some(199)));
        assert_eq!(vung_doc("AB3:AC"), v(2, 27, None));
        for lạ in ["DanhSach", "Tab!DanhSach", "A0:Z", "ABCD:Z", ""] {
            assert_eq!(vung_doc(lạ), None, "{lạ}");
        }
    }

    #[test]
    fn so_o_tren_sheet() {
        assert_eq!(so_o("location", "Sảnh A", "Sảnh B", " Sảnh  A "), SoO::GhiDuoc);
        assert_eq!(so_o("location", "Sảnh A", "Sảnh B", "Sảnh B"), SoO::DaCo);
        assert_eq!(so_o("location", "Sảnh A", "Sảnh B", "Sảnh C"), SoO::XungDot);
        assert_eq!(so_o("location", "Sảnh A", "Sảnh B", ""), SoO::XungDot);
        assert_eq!(so_o("frequency", "1 năm", "6 tháng", "12 tháng"), SoO::GhiDuoc);
        assert_eq!(so_o("frequency", "1 năm", "6 tháng", ""), SoO::GhiDuoc);
        assert_eq!(so_o("frequency", "1 năm", "Chưa đặt", ""), SoO::DaCo);
        assert_eq!(so_o("model_code", "TS1", "TS2", ""), SoO::GhiDuoc);
        assert_eq!(so_o("group", "Âm thanh", "Ánh sáng", "ÂM THANH"), SoO::GhiDuoc);
    }

    #[test]
    fn cot_cong_thuc() {
        assert_eq!(cach_dien(&["", "", ""]), CachDien::GiaTri);
        assert_eq!(cach_dien(&[]), CachDien::GiaTri);
        assert_eq!(cach_dien(&["", "=VLOOKUP(B2,X:Y,2,0)", "=VLOOKUP(B3,X:Y,2,0)"]), CachDien::ChepCongThuc);
        assert_eq!(cach_dien(&["=ArrayFormula(IF(B:B=\"\",,1))", "", ""]), CachDien::BoTrong);
        assert_eq!(cach_dien(&["", "=ARRAYFORMULA(B2:B)"]), CachDien::BoTrong);
        assert_eq!(cach_dien(&["", "=INDEX(FILTER(A:A,B:B=B2),1)", "=INDEX(FILTER(A:A,B:B=B3),1)"]), CachDien::ChepCongThuc);
        assert_eq!(cach_dien(&["", "=A2", ""]), CachDien::GiaTri, "dòng cuối đã gõ chữ thì ghi chữ");
    }

    #[test]
    fn lenh_gui_google() {
        assert_eq!(lenh_o(7, 0, 0, &O::Chu(String::new()))["updateCells"]["rows"][0]["values"][0], json!({}), "xóa trắng ô");
        let l = lenh_o(7, 3, 2, &O::Chu("=1+1".into()));
        assert_eq!(l["updateCells"]["rows"][0]["values"][0]["userEnteredValue"], json!({ "stringValue": "=1+1" }));
        assert_eq!(l["updateCells"]["start"], json!({ "sheetId": 7, "rowIndex": 3, "columnIndex": 2 }));
        assert_eq!(l["updateCells"]["fields"], "userEnteredValue");
        let n = lenh_o(7, 3, 0, &O::Ngay(NaiveDate::from_ymd_opt(2026, 12, 9).unwrap()));
        assert_eq!(n["updateCells"]["rows"][0]["values"][0]["userEnteredValue"]["numberValue"], 46365);
        assert_eq!(lenh_them_dong(7, 5, 1000, true)["insertDimension"]["range"]["startIndex"], 5);
        assert_eq!(lenh_them_dong(7, 1000, 1000, true)["appendDimension"]["length"], 1);
        assert_eq!(lenh_xoa_dong(7, 5)["deleteDimension"]["range"]["endIndex"], 6);
        assert_eq!(tach_van_tay("abc#12"), Some(("abc", 12)));
        assert_eq!(tach_van_tay("manual:1"), None);
    }
}
