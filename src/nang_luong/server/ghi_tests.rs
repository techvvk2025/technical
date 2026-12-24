//! Nhập số liệu rồi ghi lên một Sheet giả có công thức, với Postgres thật (TEST_DATABASE_URL). Dữ liệu giả; không gọi Google.

use std::collections::BTreeMap;
use std::sync::Mutex;

use chrono::{Datelike, Duration, NaiveDate};
use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::ghi::chay;
use super::nhap::{dang_cho, luu};
use super::pg_tests::{dung, nguon};
use crate::api::equipment::MutationResult;
use crate::nang_luong::api::NhapNgay;
use crate::nang_luong::cot::{FileNangLuong, FILES, NUOC_CAP};
use crate::server::auto_plan::today_vn;
use crate::server::ghi_sheet::google::{Bang, NoiDung};
use crate::server::ghi_sheet::{ghi, hang_cho};
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheets::SheetError;

/// Nước thủy cục: NGÀY, CHỈ SỐ CỦ, CHỈ SỐ MỚI, TỔNG/M3 (`=C-B`), ĐƠN GIÁ, THÀNH TIỀN (`=D*E`), USER NHẬP.
struct Gia(Mutex<Vec<Vec<Value>>>);

const F: &FileNangLuong = &FILES[NUOC_CAP];

fn ser(d: NaiveDate) -> i64 {
    (d - NaiveDate::from_ymd_opt(1899, 12, 30).unwrap()).num_days()
}

fn dong(d: NaiveDate, cu: Value, moi: Value) -> Vec<Value> {
    vec![json!(ser(d)), cu, moi, json!("=TONG"), json!(100), json!("=TIEN"), json!("ktv01")]
}

impl Gia {
    fn moi(dong: Vec<Vec<Value>>) -> Self {
        let dau = ["NGÀY", "CHỈ SỐ CỦ", "CHỈ SỐ MỚI", "TỔNG/M3", "ĐƠN GIÁ", "THÀNH TIỀN", "USER NHẬP"].map(|s| json!(s)).to_vec();
        Gia(Mutex::new(std::iter::once(dau).chain(dong).collect()))
    }
    fn tinh(&self) -> Vec<Vec<Value>> {
        let o = self.0.lock().unwrap();
        o.iter()
            .map(|r| {
                let n = |c: usize| r.get(c).and_then(Value::as_f64);
                let tong = n(2).map(|m| m - n(1).unwrap_or(0.0));
                r.iter()
                    .map(|v| match v.as_str() {
                        Some("=TONG") => tong.map_or(json!(""), |x| json!(x)),
                        Some("=TIEN") => tong.map_or(json!(""), |x| json!(x * n(4).unwrap_or(0.0))),
                        _ => v.clone(),
                    })
                    .collect()
            })
            .collect()
    }
    fn dat(&self, dong: usize, cot: usize, v: Value) {
        self.0.lock().unwrap()[dong][cot] = v;
    }
    fn cuoi(&self) -> Vec<Value> {
        self.0.lock().unwrap().last().unwrap().clone()
    }
    fn so_dong(&self) -> usize {
        self.0.lock().unwrap().len()
    }
}

impl Bang for Gia {
    async fn doc(&self) -> Result<NoiDung, SheetError> {
        let o = self.0.lock().unwrap();
        let cong_thuc = o.iter().map(|r| r.iter().map(|v| v.as_str().filter(|s| s.starts_with('=')).unwrap_or_default().to_string()).collect()).collect();
        Ok(NoiDung { cong_thuc, ..Default::default() })
    }
    async fn doc_goc(&self) -> Result<Vec<Vec<Value>>, SheetError> {
        Ok(self.tinh())
    }
    async fn tab(&self) -> Result<Option<(i64, usize)>, SheetError> {
        Ok(Some((7, self.so_dong())))
    }
    async fn gui(&self, lenh: Vec<Value>) -> Result<(), SheetError> {
        let mut o = self.0.lock().unwrap();
        let n = |v: &Value| v.as_u64().unwrap() as usize;
        for l in lenh {
            let (ten, x) = l.as_object().unwrap().iter().next().unwrap();
            match ten.as_str() {
                "updateCells" => o[n(&x["start"]["rowIndex"])][n(&x["start"]["columnIndex"])] = {
                    let v = &x["rows"][0]["values"][0]["userEnteredValue"];
                    if v["numberValue"].is_number() { v["numberValue"].clone() } else { json!(v["stringValue"].as_str().unwrap_or("")) }
                },
                "insertDimension" => o.insert(n(&x["range"]["startIndex"]), vec![json!(""); 7]),
                "appendDimension" => (0..n(&x["length"])).for_each(|_| o.push(vec![json!(""); 7])),
                "copyPaste" => {
                    let c = n(&x["source"]["startColumnIndex"]);
                    let v = o[n(&x["source"]["startRowIndex"])][c].clone();
                    o[n(&x["destination"]["startRowIndex"])][c] = v;
                }
                k => panic!("lệnh lạ {k}"),
            }
        }
        Ok(())
    }
}

