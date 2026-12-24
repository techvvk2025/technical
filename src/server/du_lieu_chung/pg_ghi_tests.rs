//! Nguồn Hai chiều với Postgres thật và một Sheet giả trong bộ nhớ (làm đúng các lệnh app gửi). Dữ liệu giả; không gọi Google.

use std::collections::BTreeMap;
use std::sync::Mutex;

use chrono::{Duration, NaiveDate};
use serde_json::{json, Value};
use sqlx::types::Uuid;

use super::pg_tests::{dung, The, A, B, C, TIEU_DE};
use super::{ghi, lich_su, muc, sua};
use crate::api::du_lieu_chung::{LocLan, LocMuc, MucInput, TinhTrang, KIND};
use crate::api::equipment::MutationResult;
use crate::server::ghi_sheet::google::{Bang, NoiDung};
use crate::server::ghi_sheet::{duyet, ghi as chung, hang_cho};
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheets::SheetError;

/// Ô: chữ, số, hoặc công thức (`=…`). Cột 2 là ngày.
struct Gia(Mutex<Vec<Vec<Value>>>);

impl Gia {
    fn moi(d: &[[&str; 6]]) -> Self {
        let dong = std::iter::once(TIEU_DE).chain(d.iter().copied());
        Gia(Mutex::new(dong.enumerate().map(|(i, r)| r.iter().enumerate().map(|(c, v)| if i > 0 { o(c, v) } else { json!(v) }).collect()).collect()))
    }
    fn dat(&self, dong: usize, cot: usize, v: &str) {
        self.0.lock().unwrap()[dong][cot] = if v.starts_with('=') { json!(v) } else { o(cot, v) };
    }
    /// Nội dung người dùng thấy trên Sheet, không gồm hàng tiêu đề.
    fn hien(&self) -> Vec<[String; 6]> {
        self.0.lock().unwrap().iter().skip(1).map(|r| std::array::from_fn(|c| r.get(c).map(|v| chu(c, v)).unwrap_or_default())).collect()
    }
    fn dong(&self) -> Vec<[String; 6]> {
        self.hien()
    }
}

fn o(cot: usize, v: &str) -> Value {
    if cot == 2 && !v.is_empty() {
        let d = NaiveDate::parse_from_str(v, "%d/%m/%Y").unwrap();
        return json!((d - NaiveDate::from_ymd_opt(1899, 12, 30).unwrap()).num_days());
    }
    json!(v)
}

fn chu(cot: usize, v: &Value) -> String {
    match v {
        Value::Number(n) if cot == 2 => (NaiveDate::from_ymd_opt(1899, 12, 30).unwrap() + Duration::days(n.as_f64().unwrap() as i64)).format("%d/%m/%Y").to_string(),
        Value::Number(n) => super::dong_bo::hien(crate::api::du_lieu_chung::Kieu::So, &n.as_f64().unwrap().to_string()),
        Value::String(s) if s.starts_with('=') => "CT".into(),
        Value::String(s) => s.clone(),
        _ => String::new(),
    }
}

impl Bang for Gia {
    async fn doc(&self) -> Result<NoiDung, SheetError> {
        let o = self.0.lock().unwrap();
        Ok(NoiDung {
            chu: o.iter().map(|r| r.iter().enumerate().map(|(c, v)| chu(c, v)).collect()).collect(),
            cong_thuc: o.iter().map(|r| r.iter().map(|v| v.as_str().filter(|s| s.starts_with('=')).unwrap_or_default().to_string()).collect()).collect(),
            so: o.iter().map(|r| r.iter().map(Value::as_f64).collect()).collect(),
        })
    }
    async fn tab(&self) -> Result<Option<(i64, usize)>, SheetError> {
        Ok(Some((7, self.0.lock().unwrap().len())))
    }
    async fn gui(&self, lenh: Vec<Value>) -> Result<(), SheetError> {
        let mut o = self.0.lock().unwrap();
        let n = |v: &Value| v.as_u64().unwrap() as usize;
        for l in lenh {
            let (ten, x) = l.as_object().unwrap().iter().next().unwrap();
            match ten.as_str() {
                "updateCells" => {
                    let (r, c) = (n(&x["start"]["rowIndex"]), n(&x["start"]["columnIndex"]));
                    let v = &x["rows"][0]["values"][0]["userEnteredValue"];
                    if o[r].len() <= c {
                        o[r].resize(c + 1, json!(""));
                    }
                    o[r][c] = if v["numberValue"].is_number() { v["numberValue"].clone() } else { json!(v["stringValue"].as_str().unwrap_or("")) };
                }
                "insertDimension" => o.insert(n(&x["range"]["startIndex"]), vec![]),
                "appendDimension" => (0..n(&x["length"])).for_each(|_| o.push(vec![])),
                "deleteDimension" => {
                    o.remove(n(&x["range"]["startIndex"]));
                }
                k => panic!("lệnh lạ {k}"),
            }
        }
        Ok(())
    }
}

