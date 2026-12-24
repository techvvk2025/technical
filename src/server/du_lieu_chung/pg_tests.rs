//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). Dữ liệu giả; không gọi Google.

use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::doc_sheet::{BoDoc, KetQua};
use super::dong_bo::{chay_du_lieu, khai_bao, nguon_sap_go};
use super::{danh_sach, lich_su, muc, so_sanh, NHOM};
use crate::api::du_lieu_chung::{cot_goc, Cot, Kieu, KieuSo, LocLan, LocMuc, LocSoSanh, TinhTrang, KIND};
use crate::api::sheet_sync::SyncPreview;
use crate::server::databases::group_migrations::run_bundled_on;
use crate::server::sheet_sources::{self, SheetSourceRow};
use crate::server::sheet_sync::db::SyncError;

pub(super) struct The {
    pub p: PgPool,
    pub me: Uuid,
    pub ds: Uuid,
}

pub(super) async fn dung() -> Option<The> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    run_bundled_on(&p, NHOM).await.expect("cập nhật nhóm");
    let me = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('thu', 'Thử', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
    let r = danh_sach::luu(&p, me, "", " Vật  tư ", cot()).await.unwrap();
    assert!(r.ok, "{}", r.message);
    Some(The { ds: Uuid::parse_str(&r.code).unwrap(), p, me })
}

fn cot() -> Vec<Cot> {
    let mut c = cot_goc(None);
    c.push(Cot { ten: "Đơn vị tính".into(), ..Default::default() });
    c.push(Cot { ten: "Số lượng".into(), kieu: Kieu::So, ..Default::default() });
    c
}

pub(super) const TIEU_DE: [&str; 6] = ["MÃ", "TÊN", "NGÀY", "LOẠI", "ĐVT", "SL"];

impl The {
    pub async fn nguon(&self, ma: &str) -> SheetSourceRow {
        let id: Uuid = sqlx::query_scalar("INSERT INTO sheet_sources (kind, label, sheet_id, sheet_range) VALUES ($1, $2, $3, '''T''!A:F') RETURNING id")
            .bind(KIND)
            .bind(format!("Kho {ma}"))
            .bind(ma.repeat(30))
            .fetch_one(&self.p)
            .await
            .unwrap();
        let g: BTreeMap<&str, &str> = [("ma", "MÃ"), ("ten", "TÊN"), ("ngay", "NGÀY"), ("loai", "LOẠI"), ("c1", "ĐVT"), ("c2", "SL")].into();
        sqlx::query("INSERT INTO dlc_nguon (source_id, danh_sach_id, ghep) VALUES ($1, $2, $3)").bind(id).bind(self.ds).bind(Json(g)).execute(&self.p).await.unwrap();
        sheet_sources::get(&self.p, id).await.unwrap().unwrap()
    }

    pub async fn chay(&self, src: &SheetSourceRow, dong: &[[&str; 6]], commit: bool, xac_nhan: bool) -> Result<SyncPreview, SyncError> {
        let (h, ghep) = khai_bao(&self.p, src.id).await.unwrap().unwrap();
        let cot = h.cot();
        let doc = BoDoc::moi(&cot, &ghep, &TIEU_DE.map(String::from)).map(|mut b| {
            let chu: Vec<Vec<String>> = dong.iter().map(|r| r.map(String::from).to_vec()).collect();
            let gt = |i: usize| dong.iter().map(|r| if r[i].is_empty() { Value::Null } else { json!(r[i]) }).collect::<Vec<_>>();
            b.them_khuc(2, &chu, &HashMap::from([(2, gt(2)), (5, gt(5))]));
            b.kq
        });
        chay_du_lieu(&self.p, self.me, src, &h, doc, commit, xac_nhan, false).await
    }

    pub async fn xem(&self, l: LocMuc) -> (Vec<String>, [i64; 5]) {
        let t = muc::trang(&self.p, &LocMuc { ds: self.ds.to_string(), ..l }).await.unwrap().unwrap();
        (t.muc.into_iter().map(|m| m.o[0].clone()).collect(), t.dem)
    }
}