struct The {
    p: PgPool,
    me: Uuid,
    s: SheetSourceRow,
}

impl The {
    async fn moi() -> Option<Self> {
        let (p, me) = dung().await?;
        let s = nguon(&p, F.kind, "a").await;
        Some(The { p, me, s })
    }
    async fn luu(&self, ngay: NaiveDate, sua: bool, so: &str) -> MutationResult {
        let o = BTreeMap::from([("so0".to_string(), so.to_string())]);
        luu(&self.p, F, self.me, "Người Thử", &NhapNgay { loai: F.slug.into(), ngay: ngay.to_string(), sua, o }).await.unwrap().0
    }
    async fn tu_chay(&self, g: &Gia) -> ghi::KetQua {
        chay(&self.p, &self.s, g, hang_cho::cua_nguon(&self.p, &self.s).await.unwrap(), None).await.unwrap()
    }
    async fn duyet(&self, g: &Gia) -> ghi::KetQua {
        let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM sheet_cho_ghi").fetch_all(&self.p).await.unwrap();
        chay(&self.p, &self.s, g, hang_cho::theo_id(&self.p, &ids).await.unwrap(), Some(self.me)).await.unwrap()
    }
    /// (chỉ số mới, tổng, tiền) trong app
    async fn app(&self, ngay: NaiveDate) -> Option<Vec<Option<f64>>> {
        sqlx::query_scalar("SELECT so FROM nang_luong_ngay WHERE ngay = $1").bind(ngay).fetch_optional(&self.p).await.unwrap()
    }
    async fn cho(&self) -> Vec<(String, bool, String)> {
        dang_cho(&self.p, F).await.unwrap().into_iter().map(|c| (c.noi_dung, c.xung_dot, c.loi)).collect()
    }
}

fn so(a: f64, b: f64, c: f64) -> Option<Vec<Option<f64>>> {
    Some(vec![Some(a), Some(b), Some(100.0), Some(c)])
}