impl The {
    async fn hai_chieu(&self, ma: &str) -> SheetSourceRow {
        let s = self.nguon(ma).await;
        sqlx::query("UPDATE dlc_nguon SET hai_chieu = true WHERE source_id = $1").bind(s.id).execute(&self.p).await.unwrap();
        s
    }

    async fn id(&self, s: &SheetSourceRow, ma: &str) -> String {
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM dlc_muc WHERE source_id = $1 AND ma = $2").bind(s.id).bind(ma).fetch_one(&self.p).await.unwrap().to_string()
    }

    async fn sua(&self, s: &SheetSourceRow, ma: &str, o: &[(&str, &str)]) -> MutationResult {
        let o: BTreeMap<String, String> = o.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let id = if ma.is_empty() { String::new() } else { self.id(s, ma).await };
        sua::luu(&self.p, self.me, &MucInput { id, nguon: s.id.to_string(), o }).await.unwrap()
    }

    /// Các việc đang chờ: "SUA VT-01 ten CHO_DUYET"
    async fn cho(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT viec || ' ' || ma || ' ' || split_part(khoa, '|', 2) || ' ' || trang_thai FROM sheet_cho_ghi WHERE trang_thai NOT IN ('DA_GHI', 'BO') ORDER BY 1",
        )
        .fetch_all(&self.p)
        .await
        .unwrap()
    }

    async fn viec(&self) -> Vec<hang_cho::Viec> {
        let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM sheet_cho_ghi").fetch_all(&self.p).await.unwrap();
        hang_cho::theo_id(&self.p, &ids).await.unwrap()
    }

    async fn duyet_het(&self, s: &SheetSourceRow, g: &Gia) -> chung::KetQua {
        ghi::chay(&self.p, s, g, self.viec().await, Some(self.me)).await.unwrap()
    }

    /// Đồng bộ lại đúng nội dung Sheet giả đang có: (thêm, sửa, không đổi, ngừng)
    async fn dong_bo(&self, s: &SheetSourceRow, g: &Gia) -> [usize; 4] {
        let d = g.dong();
        let r: Vec<[&str; 6]> = d.iter().map(|r| std::array::from_fn(|i| r[i].as_str())).collect();
        let p = self.chay(s, &r, true, true).await.unwrap();
        [p.new_rows, p.updated_rows, p.unchanged_rows, p.not_in_sheet_total]
    }

    async fn o(&self, ma: &str) -> Vec<String> {
        let t = muc::trang(&self.p, &LocMuc { ds: self.ds.to_string(), tim: ma.into(), ..Default::default() }).await.unwrap().unwrap();
        t.muc.into_iter().find(|m| m.o[0] == ma).map(|m| [m.o, vec![m.tinh_trang.ten().to_string()]].concat()).unwrap_or_default()
    }
}

