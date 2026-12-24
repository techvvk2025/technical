//! Ghi vào Google Sheet và bảng tự tạo. Luôn đọc lại nơi ghi trước khi ghi: ô đã có người sửa, ô có công thức, dòng đã
//! đổi chỗ thì bỏ qua và báo lý do. Ghi Sheet xong thì đọc lại lần nữa, đúng nội dung mới tính là xong.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::chu::so;
use super::tinh::Doi;
use crate::server::du_lieu_chung::doc_sheet::ten_tab;
use crate::server::ghi_sheet::google::{Bang, NoiDung, SheetThat};
use crate::server::ghi_sheet::logic::{cach_dien, lenh_chep_cong_thuc, lenh_o, lenh_them_dong, lenh_xoa_dong, CachDien, O};
use crate::server::sheet_sync::parse::parse_date;
use crate::server::sheets::{self, SheetError};

pub const XONG: &str = "Xong";
const DA_DOI_CHO: &str = "Dòng đã đổi chỗ hoặc đã bị sửa. Đọc lại nguồn rồi chạy lại.";
const CONG_THUC: &str = "Ô có công thức, app không ghi đè.";

/// Một thay đổi đã có trong nhật ký. `stt` = số thứ tự trong nhật ký.
#[derive(Debug, Clone)]
pub struct Viec {
    pub stt: i32,
    pub d: Doi,
}

/// Kết quả từng việc: (stt, `XONG` hoặc lý do, dòng thật đã ghi).
pub type Ra = Vec<(i32, String, usize)>;

fn o(luoi: &[Vec<String>], d: usize, c: usize) -> &str {
    luoi.get(d).and_then(|r| r.get(c)).map_or("", |s| s.trim())
}

fn kiem_o(chu: &[Vec<String>], ct: &[Vec<String>], d: &Doi, cot: usize) -> Result<(), String> {
    if d.khoa.iter().any(|(c, v)| o(chu, d.dong, *c) != v.trim()) {
        return Err(DA_DOI_CHO.into());
    }
    if !o(ct, d.dong, cot).is_empty() {
        return Err(CONG_THUC.into());
    }
    match o(chu, d.dong, cot) {
        nay if nay == d.truoc.trim() => Ok(()),
        nay => Err(format!("Ô đã có người sửa, đang là: {}", if nay.is_empty() { "(trống)" } else { nay })),
    }
}

/// Phần lớn các ô của cột này thỏa `f`?
fn da_so(chu: &[Vec<String>], bo: usize, cot: usize, f: impl Fn(&str) -> bool) -> bool {
    let co: Vec<&str> = chu.iter().skip(bo).map(|r| r.get(cot).map_or("", |s| s.trim())).filter(|s| !s.is_empty()).collect();
    !co.is_empty() && co.iter().filter(|s| f(s)).count() * 5 >= co.len() * 4
}

/// Lệnh ghi một ô: cột số thì ghi thành số, cột ngày thành ngày, còn lại là chữ (không bao giờ thành công thức).
fn lenh_ghi(gid: i64, chu: &[Vec<String>], bo: usize, d: usize, cot: usize, v: &str) -> Result<Value, String> {
    let v = v.trim();
    if so(v).is_some() && da_so(chu, bo, cot, |s| so(s).is_some()) {
        let n = so_ro_rang(v).ok_or_else(|| format!("Chưa rõ {v} là số nào (dấu chấm hay dấu phẩy). Sửa tay rồi chạy lại."))?;
        return Ok(json!({ "updateCells": { "rows": [{ "values": [{ "userEnteredValue": { "numberValue": n } }] }], "fields": "userEnteredValue", "start": { "sheetId": gid, "rowIndex": d, "columnIndex": cot } } }));
    }
    match parse_date(v).filter(|_| da_so(chu, bo, cot, |s| parse_date(s).is_some())) {
        Some(n) => Ok(lenh_o(gid, d, cot, &O::Ngay(n))),
        None => Ok(lenh_o(gid, d, cot, &O::Chu(v.to_string()))),
    }
}

/// "12", "2.5", "2,5" → số. "1.234" có thể là 1234 hoặc 1,234 nên không đoán.
fn so_ro_rang(v: &str) -> Option<f64> {
    let dau: Vec<usize> = v.match_indices(['.', ',']).map(|x| x.0).collect();
    match dau[..] {
        [] => v.parse().ok(),
        [i] if v.len() - i - 1 != 3 => v.replace(',', ".").parse().ok(),
        _ => None,
    }
}

