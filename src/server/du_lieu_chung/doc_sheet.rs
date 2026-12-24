//! Đọc một tab Google Sheet thành các dòng của danh sách. Đọc từng khúc và chỉ giữ các cột đã ghép, nên Sheet lớn
//! không chiếm nhiều bộ nhớ. Phần ghi lên Sheet nằm ở `ghi`.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::NaiveDate;
use serde_json::Value;

use crate::api::du_lieu_chung::{Cot, Kieu};
use crate::api::import::IssueDto;
use crate::api::sheet_sources::HeaderReport;
use crate::api::sheet_sync::{SyncColumn, MAX_LIST};
use crate::server::import::report::IssueCode;
use crate::server::import::text::clean;
use crate::server::sheet_sync::hints;
use crate::server::sheet_sync::parse::{norm_header, parse_date};
use crate::server::sheets::{self, column_letter, GoogleApp, SheetError};

/// Số dòng mỗi lần đọc.
const KHUC: usize = 5_000;
/// Số dòng tối đa của một nguồn (máy chủ giữ các dòng trong bộ nhớ khi so sánh).
pub const DONG_TOI_DA: usize = 200_000;
/// Độ dài tối đa của một ô.
pub const CHU_TOI_DA: usize = 1_000;

/// Một dòng đã đọc. `o` cùng thứ tự với cột của danh sách: ngày dạng `2026-12-23`, số dạng `12.5`, `None` = trống.
#[derive(Clone, Debug, PartialEq)]
pub struct Dong {
    pub ma: String,
    pub o: Vec<Option<String>>,
}

#[derive(Debug, Default)]
pub struct KetQua {
    pub dong: Vec<Dong>,
    /// Dòng có dữ liệu (không tính dòng trống)
    pub tong: usize,
    pub trong: usize,
    /// Dòng bị bỏ qua
    pub dong_loi: usize,
    /// Tối đa `MAX_LIST` mục; `con_loi` = còn nữa
    pub loi: Vec<IssueDto>,
    pub con_loi: bool,
    pub cot: Vec<SyncColumn>,
    pub bao_cao: Option<HeaderReport>,
}

/// Không đọc được. `thieu_cot` = đọc được Sheet nhưng cột đã ghép không còn.
#[derive(Debug)]
pub struct Loi {
    pub cau: String,
    pub thieu_cot: bool,
    pub bao_cao: Option<HeaderReport>,
}

impl Loi {
    pub fn khong_doc(cau: String) -> Self {
        Self { cau, thieu_cot: false, bao_cao: None }
    }
}

pub fn ten_tab(tab: &str) -> String {
    format!("'{}'", tab.replace('\'', "''"))
}

/// Vùng lưu ở `sheet_sources.sheet_range`: tới cột tiêu đề cuối cùng.
pub fn vung(tab: &str, so_cot: usize) -> String {
    format!("{}!A:{}", ten_tab(tab), column_letter(so_cot.saturating_sub(1)))
}

pub fn cau_loi(e: &SheetError, sheet_id: &str, tab: &str) -> String {
    sheets::user_message(e, sheet_id, &ten_tab(tab), sheets::service_account_email(GoogleApp::CommonData).as_deref())
}

/// So các tiêu đề đã ghép với hàng tiêu đề đọc được.
pub fn bao_cao(cot: &[Cot], ghep: &BTreeMap<String, String>, tieu_de: &[String]) -> HeaderReport {
    let co: HashSet<String> = tieu_de.iter().map(|h| norm_header(h)).collect();
    let mut r = HeaderReport { expected: cot.len(), ..Default::default() };
    for c in cot {
        match ghep.get(&c.key) {
            Some(h) if co.contains(&norm_header(h)) => r.matched += 1,
            // Cột đã ghép mà Sheet không còn: dừng (nếu cứ đồng bộ thì cột đó trong app bị xóa trắng)
            Some(h) => r.missing_required.push(h.clone()),
            None if c.bat_buoc => r.missing_required.push(c.ten.clone()),
            None => {}
        }
    }
    r.read = tieu_de.iter().enumerate().filter(|(_, h)| !h.is_empty()).map(|(i, h)| (column_letter(i), h.clone())).collect();
    r
}