#[tokio::test]
async fn them_sua_xoa_len_sheet() {
    let Some(t) = dung().await else { return };
    let (s, g) = (t.hai_chieu("a").await, Gia::moi(&[A, B, C]));
    t.dong_bo(&s, &g).await;

    // thêm mục: tự ghi thành dòng cuối, không cần duyệt; ngày và số ghi đúng dạng
    let r = t.sua(&s, "", &[("ma", "VT-04"), ("ten", " Van  khóa "), ("ngay", "2026-02-03"), ("c2", "1.500")]).await;
    assert!(r.ok, "{}", r.message);
    assert_eq!(t.cho().await, ["THEM VT-04  CHO_GHI"]);
    assert_eq!(t.xem(LocMuc { tinh_trang: TinhTrang::ChoGhi, ..Default::default() }).await, (vec!["VT-04".into()], [4, 4, 0, 1, 0]));
    // lượt đồng bộ chen vào trước khi ghi: không cho mục mới "Ngừng"
    assert_eq!(t.dong_bo(&s, &g).await, [0, 0, 4, 0]);
    chung::tu_chay(&t.p, &s, &g).await.unwrap();
    assert_eq!(g.hien()[3], ["VT-04", "Van khóa", "03/02/2026", "", "", "1.500"]);
    assert_eq!((t.cho().await.len(), t.dong_bo(&s, &g).await), (0, [0, 0, 4, 0]), "ghi xong hai bên giống nhau");
    for (o, cau) in [(vec![("ma", "VT-04"), ("ten", "X")], "đã có"), (vec![("ma", "VT-05"), ("ten", "")], "để trống"), (vec![("ma", "VT-05"), ("ten", "X"), ("c2", "nhiều")], "phải là số")] {
        let r = t.sua(&s, "", &o).await;
        assert!(!r.ok && r.message.contains(cau), "{}", r.message);
    }

    // sửa hai cột: app thấy ngay, Sheet chờ duyệt từng dòng; đồng bộ không ghi đè lại giá trị cũ
    assert!(t.sua(&s, "VT-01", &[("ten", "Đèn 9W"), ("c2", "1300")]).await.ok);
    assert_eq!(t.cho().await, ["SUA VT-01 c2 CHO_DUYET", "SUA VT-01 ten CHO_DUYET"]);
    assert_eq!(t.dong_bo(&s, &g).await, [0, 0, 4, 0]);
    let o = t.o("VT-01").await;
    assert_eq!((o[6].as_str(), o[10].as_str(), o[11].as_str()), ("Đèn 9W", "1.300", "Chờ ghi"));
    let ds = duyet::danh_sach(&t.p).await.unwrap().items;
    assert!(ds.iter().any(|i| i.chung && i.nhom == "Vật tư" && i.truong == "Số lượng" && i.cu == "1.200" && i.moi == "1.300"), "{ds:?}");
    // lượt tự chạy không ghi việc chưa duyệt
    chung::tu_chay(&t.p, &s, &g).await.unwrap();
    assert_eq!(g.hien()[0][1], "Bóng đèn LED");
    assert_eq!(t.duyet_het(&s, &g).await.da_ghi, 2);
    assert_eq!((g.hien()[0].clone(), t.dong_bo(&s, &g).await), (["VT-01", "Đèn 9W", "05/01/2026", "Điện", "cái", "1.300"].map(String::from), [0, 0, 4, 0]));

    // xóa: vẫn dùng được tới khi duyệt; duyệt xong dòng mất, mục ngừng
    assert!(sua::xoa(&t.p, t.me, &t.id(&s, "VT-02").await).await.unwrap().ok);
    assert!(t.sua(&s, "VT-02", &[("ten", "x")]).await.message.contains("chờ duyệt xóa"));
    assert_eq!(t.o("VT-02").await[11], "Chờ ghi");
    assert_eq!(t.duyet_het(&s, &g).await.da_ghi, 1);
    assert_eq!((g.hien().len(), t.o("VT-02").await[11].as_str(), t.dong_bo(&s, &g).await), (3, "Ngừng", [0, 0, 3, 0]));
    let l = lich_su::cac_lan(&t.p, &LocLan::default()).await.unwrap();
    assert_eq!(l.lan.iter().map(|l| l.ghi_chu.as_str()).collect::<Vec<_>>(), ["Xóa mục", "Sửa trong app", "Thêm trong app", ""]);
}