fn co_noi_dung(chu: &[Vec<String>]) -> usize {
    chu.iter().rposition(|r| r.iter().any(|c| !c.trim().is_empty())).map_or(0, |i| i + 1)
}

struct Lo {
    lenh: Vec<Value>,
    /// Việc chờ đọc lại để biết đã ghi chưa: (stt, dòng, cột, nội dung)
    cho: Vec<(i32, usize, Option<usize>, Vec<(usize, String)>)>,
    ra: Ra,
}

/// Soạn lệnh từ nội dung vừa đọc. Tách riêng để kiểm thử không cần Google.
fn soan(gid: i64, so_dong_tab: usize, tieu_de: usize, nd: &NoiDung, viec: &[Viec]) -> Lo {
    let (chu, ct) = (&nd.chu[..], &nd.cong_thuc[..]);
    let mut lo = Lo { lenh: vec![], cho: vec![], ra: vec![] };
    let mut cuoi = co_noi_dung(chu);
    let dau_them = cuoi;
    for v in viec {
        let d = &v.d;
        let kq = match d.cot {
            Some(c) => kiem_o(chu, ct, d, c).and_then(|_| lenh_ghi(gid, chu, tieu_de + 1, d.dong, c, &d.sau)).map(|l| {
                lo.lenh.push(l);
                lo.cho.push((v.stt, d.dong, Some(c), vec![(c, d.sau.clone())]));
            }),
            None => {
                let mut l = vec![lenh_them_dong(gid, cuoi, so_dong_tab + (cuoi - dau_them), dau_them > tieu_de + 1)];
                let mut ghi = vec![];
                let mut loi = None;
                for (c, s) in d.ca_dong.iter().enumerate() {
                    let cot: Vec<&str> = (tieu_de..dau_them).map(|i| o(ct, i, c)).collect();
                    match cach_dien(&cot) {
                        CachDien::ChepCongThuc => l.push(lenh_chep_cong_thuc(gid, dau_them - 1, cuoi, c)),
                        CachDien::BoTrong => {}
                        CachDien::GiaTri if s.is_empty() => {}
                        CachDien::GiaTri => match lenh_ghi(gid, chu, tieu_de + 1, cuoi, c, s) {
                            Ok(x) => {
                                l.push(x);
                                ghi.push((c, s.clone()));
                            }
                            Err(e) => loi = Some(e),
                        },
                    }
                }
                match loi {
                    Some(e) => Err(e),
                    None if ghi.is_empty() => Err("Dòng này không có nội dung để thêm.".into()),
                    None => {
                        lo.lenh.extend(l);
                        lo.cho.push((v.stt, cuoi, None, ghi));
                        cuoi += 1;
                        Ok(())
                    }
                }
            }
        };
        if let Err(e) = kq {
            lo.ra.push((v.stt, e, d.dong));
        }
    }
    lo
}

/// So nội dung đọc lại với nội dung vừa ghi (Sheet có thể hiện số, ngày theo định dạng của ô).
fn dung_noi_dung(nay: &str, ghi: &str) -> bool {
    nay == ghi.trim() || (so(nay).is_some() && so(nay) == so_ro_rang(ghi.trim())) || (parse_date(nay).is_some() && parse_date(nay) == parse_date(ghi))
}

pub fn cau_loi(e: &SheetError, sheet_id: &str, tab: &str) -> String {
    let email = sheets::service_account_email(super::nguon::KHOA);
    match e {
        SheetError::NotShared => format!("Chưa có quyền ghi. Mở Sheet, bấm Chia sẻ, đặt email {} thành Người chỉnh sửa.", email.as_deref().unwrap_or("(chưa có khóa Google)")),
        e => sheets::user_message(e, sheet_id, &ten_tab(tab), email.as_deref()),
    }
}

pub async fn mo_sheet(dia_chi: &Value) -> Result<SheetThat, String> {
    let (id, tab) = dia_chi_sheet(dia_chi);
    SheetThat::mo_tab(super::nguon::KHOA, id, &ten_tab(tab)).await.map_err(|e| cau_loi(&e, id, tab))
}

fn dia_chi_sheet(d: &Value) -> (&str, &str) {
    (d["sheet"].as_str().unwrap_or_default(), d["tab"].as_str().unwrap_or_default())
}