/// "12", "12,5", "1.234,5", "1.234" (kiểu Việt Nam) → số dạng chuẩn. `None` = không phải số.
fn doc_so(v: &Value) -> Option<String> {
    let so = match v {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => {
            let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
            let nghin = |s: &str| {
                let (dau, duoi) = s.trim_start_matches('-').split_once('.').unwrap_or((s, ""));
                !duoi.is_empty() && (1..=3).contains(&dau.len()) && duoi.split('.').all(|p| p.len() == 3)
            };
            let s = if s.contains(',') { s.replace('.', "").replacen(',', ".", 1) } else if nghin(&s) { s.replace('.', "") } else { s };
            if !s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-')) {
                return None;
            }
            s.parse::<f64>().ok()?
        }
        _ => return None,
    };
    so.is_finite().then(|| so.to_string())
}

/// Ô ngày thật là số ngày tính từ 30/12/1899; ô gõ chữ là "14/12/2026".
fn doc_ngay(v: &Value) -> Option<NaiveDate> {
    match v {
        // 01/01/1950 .. 31/12/2100
        Value::Number(n) => {
            let so = n.as_f64().filter(|s| (18264.0..73416.0).contains(s))?;
            NaiveDate::from_ymd_opt(1899, 12, 30)?.checked_add_signed(chrono::Duration::days(so as i64))
        }
        Value::String(s) => parse_date(s),
        _ => None,
    }
}

/// Giá trị chuẩn của một ô Sheet, cùng cách với lúc đồng bộ. Ngày, số không đọc được thì trả nguyên chữ (để báo xung đột).
pub fn chuan_o(kieu: Kieu, chu: &str, so: Option<f64>) -> Option<String> {
    let chu = clean(chu).chars().take(CHU_TOI_DA).collect::<String>();
    if chu.is_empty() {
        return None;
    }
    let goc = so.map_or_else(|| Value::from(chu.as_str()), Value::from);
    match kieu {
        Kieu::Ngay => Some(doc_ngay(&goc).map_or(chu, |d| d.to_string())),
        Kieu::So => Some(doc_so(&goc).unwrap_or(chu)),
        _ => Some(chu),
    }
}

/// Chữ người dùng nhập trong app → giá trị chuẩn. `Err` = câu báo.
pub fn doc_nhap(c: &Cot, nhap: &str) -> Result<Option<String>, String> {
    let chu = clean(nhap);
    if chu.is_empty() {
        return if c.bat_buoc { Err(format!("{} không được để trống", c.ten)) } else { Ok(None) };
    }
    if chu.chars().count() > CHU_TOI_DA {
        return Err(format!("{} dài quá {CHU_TOI_DA} ký tự", c.ten));
    }
    match c.kieu {
        Kieu::Ngay => chu.parse::<NaiveDate>().ok().or_else(|| parse_date(&chu)).map(|d| Some(d.to_string())).ok_or_else(|| format!("{} không đúng, nhập dạng ngày/tháng/năm", c.ten)),
        Kieu::So => doc_so(&Value::from(chu.as_str())).map(Some).ok_or_else(|| format!("{} phải là số", c.ten)),
        _ => Ok(Some(chu)),
    }
}

fn rong(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        _ => false,
    }
}

/// Đổi các dòng thô thành dòng của danh sách. Thuần: không mạng, không database.
pub struct BoDoc<'a> {
    cot: &'a [Cot],
    /// Vị trí cột trong Sheet của từng cột danh sách
    pub vi_tri: Vec<Option<usize>>,
    i_ma: usize,
    i_ten: usize,
    da_co: HashMap<String, usize>,
    pub kq: KetQua,
}

impl<'a> BoDoc<'a> {
    /// `Err` = thiếu cột đã ghép hoặc cột bắt buộc.
    pub fn moi(cot: &'a [Cot], ghep: &BTreeMap<String, String>, tieu_de: &[String]) -> Result<Self, Loi> {
        let bc = bao_cao(cot, ghep, tieu_de);
        if !bc.missing_required.is_empty() {
            let cau = format!("Không thấy cột trong Sheet: {}. Kiểm tra hàng tiêu đề hoặc bấm Sửa để ghép lại cột.", bc.missing_required.join(", "));
            return Err(Loi { cau, thieu_cot: true, bao_cao: Some(bc) });
        }
        let tim = |h: &String| tieu_de.iter().position(|t| norm_header(t) == norm_header(h));
        let vi_tri: Vec<Option<usize>> = cot.iter().map(|c| ghep.get(&c.key).and_then(tim)).collect();
        let cua = |key: &str| cot.iter().position(|c| c.key == key).expect("cột gốc luôn có");
        let ten_cot = cot
            .iter()
            .zip(&vi_tri)
            .map(|(c, v)| SyncColumn {
                expected: c.ten.clone(),
                letter: v.map(column_letter).unwrap_or_default(),
                header: v.map(|i| tieu_de[i].clone()).unwrap_or_default(),
            })
            .collect();
        let (i_ma, i_ten) = (cua("ma"), cua("ten"));
        Ok(Self { cot, vi_tri, i_ma, i_ten, da_co: HashMap::new(), kq: KetQua { cot: ten_cot, bao_cao: Some(bc), ..Default::default() } })
    }