#[tokio::test]
async fn xung_dot_va_bo_thay_doi() {
    let Some(t) = dung().await else { return };
    let (s, g) = (t.hai_chieu("a").await, Gia::moi(&[A, B, C]));
    t.dong_bo(&s, &g).await;
    t.sua(&s, "VT-01", &[("c2", "40")]).await;
    // sửa tiếp trên bản đang chờ: vẫn so với giá trị trên Sheet; sửa về như cũ thì thôi
    t.sua(&s, "VT-01", &[("c2", "50")]).await;
    let v = t.viec().await;
    assert_eq!((v.len(), v[0].cu.as_str(), v[0].moi.as_str()), (1, "1200", "50"));
    t.sua(&s, "VT-01", &[("c2", "1200")]).await;
    assert!(t.cho().await.is_empty());

    // có người sửa trên Sheet: báo xung đột, không ghi đè; "Giữ bản app" mới ghi
    t.sua(&s, "VT-01", &[("c2", "40")]).await;
    g.dat(1, 5, "35");
    assert_eq!((t.duyet_het(&s, &g).await.xung_dot, g.hien()[0][5].as_str()), (1, "35"));
    assert_eq!(duyet::danh_sach(&t.p).await.unwrap().items[0].tren_sheet, "35");
    assert_eq!((t.duyet_het(&s, &g).await.da_ghi, g.hien()[0][5].as_str()), (1, "40"));

    // "Giữ bản Sheet": app lấy theo Sheet
    t.sua(&s, "VT-02", &[("c2", "9"), ("ten", "Ống mới")]).await;
    g.dat(2, 5, "8");
    t.duyet_het(&s, &g).await;
    assert_eq!(t.cho().await, ["SUA VT-02 c2 XUNG_DOT"]);
    ghi::bo(&t.p, &t.viec().await[0], t.me).await.unwrap();
    let o = t.o("VT-02").await;
    assert_eq!((o[6].as_str(), o[10].as_str(), t.dong_bo(&s, &g).await), ("Ống mới", "8", [0, 0, 3, 0]));

    // bỏ một thay đổi thường: về giá trị cũ
    t.sua(&s, "VT-03", &[("loai", "Keo")]).await;
    chung::bo(&t.p, &t.viec().await[0], t.me).await.unwrap();
    assert_eq!((t.o("VT-03").await[5].as_str(), t.cho().await.len()), ("Sơn", 0));

    // ô công thức: không ghi đè, nói rõ lý do; ID lặp trên Sheet cũng vậy
    t.sua(&s, "VT-03", &[("c1", "lít")]).await;
    sqlx::query("UPDATE sheet_cho_ghi SET cu = 'CT' WHERE trang_thai = 'CHO_DUYET'").execute(&t.p).await.unwrap();
    g.dat(3, 4, "=A1");
    assert!(t.duyet_het(&s, &g).await.loi[0].contains("công thức"));
    g.dat(2, 0, "VT-03");
    assert!(t.duyet_het(&s, &g).await.loi[0].contains("nhiều dòng trùng"));

    // xóa mà dòng trên Sheet đã khác: hỏi lại
    let g = Gia::moi(&[A, B, C]);
    sqlx::query("DELETE FROM sheet_cho_ghi").execute(&t.p).await.unwrap();
    t.dong_bo(&s, &g).await;
    sua::xoa(&t.p, t.me, &t.id(&s, "VT-01").await).await.unwrap();
    g.dat(1, 3, "Nước");
    assert_eq!((t.duyet_het(&s, &g).await.xung_dot, g.hien().len()), (1, 3));
    assert_eq!(duyet::danh_sach(&t.p).await.unwrap().items[0].tren_sheet, "Loại: Nước");
    assert_eq!((t.duyet_het(&s, &g).await.da_ghi, g.hien().len()), (1, 2));
}