/// Ghi mọi việc của một tab trong MỘT lô: Google làm hết hoặc không làm gì. `xoa` = trả lại: dòng đã thêm thì xóa.
pub async fn sheet(b: &impl Bang, dia_chi: &Value, tieu_de: usize, viec: &[Viec], xoa: bool) -> Ra {
    let (id, tab) = dia_chi_sheet(dia_chi);
    let het = |m: String| viec.iter().map(|v| (v.stt, m.clone(), v.d.dong)).collect::<Ra>();
    let nd = match b.doc().await {
        Ok(n) => n,
        Err(e) => return het(cau_loi(&e, id, tab)),
    };
    let (gid, so_dong) = match b.tab().await {
        Ok(Some(t)) => t,
        Ok(None) => return het("Tab này không còn trong file.".into()),
        Err(e) => return het(cau_loi(&e, id, tab)),
    };
    let mut lo = if xoa { soan_tra(gid, tieu_de, &nd, viec) } else { soan(gid, so_dong, tieu_de, &nd, viec) };
    if lo.lenh.is_empty() {
        return lo.ra;
    }
    let gui = b.gui(lo.lenh).await;
    // Kể cả khi Google báo lỗi hoặc mất mạng giữa chừng cũng đọc lại để biết đã ghi hay chưa
    match b.doc().await {
        Ok(sau) => {
            for (stt, d, cot, ghi) in lo.cho {
                let dong_da_xoa = xoa && cot.is_none();
                let dung = if dong_da_xoa { gui.is_ok() } else { ghi.iter().all(|(c, s)| dung_noi_dung(o(&sau.chu, d, *c), s)) };
                let kq = match (&gui, dung) {
                    (_, true) => XONG.to_string(),
                    (Err(e), _) => cau_loi(e, id, tab),
                    (Ok(()), false) => "Đã gửi nhưng đọc lại thấy khác. Mở Sheet kiểm tra ô này.".into(),
                };
                lo.ra.push((stt, kq, d));
            }
        }
        Err(e) => {
            let m = match &gui {
                Ok(()) => "Đã ghi, chưa đọc lại được để kiểm tra.".to_string(),
                Err(_) => cau_loi(&e, id, tab),
            };
            lo.ra.extend(lo.cho.into_iter().map(|(stt, d, ..)| (stt, m.clone(), d)));
        }
    }
    lo.ra
}

/// Trả lại: ô về nội dung cũ; dòng đã thêm thì xóa, chỉ khi dòng đó còn đúng như lúc thêm. Xóa từ dưới lên.
fn soan_tra(gid: i64, tieu_de: usize, nd: &NoiDung, viec: &[Viec]) -> Lo {
    let (chu, ct) = (&nd.chu[..], &nd.cong_thuc[..]);
    let mut lo = Lo { lenh: vec![], cho: vec![], ra: vec![] };
    let mut xoa = BTreeMap::new();
    for v in viec {
        let d = &v.d;
        match d.cot {
            Some(c) => match kiem_o(chu, ct, d, c).and_then(|_| lenh_ghi(gid, chu, tieu_de + 1, d.dong, c, &d.sau)) {
                Ok(l) => {
                    lo.lenh.push(l);
                    lo.cho.push((v.stt, d.dong, Some(c), vec![(c, d.sau.clone())]));
                }
                Err(e) => lo.ra.push((v.stt, e, d.dong)),
            },
            None if giong_luc_them(chu, ct, d) => {
                xoa.insert(d.dong, v.stt);
            }
            None => lo.ra.push((v.stt, "Dòng đã thêm nay đã bị sửa hoặc đổi chỗ, giữ nguyên.".into(), d.dong)),
        }
    }
    // Ô ở dưới dòng bị xóa sẽ dời lên: đọc lại phải tính vị trí mới
    for x in &mut lo.cho {
        x.1 -= xoa.keys().filter(|k| **k < x.1).count();
    }
    for (d, stt) in xoa.into_iter().rev() {
        lo.lenh.push(lenh_xoa_dong(gid, d));
        lo.cho.push((stt, d, None, vec![]));
    }
    lo
}

fn giong_luc_them(chu: &[Vec<String>], ct: &[Vec<String>], d: &Doi) -> bool {
    let rong = chu.get(d.dong).map_or(0, Vec::len).max(d.ca_dong.len());
    rong > 0 && (0..rong).all(|c| !o(ct, d.dong, c).is_empty() || dung_noi_dung(o(chu, d.dong, c), d.ca_dong.get(c).map_or("", String::as_str)))
}