    /// Cột cuối cùng trong Sheet cần đọc.
    fn cot_cuoi(&self) -> usize {
        self.vi_tri.iter().flatten().copied().max().unwrap_or(0)
    }

    /// Các cột cần đọc giá trị gốc (Ngày, Số): chữ hiển thị tùy cách Sheet định dạng nên không dùng được.
    fn cot_gia_tri(&self) -> Vec<usize> {
        let mut v: Vec<usize> =
            self.cot.iter().zip(&self.vi_tri).filter(|(c, _)| matches!(c.kieu, Kieu::Ngay | Kieu::So)).filter_map(|(_, v)| *v).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    fn bao(&mut self, dong: usize, i: usize, muc: &str, noi_dung: &str, cau: String, ma: IssueCode, cach_sua: &str) {
        if self.kq.loi.len() >= MAX_LIST {
            self.kq.con_loi = true;
            return;
        }
        self.kq.loi.push(IssueDto {
            line: dong,
            severity: muc.into(),
            message: cau,
            cell: self.vi_tri[i].map(|c| format!("{}{dong}", column_letter(c))).unwrap_or_default(),
            content: noi_dung.chars().take(200).collect(),
            code: ma.as_str().into(),
            hint: if cach_sua.is_empty() { hints::hint(ma).into() } else { cach_sua.into() },
        });
    }

    /// `dau` = số thứ tự trong Sheet của dòng đầu khúc; `gia_tri[cột][i]` = giá trị gốc của cột Ngày / Số ở dòng i.
    pub fn them_khuc(&mut self, dau: usize, chu: &[Vec<String>], gia_tri: &HashMap<usize, Vec<Value>>) {
        for (k, r) in chu.iter().enumerate() {
            let dong = dau + k;
            let o_chu: Vec<String> =
                self.vi_tri.iter().map(|v| v.and_then(|i| r.get(i)).map(|s| clean(s).chars().take(CHU_TOI_DA).collect()).unwrap_or_default()).collect();
            if o_chu.iter().all(String::is_empty) {
                self.kq.trong += 1;
                continue;
            }
            self.kq.tong += 1;
            let ma = o_chu[self.i_ma].clone();
            let thieu = if ma.is_empty() { Some(self.i_ma) } else if o_chu[self.i_ten].is_empty() { Some(self.i_ten) } else { None };
            if let Some(i) = thieu {
                self.kq.dong_loi += 1;
                let cau = format!("Thiếu {}: bỏ qua dòng này", self.cot[i].ten);
                self.bao(dong, i, "ERROR", "", cau, IssueCode::MissingValue, "");
                continue;
            }
            if let Some(truoc) = self.da_co.get(&ma).copied() {
                self.kq.dong_loi += 1;
                let i = self.i_ma;
                self.bao(dong, i, "ERROR", &ma, format!("Mã {ma} đã có ở dòng {truoc}: bỏ qua dòng này"), IssueCode::Duplicate, "Mỗi mã chỉ dùng cho một dòng trong Sheet. Đổi mã hoặc xóa dòng thừa rồi đồng bộ lại.");
                continue;
            }
            self.da_co.insert(ma.clone(), dong);
            let mut o: Vec<Option<String>> = Vec::with_capacity(self.cot.len());
            for (i, chu) in o_chu.into_iter().enumerate() {
                let kieu = self.cot[i].kieu;
                if !matches!(kieu, Kieu::Ngay | Kieu::So) {
                    o.push((!chu.is_empty()).then_some(chu));
                    continue;
                }
                let goc = self.vi_tri[i].and_then(|c| gia_tri.get(&c)).and_then(|v| v.get(k));
                if rong(goc) {
                    o.push(None);
                    continue;
                }
                let goc = goc.expect("đã kiểm có giá trị");
                let doc = if kieu == Kieu::Ngay { doc_ngay(goc).map(|d| d.to_string()) } else { doc_so(goc) };
                if doc.is_none() {
                    let ten = self.cot[i].ten.clone();
                    let (cau, ma_loi, cach) = if kieu == Kieu::Ngay {
                        (format!("{ten} \"{chu}\" không đúng: vẫn ghi dòng, để trống ô này"), IssueCode::BadDate, "")
                    } else {
                        (format!("{ten} \"{chu}\" không phải số: vẫn ghi dòng, để trống ô này"), IssueCode::Other, "Nhập lại ô này bằng số rồi đồng bộ lại.")
                    };
                    self.bao(dong, i, "WARNING", &chu, cau, ma_loi, cach);
                }
                o.push(doc);
            }
            self.kq.dong.push(Dong { ma, o });
        }
    }
}

/// Hàng tiêu đề của tab, đã làm sạch.
pub async fn doc_tieu_de(sheet_id: &str, tab: &str, hang: usize) -> Result<Vec<String>, SheetError> {
    let r = sheets::fetch_values(GoogleApp::CommonData, sheet_id, &format!("{}!{hang}:{hang}", ten_tab(tab))).await?;
    Ok(r.into_iter().next().unwrap_or_default().iter().map(|h| clean(h)).collect())
}

/// Đọc cả tab theo cột đã ghép.
pub async fn doc(sheet_id: &str, tab: &str, hang_tieu_de: usize, cot: &[Cot], ghep: &BTreeMap<String, String>) -> Result<KetQua, Loi> {
    let app = GoogleApp::CommonData;
    let loi = |e: SheetError| Loi::khong_doc(cau_loi(&e, sheet_id, tab));
    let tabs = sheets::tabs(app, sheet_id).await.map_err(loi)?;
    let Some(so_dong) = tabs.iter().find(|t| t.0 == tab).map(|t| t.1) else {
        return Err(Loi::khong_doc(format!("Không thấy tab \"{tab}\" trong file Sheet. Bấm Sửa để chọn lại tab.")));
    };
    let tieu_de = if hang_tieu_de > so_dong { Vec::new() } else { doc_tieu_de(sheet_id, tab, hang_tieu_de).await.map_err(loi)? };
    let mut bo = BoDoc::moi(cot, ghep, &tieu_de)?;
    let (cuoi, gia_tri) = (column_letter(bo.cot_cuoi()), bo.cot_gia_tri());
    let mut dau = hang_tieu_de + 1;
    while dau <= so_dong {
        let het = (dau + KHUC - 1).min(so_dong);
        let vung_chu = format!("{}!A{dau}:{cuoi}{het}", ten_tab(tab));
        let chu = sheets::fetch_values(app, sheet_id, &vung_chu).await.map_err(loi)?;
        let mut gt = HashMap::new();
        if !chu.is_empty() {
            for c in &gia_tri {
                let l = column_letter(*c);
                let v = sheets::fetch_cells(app, sheet_id, &format!("{}!{l}{dau}:{l}{het}", ten_tab(tab))).await.map_err(loi)?;
                gt.insert(*c, v.into_iter().map(|r| r.into_iter().next().unwrap_or(Value::Null)).collect::<Vec<_>>());
            }
        }
        bo.them_khuc(dau, &chu, &gt);
        if bo.kq.tong > DONG_TOI_DA {
            return Err(Loi::khong_doc(format!("Tab này có hơn {} dòng dữ liệu, vượt mức một nguồn đọc được. Hãy tách thành nhiều tab, mỗi tab một nguồn.", crate::components::format::fmt_int(DONG_TOI_DA as i64))));
        }
        dau = het + 1;
    }
    if bo.kq.dong.is_empty() {
        let cau = "Không đọc được dòng nào có đủ ID Hạng mục và Tên hạng mục, giữ nguyên dữ liệu cũ.".to_string();
        return Err(Loi { cau, thieu_cot: false, bao_cao: bo.kq.bao_cao });
    }
    Ok(bo.kq)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::du_lieu_chung::cot_goc;
    use serde_json::json;

    fn chu(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn ghep(v: &[(&str, &str)]) -> BTreeMap<String, String> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn so_kieu_viet_nam() {
        for (v, kq) in [(json!(12.5), Some("12.5")), (json!("1.234,5"), Some("1234.5")), (json!("1.234"), Some("1234")), (json!("12.5"), Some("12.5")), (json!("12,5"), Some("12.5")), (json!("-3"), Some("-3")), (json!("5 cái"), None), (json!(true), None)] {
            assert_eq!(doc_so(&v).as_deref(), kq, "{v}");
        }
    }

    #[test]
    fn o_sheet_va_chu_nhap_ra_cung_gia_tri() {
        let c = |kieu, bat_buoc| Cot { ten: "Cột".into(), kieu, bat_buoc, ..Default::default() };
        assert_eq!(chuan_o(Kieu::Ngay, "5-Th1", Some(46027.0)).as_deref(), Some("2026-01-05"));
        assert_eq!(doc_nhap(&c(Kieu::Ngay, false), "05/01/2026").unwrap().as_deref(), Some("2026-01-05"));
        assert_eq!(doc_nhap(&c(Kieu::Ngay, false), "2026-01-05").unwrap().as_deref(), Some("2026-01-05"));
        assert_eq!((chuan_o(Kieu::So, "1.200", Some(1200.0)), doc_nhap(&c(Kieu::So, false), "1.200").unwrap()), (Some("1200".into()), Some("1200".into())));
        assert_eq!(chuan_o(Kieu::So, "5 cái", None).as_deref(), Some("5 cái"), "không đọc được: giữ chữ để báo xung đột");
        assert_eq!(chuan_o(Kieu::Chu, " Kho  A ", None).as_deref(), Some("Kho A"));
        assert_eq!(chuan_o(Kieu::Chu, "", None), None);
        assert!(doc_nhap(&c(Kieu::So, false), "abc").is_err() && doc_nhap(&c(Kieu::Ngay, false), "31/02/2026").is_err());
        assert!(doc_nhap(&c(Kieu::Chu, true), " ").unwrap_err().contains("để trống"));
    }

    #[test]
    fn doc_dong_bo_dong_loi_va_giu_dong_sai_ngay() {
        let cot = cot_goc(None);
        let td = chu(&["TÊN", "MÃ CSVC", "NGÀY NHẬP", "GHI CHÚ"]);
        let g = ghep(&[("ma", "Mã CSVC"), ("ten", "TÊN"), ("ngay", "NGÀY NHẬP")]);
        let mut b = BoDoc::moi(&cot, &g, &td).unwrap();
        let rows = [chu(&["Tủ hồ sơ", "0012", "20/06/2021"]), chu(&["", "", ""]), chu(&["Ghế", "", ""]), chu(&["", "A3"]), chu(&["Bàn", "A4", "31/02/2024"]), chu(&["Tủ khác", "0012", ""])];
        let ngay = vec![json!(44367), Value::Null, Value::Null, Value::Null, json!("31/02/2024")];
        b.them_khuc(2, &rows, &HashMap::from([(2, ngay)]));
        assert_eq!((b.kq.tong, b.kq.trong, b.kq.dong_loi, b.kq.dong.len()), (5, 1, 3, 2));
        assert_eq!(b.kq.dong[0].ma, "0012", "giữ số 0 ở đầu mã");
        assert_eq!(b.kq.dong[0].o[2].as_deref(), Some("2021-06-20"));
        assert_eq!(b.kq.dong[1].o[2], None);
        let l: Vec<_> = b.kq.loi.iter().map(|l| (l.line, l.cell.as_str(), l.severity.as_str())).collect();
        assert_eq!(l, [(4, "B4", "ERROR"), (5, "A5", "ERROR"), (6, "C6", "WARNING"), (7, "B7", "ERROR")]);
        assert_eq!((b.cot_cuoi(), b.cot_gia_tri()), (2, vec![2]));
    }

    #[test]
    fn mat_cot_da_ghep_thi_dung() {
        let cot = cot_goc(None);
        let td = chu(&["MÃ", "TÊN"]);
        let e = BoDoc::moi(&cot, &ghep(&[("ma", "MÃ"), ("ten", "TÊN"), ("vi_tri", "VỊ TRÍ")]), &td).err().unwrap();
        assert!(e.thieu_cot && e.cau.contains("VỊ TRÍ"), "{}", e.cau);
        let e = BoDoc::moi(&cot, &ghep(&[("ma", "MÃ")]), &td).err().unwrap();
        assert!(e.cau.contains("Tên hạng mục"));
        let bc = bao_cao(&cot, &ghep(&[("ma", "MÃ"), ("ten", "TÊN")]), &td);
        assert_eq!((bc.matched, bc.expected, bc.missing_required.len()), (2, 9, 0));
    }

    #[test]
    fn ten_tab_co_dau_nhay() {
        assert_eq!(ten_tab("Kho o'k"), "'Kho o''k'");
        assert_eq!(sheets::range_tab(&vung("Kho o'k", 3)).as_deref(), Some("Kho o'k"));
    }
}