#[tokio::test]
async fn doi_id_giu_lich_su() {
    let Some(t) = dung().await else { return };
    let (s, g) = (t.hai_chieu("a").await, Gia::moi(&[A, B, C]));
    t.dong_bo(&s, &g).await;
    let id = t.id(&s, "VT-01").await;
    assert!(t.sua(&s, "VT-01", &[("ma", "VT-02")]).await.message.contains("đã có"));
    assert!(t.sua(&s, "VT-01", &[("ma", "DN-01"), ("ten", "Đèn 9W")]).await.ok);
    assert_eq!(t.cho().await, ["SUA VT-01 ma CHO_DUYET", "SUA VT-01 ten CHO_DUYET"]);
    // đang chờ duyệt: Sheet còn ID cũ, app dùng ID mới; đồng bộ không tạo mục thừa. ID cũ chưa dùng lại được
    assert_eq!(t.dong_bo(&s, &g).await, [0, 0, 3, 0]);
    assert!(t.sua(&s, "", &[("ma", "VT-01"), ("ten", "X")]).await.message.contains("chờ ghi"));
    // sửa thêm trong lúc chờ: vẫn tìm đúng dòng trên Sheet
    assert!(t.sua(&s, "DN-01", &[("loai", "Đèn")]).await.ok);
    assert_eq!(t.cho().await.len(), 3);
    // chỉ duyệt đổi ID trước: hai việc còn lại chuyển sang ID mới
    let ma: Vec<_> = t.viec().await.into_iter().filter(|v| v.khoa.contains("|ma|")).collect();
    assert_eq!(ghi::chay(&t.p, &s, &g, ma, Some(t.me)).await.unwrap().da_ghi, 1);
    assert_eq!((g.hien()[0][0].as_str(), t.cho().await), ("DN-01", vec!["SUA DN-01 loai CHO_DUYET".to_string(), "SUA DN-01 ten CHO_DUYET".into()]));
    assert_eq!(t.duyet_het(&s, &g).await.da_ghi, 2);
    assert_eq!((t.dong_bo(&s, &g).await, t.id(&s, "DN-01").await), ([0, 0, 3, 0], id), "vẫn là mục cũ, lịch sử còn nguyên");
    let m = lich_su::mot_muc(&t.p, &t.ds.to_string(), "DN-01").await.unwrap();
    assert!(m[0].ban.iter().any(|b| b.doi.contains("ID Hạng mục: \"VT-01\" → \"DN-01\"")), "{:?}", m[0].ban);

    // đổi ID cùng lúc với cột khác, duyệt một lượt; rồi đổi ID mà bỏ: về ID cũ
    t.sua(&s, "VT-02", &[("ma", "ON-02"), ("c1", "mét")]).await;
    assert_eq!(t.duyet_het(&s, &g).await.da_ghi, 2);
    assert_eq!((g.hien()[1][0].as_str(), g.hien()[1][4].as_str()), ("ON-02", "mét"));
    t.sua(&s, "VT-03", &[("ma", "SN-03")]).await;
    chung::bo(&t.p, &t.viec().await[0], t.me).await.unwrap();
    assert_eq!((t.o("VT-03").await.len(), t.o("SN-03").await.len(), t.dong_bo(&s, &g).await), (12, 0, [0, 0, 3, 0]));
}