#[tokio::test]
async fn them_ngay_roi_sua() {
    let Some(t) = The::moi().await else { return };
    let nay = today_vn();
    let truoc = |n: i64| nay - Duration::days(n);
    // Chỉ số cũ gõ tay; dòng cuối là hôm kia
    let g = Gia::moi(vec![dong(truoc(3), json!(100), json!(150)), dong(truoc(2), json!(150), json!(210))]);

    for (ngay, sua, v, cau) in [
        (nay + Duration::days(1), false, "300", "chưa tới"),
        (truoc(1), false, "abc", "phải là số"),
        (truoc(1), false, "-3", "phải là số"),
        (truoc(1), false, "", "Nhập Chỉ số mới"),
        (truoc(1), true, "300", "không còn số liệu"),
    ] {
        let r = t.luu(ngay, sua, v).await;
        assert!(!r.ok && r.message.contains(cau), "{r:?}");
    }

    // Thêm: dòng mới ở cuối, chép công thức, chỉ số cũ = chỉ số mới dòng trên, giữ đơn giá; app có luôn tổng của Sheet
    assert!(t.luu(truoc(1), false, "1.260,5").await.ok);
    assert_eq!(t.cho().await, [("Chỉ số mới: 1.260,5".to_string(), false, String::new())]);
    assert_eq!(t.app(truoc(1)).await, None);
    assert_eq!(t.tu_chay(&g).await.da_ghi, 1);
    assert_eq!(g.cuoi(), [json!(ser(truoc(1))), json!(210.0), json!(1260.5), json!("=TONG"), json!(100.0), json!("=TIEN"), json!("Người Thử")]);
    assert_eq!(t.app(truoc(1)).await, so(1260.5, 1050.5, 105050.0));
    assert!(t.cho().await.is_empty());

    // Đã có thì không thêm lại
    assert!(t.luu(truoc(1), false, "1").await.message.contains("đã có số liệu"));

    // Sửa: chờ duyệt, chưa đụng Sheet và app; duyệt xong thì đổi cả hai
    assert!(t.luu(truoc(1), true, "270").await.ok);
    assert_eq!(t.tu_chay(&g).await.da_ghi, 0);
    assert_eq!(t.cho().await, [("Chỉ số mới: 1.260,5 → 270".to_string(), false, String::new())]);
    assert_eq!((g.cuoi()[2].clone(), t.app(truoc(1)).await), (json!(1260.5), so(1260.5, 1050.5, 105050.0)));
    // Đổi về số cũ thì thôi không sửa; sửa lại lần nữa
    assert!(t.luu(truoc(1), true, "1260,5").await.message.contains("bỏ phần sửa"));
    assert!(t.cho().await.is_empty());
    assert!(t.luu(truoc(1), true, "270").await.ok);
    assert_eq!(t.duyet(&g).await.da_ghi, 1);
    assert_eq!((g.cuoi()[2].clone(), t.app(truoc(1)).await), (json!(270.0), so(270.0, 60.0, 6000.0)));

    // Có người sửa Sheet trong lúc chờ: xung đột, không ghi đè; duyệt lại đúng giá trị đã thấy thì ghi
    assert!(t.luu(truoc(1), true, "280").await.ok);
    let n = g.so_dong() - 1;
    g.dat(n, 2, json!(275));
    assert_eq!(t.duyet(&g).await.xung_dot, 1);
    assert_eq!(g.cuoi()[2], json!(275));
    assert_eq!(t.duyet(&g).await.da_ghi, 1);
    assert_eq!((g.cuoi()[2].clone(), t.app(truoc(1)).await), (json!(280.0), so(280.0, 70.0, 7000.0)));
}

#[tokio::test]
async fn dong_dien_san_va_cac_truong_hop_khong_ghi() {
    let Some(t) = The::moi().await else { return };
    let nay = today_vn();
    let truoc = |n: i64| nay - Duration::days(n);
    // Sheet điền sẵn ngày + công thức: điền vào đúng dòng đó, không thêm dòng
    let mut san = dong(truoc(1), json!(210), json!(""));
    san[6] = json!("");
    let g = Gia::moi(vec![dong(truoc(3), json!(150), json!(210)), san]);
    assert!(t.luu(truoc(1), false, "260").await.ok);
    assert_eq!(t.tu_chay(&g).await.da_ghi, 1);
    assert_eq!((g.so_dong(), g.cuoi()[2].clone(), g.cuoi()[6].clone()), (3, json!(260.0), json!("Người Thử")));
    assert_eq!(t.app(truoc(1)).await, so(260.0, 50.0, 5000.0));

    // Ngày nằm giữa mà Sheet không có dòng: không tự chèn (công thức của dòng dưới sẽ lệch)
    assert!(t.luu(truoc(2), false, "230").await.ok);
    let kq = t.tu_chay(&g).await;
    assert!(kq.da_ghi == 0 && kq.loi[0].contains("ở giữa bảng"), "{kq:?}");
    assert!(t.cho().await[0].2.contains("ở giữa bảng"));
    assert_eq!(g.so_dong(), 3);

    // Có người đã gõ số khác vào Sheet trước: xung đột, giữ nguyên Sheet
    g.0.lock().unwrap().insert(2, dong(truoc(2), json!(210), json!(231)));
    assert_eq!(t.tu_chay(&g).await.xung_dot, 1);
    assert_eq!(g.0.lock().unwrap()[2][2], json!(231));
    assert!(t.cho().await[0].1);

    // Cột tổng không có công thức: không ghi gì
    let g2 = Gia::moi(vec![{
        let mut d = dong(truoc(1), json!(1), json!(5));
        d[3] = json!(4);
        d
    }]);
    assert!(t.luu(nay, false, "300").await.ok);
    let kq = t.tu_chay(&g2).await;
    assert!(kq.loi[0].contains("TỔNG/M3") && g2.so_dong() == 2, "{kq:?} {}", nay.year());
}