pub(super) const A: [&str; 6] = ["VT-01", "Bóng đèn LED", "05/01/2026", "Điện", "cái", "1.200"];
pub(super) const B: [&str; 6] = ["VT-02", "Ống nước Ø21", "", "Nước", "m", "12,5"];
pub(super) const C: [&str; 6] = ["VT-03", "Sơn 100%", "", "Sơn", "", ""];

fn dem(p: &SyncPreview) -> [usize; 4] {
    [p.new_rows, p.updated_rows, p.unchanged_rows, p.not_in_sheet_total]
}

#[tokio::test]
async fn them_sua_ngung_roi_dung_lai() {
    let Some(t) = dung().await else { return };
    let (a, b) = (t.nguon("a").await, t.nguon("b").await);
    let xem = t.chay(&a, &[A, B, C], false, false).await.unwrap();
    assert_eq!((dem(&xem), xem.committed, xem.has_changes()), ([3, 0, 0, 0], false, true));
    assert_eq!(t.xem(LocMuc::default()).await.1, [0; 5], "xem trước không ghi gì");
    let that = t.chay(&a, &[A, B, C], true, false).await.unwrap();
    assert!(that.committed && that.message.contains("thêm 3"), "{}", that.message);
    // chạy lại: không đổi, không thêm nhật ký
    let nk = || async { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM maintenance_history WHERE action = 'IMPORT'").fetch_one(&t.p).await.unwrap() };
    assert_eq!((dem(&t.chay(&a, &[A, B, C], true, false).await.unwrap()), nk().await), ([0, 0, 3, 0], 1));

    // sửa một cột gốc và một cột riêng, bỏ VT-03
    let mut a2 = A;
    (a2[1], a2[5]) = ("Bóng đèn LED 9W", "1.250");
    let p = t.chay(&a, &[a2, B], false, false).await.unwrap();
    assert_eq!((dem(&p), p.not_in_sheet.clone()), ([0, 1, 1, 1], vec!["VT-03".to_string()]));
    assert_eq!(p.changes[0].fields, "Tên hạng mục, Số lượng");
    assert!(p.changes[0].detail.contains("Số lượng: \"1.200\" → \"1.250\""), "{}", p.changes[0].detail);
    t.chay(&a, &[a2, B], true, false).await.unwrap();
    assert_eq!(t.xem(LocMuc::default()).await, (vec!["VT-01".into(), "VT-02".into(), "VT-03".into()], [3, 2, 0, 0, 1]));
    // VT-03 có lại trên Sheet: dùng lại đúng mục cũ
    let p = t.chay(&a, &[a2, B, C], true, false).await.unwrap();
    assert_eq!((dem(&p), p.changes[0].fields.as_str()), ([0, 1, 2, 0], "Tình trạng"));

    // nguồn thứ hai chỉ đụng mục của nó; mã giống nhau là trùng mã
    t.chay(&b, &[B], true, false).await.unwrap();
    assert_eq!(t.xem(LocMuc { tinh_trang: TinhTrang::TrungMa, ..Default::default() }).await, (vec!["VT-02".into(), "VT-02".into()], [4, 4, 2, 0, 0]));
    let ds = &danh_sach::tat_ca(&t.p).await.unwrap()[0];
    assert_eq!((ds.ten.as_str(), ds.so_muc, ds.so_trung, ds.nguon.len(), ds.cot_text()), ("Vật tư", 4, 1, 2, "9 cột gốc + 2 cột thêm".into()));
    // gỡ nguồn: mục chuyển sang Ngừng, còn trong app
    nguon_sap_go(&t.p, t.me, b.id).await.unwrap();
    sheet_sources::delete(&t.p, t.me, b.id).await.unwrap();
    assert_eq!(t.xem(LocMuc::default()).await.1, [4, 3, 0, 0, 1]);
}

#[tokio::test]
async fn tim_loc_va_doi_cot_tim() {
    let Some(t) = dung().await else { return };
    let a = t.nguon("a").await;
    t.chay(&a, &[A, B, C], true, false).await.unwrap();
    let tim = |s: &str| LocMuc { tim: s.into(), ..Default::default() };
    for (s, kq) in [("den bong", vec!["VT-01"]), ("ỐNG NƯỚC", vec!["VT-02"]), ("vt-0", vec!["VT-01", "VT-02", "VT-03"]), ("100%", vec!["VT-03"]), ("%", vec!["VT-03"]), ("_", vec![]), ("cái", vec![]), ("' OR 1=1", vec![])] {
        assert_eq!(t.xem(tim(s)).await.0, kq, "tìm {s:?}");
    }
    assert_eq!(t.xem(LocMuc { loai: "Nước".into(), ..Default::default() }).await.0, ["VT-02"]);
    // bật "Dùng để tìm" cho Đơn vị tính: tìm được ngay, không cần đồng bộ lại
    let h = danh_sach::mot(&t.p, t.ds).await.unwrap().unwrap();
    let mut c = h.cot();
    c[9].tim = true;
    assert!(danh_sach::luu(&t.p, t.me, &t.ds.to_string(), "Vật tư", c).await.unwrap().ok);
    assert_eq!(t.xem(tim("cai")).await.0, ["VT-01"]);
    assert!(danh_sach::luu(&t.p, t.me, "", "VẬT TƯ", cot_goc(None)).await.unwrap().message.contains("Đã có"));
    // xuất: đúng cột, ngày và số kiểu Việt Nam
    let (ds, m) = muc::tat_ca(&t.p, &LocMuc { ds: t.ds.to_string(), ..Default::default() }, 100).await.unwrap().unwrap();
    let b = super::xuat_file::bang(&ds, m);
    assert_eq!(b.headers.len(), 13);
    assert_eq!((b.rows[0][2].as_str(), b.rows[0][9].as_str(), b.rows[0][10].as_str(), b.rows[1][10].as_str()), ("05/01/2026", "cái", "1.200", "12,5"));
}

#[tokio::test]
async fn ngung_qua_nua_phai_xac_nhan_va_loi_thi_giu_nguyen() {
    let Some(t) = dung().await else { return };
    let a = t.nguon("a").await;
    let ma: Vec<String> = (0..30).map(|i| format!("M{i:02}")).collect();
    let nhieu: Vec<[&str; 6]> = ma.iter().map(|m| [m.as_str(), "Tên", "", "", "", ""]).collect();
    t.chay(&a, &nhieu, true, false).await.unwrap();
    let p = t.chay(&a, &nhieu[..10], true, false).await.unwrap();
    assert!(!p.ok && !p.committed && p.confirm_reason.contains("20/30"), "{}", p.message);
    assert_eq!(t.xem(LocMuc::default()).await.1, [30, 30, 0, 0, 0]);
    // mất cột đã ghép: dừng, giữ nguyên
    sqlx::query("UPDATE dlc_nguon SET ghep = ghep || '{\"vi_tri\": \"VỊ TRÍ\"}'").execute(&t.p).await.unwrap();
    assert!(matches!(t.chay(&a, &nhieu, true, true).await, Err(SyncError::Blocked(m)) if m.contains("VỊ TRÍ")));
    let i = crate::server::source_issues::detail(&t.p, a.id).await.unwrap();
    assert_eq!((i.sync.issues.len(), i.header.unwrap().missing_required), (1, vec!["VỊ TRÍ".to_string()]));
    sqlx::query("UPDATE dlc_nguon SET ghep = ghep - 'vi_tri'").execute(&t.p).await.unwrap();
    assert!(t.chay(&a, &nhieu[..10], true, true).await.unwrap().committed);
    assert_eq!(t.xem(LocMuc::default()).await.1, [30, 10, 0, 0, 20]);
}

#[tokio::test]
async fn lich_su_giu_ban_cu() {
    let Some(t) = dung().await else { return };
    let a = t.nguon("a").await;
    t.chay(&a, &[A, B], true, false).await.unwrap();
    let mut a2 = A;
    a2[1] = "Đèn 9W";
    t.chay(&a, &[a2, B, C], true, false).await.unwrap();
    t.chay(&a, &[a2, B, C], true, false).await.unwrap(); // không đổi: không thêm lần nào
    a2[1] = "Đèn 12W";
    t.chay(&a, &[a2, C], true, false).await.unwrap();
    let l = lich_su::cac_lan(&t.p, &LocLan::default()).await.unwrap();
    assert_eq!((l.tong, l.lan.iter().map(|l| [l.them, l.sua, l.ngung]).collect::<Vec<_>>()), (3, vec![[0, 1, 1], [1, 1, 0], [2, 0, 0]]));
    assert_eq!((l.lan[0].nguoi.as_str(), l.lan[0].danh_sach.as_str()), ("Thử", "Vật tư"));
    // xem một lần cũ: đúng nội dung lúc đó, không lẫn thay đổi sau này
    let doi = |v: Vec<crate::api::du_lieu_chung::ThayDoi>| v.into_iter().map(|d| format!("{}|{}", d.ma, d.doi)).collect::<Vec<_>>();
    assert_eq!(doi(lich_su::mot_lan(&t.p, &l.lan[1].id).await.unwrap()), ["VT-01|Tên hạng mục: \"Bóng đèn LED\" → \"Đèn 9W\"", "VT-03|Tạo mục"]);
    assert_eq!(doi(lich_su::mot_lan(&t.p, &l.lan[0].id).await.unwrap()), ["VT-01|Tên hạng mục: \"Đèn 9W\" → \"Đèn 12W\"", "VT-02|Ngừng"]);
    // một mục: mới nhất trước, bản cuối là lúc tạo
    let m = lich_su::mot_muc(&t.p, &t.ds.to_string(), " VT-01 ").await.unwrap();
    assert_eq!((m.len(), m[0].ban.len(), m[0].ban[0].hien_tai, m[0].ban[1].hien_tai, m[0].ban[2].doi.as_str()), (1, 3, true, false, "Tạo mục"));
    // VT-02 có lại rồi gỡ nguồn: cũng có trong lịch sử
    t.chay(&a, &[a2, B, C], true, false).await.unwrap();
    nguon_sap_go(&t.p, t.me, a.id).await.unwrap();
    let l = lich_su::cac_lan(&t.p, &LocLan { ds: t.ds.to_string(), ..Default::default() }).await.unwrap();
    assert_eq!((l.tong, l.lan[0].ghi_chu.as_str(), l.lan[0].ngung), (5, "Gỡ nguồn", 3));
    let m = lich_su::mot_muc(&t.p, &t.ds.to_string(), "VT-02").await.unwrap();
    assert_eq!(m[0].ban.iter().map(|b| b.doi.as_str()).collect::<Vec<_>>(), ["Ngừng", "Tình trạng: \"Ngừng\" → \"Đang dùng\"", "Ngừng", "Tạo mục"]);
}

#[tokio::test]
async fn so_sanh_hai_nguon() {
    let Some(t) = dung().await else { return };
    let (a, b) = (t.nguon("a").await, t.nguon("b").await);
    let mut a2 = A;
    (a2[2], a2[5]) = ("06/01/2026", "1.300");
    t.chay(&a, &[A, B, C], true, false).await.unwrap();
    t.chay(&b, &[a2, B, ["VT-09", "Chỉ B", "", "", "", ""]], true, false).await.unwrap();
    let so = |kieu, a: Uuid, b: Uuid| {
        let l = LocSoSanh { ds: t.ds.to_string(), a: a.to_string(), b: b.to_string(), kieu, trang: 1 };
        let p = t.p.clone();
        async move { so_sanh::trang(&p, &l, 50).await.unwrap() }
    };
    let s = so(KieuSo::Khac, a.id, b.id).await.unwrap();
    assert_eq!((s.dem, s.dong.iter().map(|d| [d.ma.as_str(), &d.cot, &d.a, &d.b]).collect::<Vec<_>>()), ([1, 1, 1, 1], vec![["VT-01", "Ngày", "05/01/2026", "06/01/2026"], ["VT-01", "Số lượng", "1.200", "1.300"]]));
    let mut ma = Vec::new();
    for k in [KieuSo::ChiA, KieuSo::ChiB, KieuSo::Giong] {
        ma.push(so(k, a.id, b.id).await.unwrap().dong[0].ma.clone());
    }
    assert_eq!(ma, ["VT-03", "VT-09", "VT-02"]);
    assert!(so(KieuSo::Khac, a.id, t.me).await.is_none(), "id không phải nguồn của danh sách");
    // mục Ngừng không đem so
    t.chay(&a, &[A, B], true, false).await.unwrap();
    assert_eq!(so(KieuSo::Khac, a.id, b.id).await.unwrap().dem, [1, 0, 1, 1]);
}

/// Danh sách lớn: đo tốc độ tìm và đồng bộ. Chạy tay: `cargo test do_toc_do -- --ignored --nocapture`.
#[tokio::test]
#[ignore]
async fn do_toc_do_danh_sach_lon() {
    let Some(t) = dung().await else { return };
    let a = t.nguon("a").await;
    let n: i32 = std::env::var("DLC_SO_DONG").ok().and_then(|v| v.parse().ok()).unwrap_or(1_000_000);
    sqlx::query("INSERT INTO dlc_muc (danh_sach_id, source_id, ma, ten, loai, tim) SELECT $1, gen_random_uuid(), 'X-' || i, 'Muc so ' || i, 'L' || i % 40, 'x-' || i || ' muc so ' || i FROM generate_series(1, $2) i")
        .bind(t.ds).bind(n).execute(&t.p).await.unwrap();
    sqlx::query("ANALYZE dlc_muc").execute(&t.p).await.unwrap();
    for (ten, l) in [("mở trang", LocMuc::default()), ("tìm 98765", LocMuc { tim: "98765".into(), ..Default::default() }), ("trang cuối", LocMuc { trang: n as i64 / 50, ..Default::default() }), ("trùng mã", LocMuc { tinh_trang: TinhTrang::TrungMa, ..Default::default() })] {
        let d = std::time::Instant::now();
        let kq = t.xem(l).await;
        println!("{ten}: {:?} ({} mục)", d.elapsed(), kq.0.len());
    }
    let ma: Vec<String> = (0..50_000).map(|i| format!("S{i}")).collect();
    let dong: Vec<[&str; 6]> = ma.iter().map(|m| [m.as_str(), "Bóng đèn", "05/01/2026", "Điện", "cái", "12"]).collect();
    for lan in ["đồng bộ 50.000 dòng lần đầu", "đồng bộ lại không đổi"] {
        let d = std::time::Instant::now();
        t.chay(&a, &dong, true, true).await.unwrap();
        println!("{lan}: {:?}", d.elapsed());
    }
    // Đổi cả 50.000 dòng (giữ 50.000 bản cũ), rồi so với một nguồn 50.000 dòng khác
    let doi: Vec<[&str; 6]> = ma.iter().map(|m| [m.as_str(), "Bóng đèn", "05/01/2026", "Điện", "cái", "13"]).collect();
    let b = t.nguon("b").await;
    for (ten, src, d2) in [("đổi 50.000 dòng", &a, &doi), ("nguồn thứ hai 50.000 dòng", &b, &dong)] {
        let d = std::time::Instant::now();
        t.chay(src, d2, true, true).await.unwrap();
        println!("{ten}: {:?}", d.elapsed());
    }
    let l = LocSoSanh { ds: t.ds.to_string(), a: a.id.to_string(), b: b.id.to_string(), kieu: KieuSo::Khac, trang: 1 };
    let d = std::time::Instant::now();
    let s = so_sanh::trang(&t.p, &l, 50).await.unwrap().unwrap();
    println!("so sánh hai nguồn: {:?} {:?}", d.elapsed(), s.dem);
    let d = std::time::Instant::now();
    let lan = lich_su::cac_lan(&t.p, &LocLan::default()).await.unwrap();
    let n = lich_su::mot_lan(&t.p, &lan.lan[1].id).await.unwrap().len();
    println!("lịch sử và xem một lần ({n} dòng đầu): {:?}", d.elapsed());
    let co: Vec<(String, i64)> = sqlx::query_as("SELECT c, pg_total_relation_size(c::regclass) / 1024 FROM unnest(ARRAY['dlc_cu', 'dlc_lan']) c").fetch_all(&t.p).await.unwrap();
    println!("dung lượng (KB): {co:?}");
    let _ = KetQua::default();
}