#[tokio::test]
async fn ma_trung_va_khoi_phuc() {
    let Some(t) = dung().await else { return };
    let (a, b, c) = (t.hai_chieu("a").await, t.hai_chieu("b").await, t.nguon("c").await);
    let mut b1 = A;
    (b1[1], b1[5]) = ("Đèn khác", "7");
    let (ga, gb) = (Gia::moi(&[A, B]), Gia::moi(&[b1, C]));
    t.dong_bo(&a, &ga).await;
    t.dong_bo(&b, &gb).await;
    t.chay(&c, &[B], true, true).await.unwrap();
    let tr = muc::trung(&t.p, &t.ds.to_string(), 1).await.unwrap().unwrap();
    assert_eq!((tr.tong, tr.nhom.iter().map(|n| (n.ma.as_str(), n.khac.clone(), n.muc.len())).collect::<Vec<_>>()), (2, vec![("VT-01", vec![6, 10], 2), ("VT-02", vec![], 2)]));
    // đồng bộ theo bản này: chép sang nguồn Hai chiều, chờ duyệt
    let r = sua::theo_ban_nay(&t.p, t.me, &t.id(&a, "VT-01").await).await.unwrap();
    assert!(r.ok, "{}", r.message);
    assert_eq!(t.cho().await, ["SUA VT-01 c2 CHO_DUYET", "SUA VT-01 ten CHO_DUYET"]);
    t.duyet_het(&b, &gb).await;
    assert_eq!(gb.hien()[0], A.map(String::from));
    // nguồn Chỉ đọc: không sửa được, nói cách làm
    assert!(t.sua(&c, "VT-02", &[("ten", "x")]).await.message.contains("Chỉ đọc"));

    // khôi phục một bản cũ của mục
    t.sua(&a, "VT-01", &[("ten", "Đèn A")]).await;
    t.duyet_het(&a, &ga).await;
    t.sua(&a, "VT-01", &[("ten", "Đèn B")]).await;
    t.duyet_het(&a, &ga).await;
    let m = lich_su::mot_muc(&t.p, &t.ds.to_string(), "VT-01").await.unwrap();
    let ls = m.iter().find(|m| m.nguon == a.label).unwrap();
    assert_eq!((ls.ban.len(), ls.ban[0].khoa.as_str(), ls.hai_chieu), (3, "", true));
    for (i, ten) in [(1, "Đèn A"), (2, "Bóng đèn LED")] {
        let r = sua::khoi_phuc(&t.p, t.me, &ls.ban[i].khoa).await.unwrap();
        assert!(r.ok, "{}", r.message);
        t.duyet_het(&a, &ga).await;
        assert_eq!(ga.hien()[0][1], ten);
    }

    // trả về trước một lần đồng bộ: sửa về cũ, mục mất thì ghi lại, mục mới thì xóa
    let mut a3 = A;
    a3[1] = "Nhầm";
    let g = Gia::moi(&[a3, ["VT-09", "Thừa", "", "", "", ""]]);
    assert_eq!(t.dong_bo(&a, &g).await, [1, 1, 0, 1]);
    let lan = lich_su::cac_lan(&t.p, &LocLan::default()).await.unwrap().lan.remove(0);
    let x = sua::tra_ve(&t.p, t.me, &lan.id, false).await.unwrap();
    assert_eq!((x.ok, x.sua, x.them_lai, x.xoa, t.cho().await.len()), (true, 1, 1, 1, 0), "{}", x.message);
    let x = sua::tra_ve(&t.p, t.me, &lan.id, true).await.unwrap();
    assert!(x.ok, "{}", x.message);
    assert_eq!(t.cho().await, ["SUA VT-01 ten CHO_DUYET", "THEM VT-02  CHO_GHI", "XOA VT-09  CHO_DUYET"]);
    chung::tu_chay(&t.p, &a, &g).await.unwrap();
    t.duyet_het(&a, &g).await;
    assert_eq!((g.hien(), t.dong_bo(&a, &g).await), (vec![A.map(String::from), B.map(String::from)], [0, 0, 2, 0]));

    // lần đầu đọc nguồn: không có gì để trả về (nếu không sẽ xóa cả Sheet)
    let dau = lich_su::cac_lan(&t.p, &LocLan { ds: t.ds.to_string(), ..Default::default() }).await.unwrap().lan.into_iter().filter(|l| l.nguon == a.label).next_back().unwrap();
    let x = sua::tra_ve(&t.p, t.me, &dau.id, true).await.unwrap();
    assert!(!x.ok && x.message.contains("lần đầu"), "{}", x.message);
    assert_eq!(g.hien().len(), 2);

    // đổi về Chỉ đọc khi còn việc chờ thì không được (kiểm ở `nguon::luu` bằng số này)
    t.sua(&a, "VT-01", &[("ten", "Z")]).await;
    assert_eq!(sua::con_cho(&t.p, a.id).await.unwrap(), 1);
    assert_eq!(hang_cho::cua_nguon(&t.p, &a).await.unwrap()[0].kind, KIND);
}