/// Ghi vào bảng tự tạo. `stt` = số thứ tự dòng theo vị trí trong lưới (dòng tiêu đề là 0, không có số).
pub async fn bang(pool: &PgPool, id: Uuid, stt: &[i32], viec: &[Viec], xoa: bool) -> Result<Ra, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let het = |m: &str| viec.iter().map(|v| (v.stt, m.to_string(), v.d.dong)).collect::<Ra>();
    match sqlx::query_scalar::<_, bool>("SELECT cho_ghi FROM cd_bang WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await? {
        None => return Ok(het("Bảng này không còn.")),
        Some(false) => return Ok(het("Admin chưa cho phép ghi vào bảng này.")),
        Some(true) => {}
    }
    let dong: Vec<(i32, Json<Vec<String>>)> = sqlx::query_as("SELECT stt, o FROM cd_bang_dong WHERE bang_id = $1").bind(id).fetch_all(&mut *tx).await?;
    let mut nay: BTreeMap<i32, Vec<String>> = dong.into_iter().map(|d| (d.0, d.1 .0)).collect();
    let mut ke = nay.keys().next_back().copied().unwrap_or(0);
    let (mut ra, mut doi) = (Ra::new(), std::collections::BTreeSet::new());
    for v in viec {
        let d = &v.d;
        // Dòng thêm: `dong` là số thứ tự trong bảng; ô: vị trí trong lưới
        let so = match d.cot {
            Some(_) => d.dong.checked_sub(1).and_then(|i| stt.get(i)).copied(),
            None => Some(d.dong as i32),
        };
        let r = so.and_then(|s| nay.get_mut(&s).map(|r| (s, r)));
        let kq = match (d.cot, r) {
            (Some(c), Some((s, r))) => {
                let luoi = std::slice::from_ref(&*r);
                kiem_o(luoi, &[], &Doi { dong: 0, ..d.clone() }, c).map(|_| {
                    if r.len() <= c {
                        r.resize(c + 1, String::new());
                    }
                    r[c] = d.sau.clone();
                    doi.insert(s);
                    d.dong
                })
            }
            (None, r) if xoa => match r {
                Some((s, r)) if *r == d.ca_dong => {
                    nay.remove(&s);
                    sqlx::query("DELETE FROM cd_bang_dong WHERE bang_id = $1 AND stt = $2").bind(id).bind(s).execute(&mut *tx).await?;
                    Ok(d.dong)
                }
                _ => Err("Dòng đã thêm nay đã bị sửa, giữ nguyên.".into()),
            },
            (None, _) => {
                ke += 1;
                nay.insert(ke, d.ca_dong.clone());
                sqlx::query("INSERT INTO cd_bang_dong (bang_id, stt, o) VALUES ($1, $2, $3)").bind(id).bind(ke).bind(Json(&d.ca_dong)).execute(&mut *tx).await?;
                Ok(ke as usize)
            }
            (Some(_), None) => Err("Dòng này không còn trong bảng.".into()),
        };
        ra.push(match kq {
            Ok(d) => (v.stt, XONG.into(), d),
            Err(e) => (v.stt, e, d.dong),
        });
    }
    let (s, r): (Vec<i32>, Vec<Json<&Vec<String>>>) = doi.iter().filter_map(|s| Some((*s, Json(nay.get(s)?)))).unzip();
    sqlx::query("UPDATE cd_bang_dong d SET o = x.o FROM unnest($2::int[], $3::jsonb[]) x(stt, o) WHERE d.bang_id = $1 AND d.stt = x.stt").bind(id).bind(s).bind(r).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(ra)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Sheet giả: làm đúng các lệnh ghi ô, thêm dòng, xóa dòng.
    pub struct Gia {
        pub nd: Mutex<NoiDung>,
        pub hong: Option<SheetError>,
    }
    impl Bang for Gia {
        async fn doc(&self) -> Result<NoiDung, SheetError> {
            Ok(self.nd.lock().unwrap().clone())
        }
        async fn tab(&self) -> Result<Option<(i64, usize)>, SheetError> {
            Ok(Some((7, self.nd.lock().unwrap().chu.len())))
        }
        async fn gui(&self, lenh: Vec<Value>) -> Result<(), SheetError> {
            if let Some(e) = &self.hong {
                return Err(e.clone());
            }
            let mut nd = self.nd.lock().unwrap();
            let n = nd.chu[0].len();
            for l in lenh {
                if let Some(u) = l.get("updateCells") {
                    let (d, c) = (u["start"]["rowIndex"].as_u64().unwrap() as usize, u["start"]["columnIndex"].as_u64().unwrap() as usize);
                    let v = &u["rows"][0]["values"][0]["userEnteredValue"];
                    nd.chu[d][c] = v["stringValue"].as_str().map(String::from).or(v["numberValue"].as_f64().map(|x| x.to_string().replace('.', ","))).unwrap_or_default();
                } else if l.get("appendDimension").is_some() {
                    nd.chu.push(vec![String::new(); n]);
                } else if let Some(x) = l.get("deleteDimension") {
                    let d = x["range"]["startIndex"].as_u64().unwrap() as usize;
                    nd.chu.remove(d);
                }
            }
            Ok(())
        }
    }

    fn luoi(r: &[&[&str]]) -> Vec<Vec<String>> {
        r.iter().map(|x| x.iter().map(|s| s.to_string()).collect()).collect()
    }
    fn gia() -> Gia {
        let chu = luoi(&[&["TÊN", "SL", "TỔNG"], &["Quạt", "2", "4"], &["Đèn", "3", "6"], &["Tủ", "", "0"]]);
        let cong_thuc = luoi(&[&["", "", ""], &["", "", "=B2*2"], &["", "", "=B3*2"], &["", "", "=B4*2"]]);
        Gia { nd: Mutex::new(NoiDung { chu, cong_thuc, ..Default::default() }), hong: None }
    }
    fn sua(stt: i32, dong: usize, cot: usize, truoc: &str, sau: &str, khoa: &str) -> Viec {
        Viec { stt, d: Doi { nguon: Uuid::nil(), dong, cot: Some(cot), ten_dong: String::new(), ten_cot: String::new(), truoc: truoc.into(), sau: sau.into(), ca_dong: vec![], do_dau: String::new(), khoa: vec![(0, khoa.into())] } }
    }
    fn them(stt: i32, dong: usize, r: &[&str]) -> Viec {
        let mut v = sua(stt, dong, 0, "", "", "");
        v.d.cot = None;
        v.d.khoa.clear();
        v.d.ca_dong = r.iter().map(|s| s.to_string()).collect();
        v
    }

    #[tokio::test]
    async fn ghi_dung_o_va_bo_qua_o_da_doi_o_cong_thuc_dong_doi_cho() {
        let g = gia();
        let v = [sua(1, 1, 1, "2", "2.5", "Quạt"), sua(2, 2, 1, "1", "9", "Đèn"), sua(3, 1, 2, "4", "8", "Quạt"), sua(4, 3, 1, "", "1", "Bàn"), sua(5, 3, 1, "", "1.234", "Tủ")];
        let mut ra = sheet(&g, &json!({}), 0, &v, false).await;
        ra.sort();
        assert_eq!(ra[0], (1, XONG.into(), 1));
        assert_eq!(ra[1].1, "Ô đã có người sửa, đang là: 3");
        assert_eq!((ra[2].1.as_str(), ra[3].1.as_str()), (CONG_THUC, DA_DOI_CHO));
        assert!(ra[4].1.starts_with("Chưa rõ 1.234"));
        let nd = g.nd.lock().unwrap();
        assert_eq!((nd.chu[1][1].as_str(), nd.chu[2][1].as_str(), nd.chu[3][1].as_str()), ("2,5", "3", ""));
    }

    #[tokio::test]
    async fn them_dong_roi_tra_lai_thi_nhu_cu() {
        let g = gia();
        let truoc = g.nd.lock().unwrap().chu.clone();
        let ra = sheet(&g, &json!({}), 0, &[sua(1, 2, 1, "3", "5", "Đèn"), them(2, 9, &["Loa", "7", "bỏ"])], false).await;
        assert_eq!(ra, vec![(1, XONG.into(), 2), (2, XONG.into(), 4)]);
        assert_eq!(g.nd.lock().unwrap().chu[4][..2], ["Loa", "7"]);
        let ra = sheet(&g, &json!({}), 0, &[sua(1, 2, 1, "5", "3", "Đèn"), them(2, 4, &["Loa", "7"])], true).await;
        assert!(ra.iter().all(|r| r.1 == XONG), "{ra:?}");
        assert_eq!(g.nd.lock().unwrap().chu, truoc);
    }

    #[tokio::test]
    async fn dong_da_them_bi_sua_thi_khong_xoa() {
        let g = gia();
        let ra = sheet(&g, &json!({}), 0, &[them(1, 3, &["Tủ", "8"])], true).await;
        assert!(ra[0].1.contains("giữ nguyên"));
        assert_eq!(g.nd.lock().unwrap().chu.len(), 4);
    }

    #[tokio::test]
    async fn khong_co_quyen_ghi_thi_bao_va_khong_doi_gi() {
        let g = Gia { hong: Some(SheetError::NotShared), ..gia() };
        let ra = sheet(&g, &json!({}), 0, &[sua(1, 1, 1, "2", "9", "Quạt")], false).await;
        assert!(ra[0].1.contains("Người chỉnh sửa"), "{ra:?}");
    }
}
