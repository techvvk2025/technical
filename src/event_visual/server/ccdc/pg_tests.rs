//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch: DROP SCHEMA public). Chạy `--test-threads=1`.
//! Dữ liệu giả, tên giả.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::du_lieu;
use super::quyen::{self, Quyen};
use crate::event_visual::api::ccdc::{CachTinhTbCcdc, DungCuCcdc, HeSoCcdc, LoaiSuKienCcdc, SanhCcdc, ThietBiCcdc, TieuChuanCcdc, TuKhoaCcdc};
use crate::server::auth::users::{AuthUser, Role};
use crate::server::databases::group_migrations::run_bundled_on;

async fn pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    for code in ["tiec", "kho_cc_dc"] {
        run_bundled_on(&p, code).await.expect("cập nhật nhóm");
    }
    Some(p)
}

fn admin() -> Quyen {
    Quyen { user_id: Uuid::nil(), admin: true, bo_phan: None, truong: false, duoc_sua: false }
}

fn moi(ten: &str, bp: &str, kho: i32) -> ThietBiCcdc {
    ThietBiCcdc { id: String::new(), ten: ten.into(), bo_phan: bp.into(), co_trong_kho: kho, cong_du_phong: false, hien: true, tu_tinh: false, sua_duoc: true, tu_dem: false }
}

async fn id_cua(p: &PgPool, ten: &str) -> Uuid {
    sqlx::query_scalar("SELECT an_id FROM ccdc_thiet_bi WHERE ten = $1").bind(ten).fetch_one(p).await.unwrap()
}

#[tokio::test]
async fn danh_muc_tao_id_va_xoa_bi_tu_choi() {
    let Some(p) = pool().await else { return };
    let q = admin();
    let mut tx = p.begin().await.unwrap();
    let doi = du_lieu::luu_danh_muc(&mut tx, &q, &[moi("Loa full", "KT", 8), moi("Micro cầm tay", "KT", 16), moi("Ghế tiệc", "FB", 800)]).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(doi.len(), 3);
    let ma: Vec<String> = sqlx::query_scalar("SELECT ma FROM ccdc_thiet_bi WHERE nguon_so = 'tieu_chuan' ORDER BY stt").fetch_all(&p).await.unwrap();
    assert_eq!(ma, ["KT-CH-LF-00001", "KT-CH-MCT-00001", "FB-CH-GT-00001"]);
    // trùng tên trong cùng bộ phận: từ chối
    let mut tx = p.begin().await.unwrap();
    assert!(du_lieu::luu_danh_muc(&mut tx, &q, &[moi("loa FULL", "KT", 1)]).await.unwrap_err().contains("đã có"));
    drop(tx);

    // thông số tiêu chuẩn dùng Loa full ở "Tiệc cưới" và "Hội nghị"
    let loa = id_cua(&p, "Loa full").await;
    let dong = |loai: &str, n: i32| TieuChuanCcdc {
        id: String::new(),
        loai_su_kien: loai.into(),
        bo_phan: "KT".into(),
        so_line: 2,
        khach_tu: Some(1),
        khach_den: Some(400),
        du_phong: None,
        so_luong: vec![(loa.to_string(), Some(n))],
    };
    // loại sự kiện phải có trong danh sách Loại sự kiện (3.1)
    let mut tx = p.begin().await.unwrap();
    assert!(du_lieu::luu_tieu_chuan(&mut tx, &q, "KT", &[dong("Tiệc cưới", 4)]).await.unwrap_err().contains("chưa có trong danh sách"));
    drop(tx);
    sqlx::query("INSERT INTO ccdc_loai_su_kien (ten) VALUES ('Tiệc cưới'), ('Hội nghị'), ('Gala')").execute(&p).await.unwrap();
    let mut tx = p.begin().await.unwrap();
    du_lieu::luu_tieu_chuan(&mut tx, &q, "KT", &[dong("Tiệc cưới", 4), dong("Hội nghị", 2), dong("Gala", 0)]).await.unwrap();
    tx.commit().await.unwrap();

    // xóa: từ chối, nêu các loại sự kiện đang dùng (không nêu Gala vì số 0)
    let mut tx = p.begin().await.unwrap();
    let e = du_lieu::xoa_thiet_bi(&mut tx, &q, loa).await.unwrap_err();
    drop(tx);
    assert!(e.contains("Hội nghị, Tiệc cưới") && !e.contains("Gala"), "{e}");
    // về 0 ở các dòng đó thì xóa được; Danh sách thiết bị tổng (equipment) không bị đụng
    sqlx::query("UPDATE ccdc_tieu_chuan_so_luong SET so_luong = 0").execute(&p).await.unwrap();
    let truoc: i64 = sqlx::query_scalar("SELECT count(*) FROM equipment").fetch_one(&p).await.unwrap();
    let mut tx = p.begin().await.unwrap();
    du_lieu::xoa_thiet_bi(&mut tx, &q, loa).await.unwrap();
    tx.commit().await.unwrap();
    let con: i64 = sqlx::query_scalar("SELECT count(*) FROM ccdc_thiet_bi WHERE ten = 'Loa full'").fetch_one(&p).await.unwrap();
    assert_eq!(con, 0);
    let sau: i64 = sqlx::query_scalar("SELECT count(*) FROM equipment").fetch_one(&p).await.unwrap();
    assert_eq!(truoc, sau);
    // thiết bị mới cùng tên sau khi xóa: số tiếp theo không dùng lại số cũ khi còn ID khác cùng phần chữ
    let mut tx = p.begin().await.unwrap();
    du_lieu::luu_danh_muc(&mut tx, &q, &[moi("Loa full", "KT", 8)]).await.unwrap();
    tx.commit().await.unwrap();

    // người không được sửa bộ phận FB thì không sửa được
    let kt = Quyen {
        admin: false,
        bo_phan: Some(quyen::BoPhan { id: Uuid::nil(), ma: "KT".into(), ten: "Kỹ thuật".into(), mau: "#000000".into() }),
        truong: true,
        ..admin()
    };
    let ghe = id_cua(&p, "Ghế tiệc").await;
    let mut tx = p.begin().await.unwrap();
    assert!(du_lieu::xoa_thiet_bi(&mut tx, &kt, ghe).await.is_err());
    assert!(du_lieu::luu_danh_muc(&mut tx, &kt, &[moi("Bàn tròn", "FB", 1)]).await.is_err());
    assert!(du_lieu::luu_tieu_chuan(&mut tx, &kt, "FB", &[]).await.is_err());
    drop(tx);
}

#[tokio::test]
async fn sanh_va_tiec_tu_beo() {
    let Some(p) = pool().await else { return };
    let mut tx = p.begin().await.unwrap();
    du_lieu::luu_sanh(&mut tx, &[SanhCcdc { id: String::new(), ten: "Felix 1".into(), so_line: Some(2) }]).await.unwrap();
    tx.commit().await.unwrap();
    let mut tx = p.begin().await.unwrap();
    assert!(du_lieu::luu_sanh(&mut tx, &[SanhCcdc { id: String::new(), ten: "grand felix".into(), so_line: Some(3) }]).await.is_err());
    assert!(du_lieu::luu_sanh(&mut tx, &[SanhCcdc { id: String::new(), ten: "Nora 9".into(), so_line: None }]).await.is_err());
    drop(tx);
    let s = du_lieu::sanh(&p).await.unwrap();
    assert_eq!(s.iter().map(|(_, t, n)| (t.as_str(), *n)).collect::<Vec<_>>(), [("Felix 1", 2)]);
    // danh sách rỗng = xóa hết sảnh nhập tay
    let mut tx = p.begin().await.unwrap();
    du_lieu::luu_sanh(&mut tx, &[]).await.unwrap();
    tx.commit().await.unwrap();
    assert!(du_lieu::sanh(&p).await.unwrap().is_empty());

    sqlx::raw_sql(
        "INSERT INTO events (event_key, event_date, slot, event_name, event_type, location, technical, guests_guaranteed, guests_reserve) VALUES \
         ('THU/CC/1', '2026-12-14', 18, 'Tiệc thử một', 'Tiệc cưới', 'FELIX 1 - 2 LINES', '- Sân khấu: 6m x 3m6 x 0.6m', 300, 20), \
         ('THU/CC/2', '2026-12-14', 8, 'Tiệc thử hai', 'Hội nghị', 'NORA 1', '', NULL, NULL), \
         ('THU/CC/3', '2026-12-15', 8, 'Ngày khác', 'Hội nghị', 'NORA 1', '', 10, NULL)",
    )
    .execute(&p)
    .await
    .unwrap();
    let d = chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let ds = du_lieu::tiec(&p, d, d).await.unwrap();
    assert_eq!(ds.len(), 2);
    let mot = ds.iter().find(|t| t.ten == "Tiệc thử một").unwrap();
    assert_eq!(mot.khach, Some(320));
    assert_eq!((mot.tam.san_khau_lon, mot.tam.san_khau_nho), (7, 1));
    assert_eq!(ds.iter().find(|t| t.ten == "Tiệc thử hai").unwrap().khach, None);
}

#[tokio::test]
async fn quyen_doc_tu_database() {
    let Some(p) = pool().await else { return };
    let dep: Uuid = sqlx::query_scalar("INSERT INTO departments (name, code) VALUES ('Kỹ thuật', 'KT') RETURNING id").fetch_one(&p).await.unwrap();
    let add = |name: &'static str, role: &'static str, dept: Option<Uuid>, head: bool| {
        let p = p.clone();
        async move {
            sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO users (username, full_name, password_hash, role, department_id, is_department_head) VALUES ($1, 'Tên Người Dùng Thử Dài', 'x', $2, $3, $4) RETURNING id",
            )
            .bind(name)
            .bind(role)
            .bind(dept)
            .bind(head)
            .fetch_one(&p)
            .await
            .unwrap()
        }
    };
    let au = |id: Uuid, role: Role, dept: Option<Uuid>| AuthUser { id, username: "thu".into(), full_name: "Tên Người Dùng Thử Dài".into(), role, must_change_password: false, department_id: dept, xem_thu: false };
    let khong = add("khong_bo_phan", "VIEWER", None, false).await;
    assert_eq!(quyen::doc(&p, &au(khong, Role::Viewer, None)).await.unwrap_err(), quyen::KHONG_BO_PHAN);
    let ad = add("quan_tri_thu", "ADMIN", None, false).await;
    assert!(quyen::doc(&p, &au(ad, Role::Admin, None)).await.unwrap().admin);
    let truong = add("truong_thu", "EDITOR", Some(dep), true).await;
    let q = quyen::doc(&p, &au(truong, Role::Editor, Some(dep))).await.unwrap();
    assert!(q.truong && q.sua("KT") && q.chon_nguoi(dep));
    let tv = add("thanh_vien_thu", "VIEWER", Some(dep), false).await;
    let q = quyen::doc(&p, &au(tv, Role::Viewer, Some(dep))).await.unwrap();
    assert!(!q.sua("KT") && q.xem_ma("KT") && !q.xem_ma("FB"));
    sqlx::query("INSERT INTO ccdc_nguoi_sua (user_id, department_id, added_by) VALUES ($1, $2, $3)").bind(tv).bind(dep).bind(truong).execute(&p).await.unwrap();
    let q = quyen::doc(&p, &au(tv, Role::Viewer, Some(dep))).await.unwrap();
    assert!(q.sua("KT") && !q.chon_nguoi(dep));
}

/// L025: 4 dòng tấm sân khấu / catwalk đổi "KT" sang mã bộ phận tên "Kỹ thuật"; không đúng một bộ phận thì không đổi,
/// mục D có câu báo.
#[tokio::test]
async fn doi_ma_kt_sang_bo_phan_ky_thuat() {
    use super::bo_phan_kt;
    use crate::server::databases::checks;
    let Some(p) = pool().await else { return };
    let dem = |ma: &'static str| {
        let p = p.clone();
        async move { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM ccdc_thiet_bi WHERE bo_phan = $1").bind(ma).fetch_one(&p).await.unwrap() }
    };
    assert_eq!(dem("KT").await, 4);
    // chưa có bộ phận Kỹ thuật: không đổi, có câu báo
    assert_eq!(bo_phan_kt::sua(&p).await.unwrap(), 0);
    assert!(checks::note("kho_cc_dc").unwrap().contains("không có bộ phận"));
    // hai bộ phận cùng tên: không đổi
    sqlx::query("INSERT INTO departments (name, code) VALUES ('Kỹ Thuật', 'TECH'), ('KY THUAT', 'TECH2')").execute(&p).await.unwrap();
    assert_eq!(bo_phan_kt::sua(&p).await.unwrap(), 0);
    assert!(checks::note("kho_cc_dc").unwrap().contains("2 bộ phận"));
    // đúng một bộ phận: đổi 4 dòng, câu báo mất; chạy lại không đổi gì
    sqlx::query("DELETE FROM departments WHERE code = 'TECH2'").execute(&p).await.unwrap();
    assert_eq!(bo_phan_kt::sua(&p).await.unwrap(), 4);
    assert_eq!((dem("KT").await, dem("TECH").await), (0, 4));
    assert!(checks::note("kho_cc_dc").is_none());
    assert_eq!(bo_phan_kt::sua(&p).await.unwrap(), 0);
}

/// Cách tính theo bộ phận: loại sự kiện chung / riêng, cách tính, hệ số, bảng từ khóa; đọc lại thành cài đặt để tính.
#[tokio::test]
async fn cach_tinh_theo_bo_phan_luu_va_doc_lai() {
    use super::tinh::CachTinh;
    let Some(p) = pool().await else { return };
    let q = admin();
    let mut tx = p.begin().await.unwrap();
    du_lieu::luu_danh_muc(&mut tx, &q, &[moi("Chén súp", "BEP", 600), moi("Ly bia", "FB", 900), moi("Ghế", "FB", 600)]).await.unwrap();
    tx.commit().await.unwrap();
    let (chen, ly, ghe) = (id_cua(&p, "Chén súp").await, id_cua(&p, "Ly bia").await, id_cua(&p, "Ghế").await);

    // 3.1: loại chung (admin) + loại riêng của FB; trưởng bộ phận FB không thêm được loại chung
    let loai = |ten: &str, rieng: bool| LoaiSuKienCcdc { id: String::new(), ten: ten.into(), rieng };
    let mut tx = p.begin().await.unwrap();
    let d = du_lieu::luu_loai_su_kien(&mut tx, &q, "FB", &[loai("HAPPY WEDDING", false), loai("Tiệc buffet đứng", true)]).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(d.len(), 2);
    let ds = du_lieu::loai_su_kien(&p).await.unwrap();
    assert_eq!(du_lieu::api_loai(&ds, "FB").len(), 2);
    assert_eq!(du_lieu::api_loai(&ds, "BEP").len(), 1, "loại riêng chỉ bộ phận FB thấy");
    let truong_fb = Quyen { admin: false, bo_phan: Some(quyen::BoPhan { id: Uuid::nil(), ma: "FB".into(), ten: "F&B".into(), mau: "#000".into() }), truong: true, ..admin() };
    let mut tx = p.begin().await.unwrap();
    let mut them = du_lieu::api_loai(&ds, "FB");
    them.push(loai("Gala", false));
    assert!(du_lieu::luu_loai_su_kien(&mut tx, &truong_fb, "FB", &them).await.unwrap_err().contains("quản trị viên"));
    drop(tx);

    // 3.2: FB mặc định theo bàn, Ly bia đổi sang theo thức uống; BEP theo món
    let mut tx = p.begin().await.unwrap();
    let ct = |id: Uuid, c: &str| CachTinhTbCcdc { id: id.to_string(), ten: String::new(), cach_tinh: c.into() };
    du_lieu::luu_cach_tinh(&mut tx, &q, "FB", "ban", &[ct(ly, "thuc_uong"), ct(ghe, "")]).await.unwrap();
    du_lieu::luu_cach_tinh(&mut tx, &q, "BEP", "mon", &[]).await.unwrap();
    // hệ số: Ghế 1 cho mọi loại, 1,5 cho HAPPY WEDDING; loại không có trong danh sách thì từ chối
    let hs = |l: &str, h: f64| HeSoCcdc { thiet_bi_id: ghe.to_string(), loai_su_kien: l.into(), he_so: Some(h) };
    assert!(du_lieu::luu_he_so(&mut tx, &q, "FB", &[hs("Không có", 1.0)]).await.unwrap_err().contains("chưa có trong danh sách"));
    du_lieu::luu_he_so(&mut tx, &q, "FB", &[hs("", 1.0), hs("happy wedding", 1.5)]).await.unwrap();
    assert!(du_lieu::luu_he_so(&mut tx, &q, "FB", &[hs("", 1.0), hs("happy wedding", 1.5)]).await.unwrap().is_empty(), "không đổi thì không ghi");
    // từ khóa
    let tk = |chu: &str, tb: Uuid, n: i32, theo_ban: bool| TuKhoaCcdc { id: String::new(), tu_khoa: chu.into(), dung_cu: vec![DungCuCcdc { thiet_bi_id: tb.to_string(), so_luong: Some(n), theo_ban }] };
    du_lieu::luu_tu_khoa(&mut tx, &q, "BEP", false, &[tk("Súp", chen, 1, false)]).await.unwrap();
    du_lieu::luu_tu_khoa(&mut tx, &q, "FB", true, &[tk("Bia", ly, 2, false)]).await.unwrap();
    assert!(du_lieu::luu_tu_khoa(&mut tx, &q, "FB", true, &[tk("Bia", ly, 2, false), tk("BIA", ly, 1, false)]).await.unwrap_err().contains("trùng"));
    tx.commit().await.unwrap();

    let cfg = du_lieu::cau_hinh(&p).await.unwrap();
    assert_eq!(cfg.mac_dinh.get("FB"), Some(&CachTinh::Ban));
    assert_eq!(cfg.he_so.len(), 2);
    assert_eq!(cfg.tu_khoa.len(), 2);
    let tb = du_lieu::thiet_bi(&p).await.unwrap();
    assert_eq!(tb.iter().find(|x| x.an_id == ly).unwrap().cach_tinh, Some(CachTinh::ThucUong));
    assert_eq!(cfg.cach(tb.iter().find(|x| x.an_id == ghe).unwrap()), CachTinh::Ban);

    // đổi tên loại chung: hệ số đổi theo; dụng cụ đang dùng ở từ khóa thì không xóa được
    let ds = du_lieu::loai_su_kien(&p).await.unwrap();
    let mut doi_ten = du_lieu::api_loai(&ds, "FB");
    doi_ten[0].ten = "Happy Wedding 2".into();
    let mut tx = p.begin().await.unwrap();
    du_lieu::luu_loai_su_kien(&mut tx, &q, "FB", &doi_ten).await.unwrap();
    assert!(du_lieu::xoa_thiet_bi(&mut tx, &q, chen).await.unwrap_err().contains("Súp"));
    tx.commit().await.unwrap();
    let l: i64 = sqlx::query_scalar("SELECT count(*) FROM ccdc_he_so WHERE loai_su_kien = 'Happy Wedding 2'").fetch_one(&p).await.unwrap();
    assert_eq!(l, 1);
}

/// Ô 13 (1a 2b 3a 4a): Có trong kho tự đếm (cùng nhóm + tên, bỏ ngưng sử dụng / đã xóa), kiểu đếm theo nhóm, đổi phần
/// nhóm trong ID chỉ khi admin xác nhận.
#[tokio::test]
async fn nhom_thiet_bi_dem_kho_kieu_dem_doi_ma() {
    use super::nhom;
    use crate::event_visual::api::ccdc::NhomCcdc;
    let Some(p) = pool().await else { return };
    let q = admin();
    let at: Uuid = sqlx::query_scalar("INSERT INTO equipment_groups (name) VALUES ('ÂM THANH') RETURNING id").fetch_one(&p).await.unwrap();
    let asg: Uuid = sqlx::query_scalar("INSERT INTO equipment_groups (name) VALUES ('ÁNH SÁNG') RETURNING id").fetch_one(&p).await.unwrap();
    sqlx::query(
        "INSERT INTO equipment (code, name, group_id, frequency_label, out_of_service_at, deleted_at) VALUES \
         ('A1', 'Loa full', $1, 'Hàng tháng', NULL, NULL), ('A2', 'Loa full', $1, 'Hàng tháng', NULL, NULL), \
         ('A3', 'LOA  Full ', $1, 'Hàng tháng', NULL, NULL), ('A4', 'Loa full', $1, 'Hàng tháng', now(), NULL), \
         ('A5', 'Loa full', $1, 'Hàng tháng', NULL, now()), ('A6', 'Loa sub', $1, 'Hàng tháng', NULL, NULL), \
         ('B1', 'Loa full', $2, 'Hàng tháng', NULL, NULL), ('B2', 'Đèn par', $2, 'Hàng tháng', NULL, NULL)",
    )
    .bind(at)
    .bind(asg)
    .execute(&p)
    .await
    .unwrap();
    let mut tx = p.begin().await.unwrap();
    du_lieu::luu_danh_muc(&mut tx, &q, &[moi("Loa full", "KT", 7), moi("Micro", "KT", 10), moi("Đèn par", "KT", 4), moi("Ghế", "FB", 50)]).await.unwrap();
    tx.commit().await.unwrap();
    let (loa, den, micro) = (id_cua(&p, "Loa full").await, id_cua(&p, "Đèn par").await, id_cua(&p, "Micro").await);
    let ds = nhom::nhom_ds(&p).await.unwrap();
    let dong = |ma_at: &str, kieu_at: &str, ma_as: &str, tb_at: Vec<Uuid>, tb_as: Vec<Uuid>| {
        vec![
            NhomCcdc { id: at.to_string(), ten: "ÂM THANH".into(), ma: ma_at.into(), kieu_dem: kieu_at.into(), tu_khoa: "loa, Âm thanh".into(), thiet_bi: tb_at.iter().map(Uuid::to_string).collect() },
            NhomCcdc { id: asg.to_string(), ten: "ÁNH SÁNG".into(), ma: ma_as.into(), kieu_dem: "A".into(), tu_khoa: String::new(), thiet_bi: tb_as.iter().map(Uuid::to_string).collect() },
        ]
    };
    let ma_cua = |id: Uuid| {
        let p = p.clone();
        async move { sqlx::query_scalar::<_, String>("SELECT ma FROM ccdc_thiet_bi WHERE an_id = $1").bind(id).fetch_one(&p).await.unwrap() }
    };

    // Lưu nhóm: Loa full vào ÂM THANH (kiểu B), Đèn par vào ÁNH SÁNG (kiểu A). ID chưa đổi.
    let mut tx = p.begin().await.unwrap();
    nhom::luu_nhom(&mut tx, &q, &ds, &dong("AT", "B", "AS", vec![loa], vec![den])).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(ma_cua(loa).await, "KT-CH-LF-00001");

    // 4a: Có trong kho của Loa full (B, có nhóm) = 2 + 1 ("LOA  Full " cùng tên sau khi bỏ dấu/hoa thường/khoảng trắng),
    // không tính cái ngưng sử dụng, đã xóa, khác tên, khác nhóm. Đèn (A) và Micro (chưa có nhóm) giữ số nhập tay.
    let doc = || {
        let p = p.clone();
        async move {
            let mut tb = du_lieu::thiet_bi(&p).await.unwrap();
            nhom::ap_co_trong_kho(&mut tb, &p).await.unwrap();
            tb
        }
    };
    let tb = doc().await;
    let kho = |tb: &[super::tinh::ThietBi], id: Uuid| tb.iter().find(|x| x.an_id == id).map(|x| (x.co_trong_kho, x.tu_dem(), x.kieu_a)).unwrap();
    assert_eq!(kho(&tb, loa), (3, true, false));
    assert_eq!(kho(&tb, den), (4, false, true));
    assert_eq!(kho(&tb, micro), (10, false, false));
    // Danh mục gửi số khác cho thiết bị tự đếm: bỏ qua, số nhập tay cũ giữ nguyên
    let mut sua = moi("Loa full", "KT", 99);
    sua.id = loa.to_string();
    let mut tx = p.begin().await.unwrap();
    assert!(du_lieu::luu_danh_muc(&mut tx, &q, &[sua]).await.unwrap().is_empty());
    tx.commit().await.unwrap();
    let luu: i32 = sqlx::query_scalar("SELECT co_trong_kho FROM ccdc_thiet_bi WHERE an_id = $1").bind(loa).fetch_one(&p).await.unwrap();
    assert_eq!(luu, 7);

    // 3a: kiểu đếm theo nhóm — ÂM THANH đổi sang A thì Loa full nhập tay (7)
    let mut tx = p.begin().await.unwrap();
    nhom::luu_nhom(&mut tx, &q, &ds, &dong("AT", "A", "AS", vec![loa], vec![den])).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(kho(&doc().await, loa), (7, false, true));

    // Mã nhóm trùng: từ chối (5b); mã CH: từ chối
    let mut tx = p.begin().await.unwrap();
    assert!(nhom::luu_nhom(&mut tx, &q, &ds, &dong("AT", "B", "AT", vec![loa], vec![den])).await.unwrap_err().contains("trùng"));
    drop(tx);
    let mut tx = p.begin().await.unwrap();
    assert!(nhom::luu_nhom(&mut tx, &q, &ds, &dong("CH", "B", "AS", vec![loa], vec![den])).await.is_err());
    drop(tx);

    // Người sửa được bộ phận FB không đổi được nhóm của thiết bị Kỹ thuật
    let fb = Quyen { admin: false, bo_phan: Some(quyen::BoPhan { id: Uuid::nil(), ma: "FB".into(), ten: "F&B".into(), mau: "#000000".into() }), truong: true, ..admin() };
    let mut tx = p.begin().await.unwrap();
    nhom::luu_nhom(&mut tx, &fb, &ds, &dong("AT", "A", "AS", vec![], vec![loa, den])).await.unwrap();
    tx.commit().await.unwrap();
    let g: Option<Uuid> = sqlx::query_scalar("SELECT nhom_id FROM ccdc_thiet_bi WHERE an_id = $1").bind(loa).fetch_one(&p).await.unwrap();
    assert_eq!(g, Some(at));

    // 2b: danh sách chờ đổi ID; người không phải admin không xác nhận được, ID giữ nguyên
    let luu_nhom = nhom::nhom_luu(&p).await.unwrap();
    assert_eq!((luu_nhom[&at].tu_khoa.join("|"), luu_nhom[&asg].tu_khoa.len()), ("loa|Âm thanh".to_string(), 0));
    let tk = |id: Uuid, ds: &[super::tinh::ThietBi]| ds.iter().find(|x| x.an_id == id).unwrap().tu_khoa_nhom.len();
    let ds_tb = du_lieu::thiet_bi(&p).await.unwrap();
    assert_eq!((tk(loa, &ds_tb), tk(den, &ds_tb), tk(micro, &ds_tb)), (2, 0, 0));
    let cho = nhom::cho_doi_ma(&p, &luu_nhom, &ds, &q).await.unwrap();
    let cap: Vec<(String, String)> = cho.iter().map(|d| (d.ma_cu.clone(), d.ma_moi.clone())).collect();
    assert_eq!(cap, [("KT-CH-LF-00001".to_string(), "KT-AT-LF-00001".to_string()), ("KT-CH-DP-00001".to_string(), "KT-AS-DP-00001".to_string())]);
    let mut tx = p.begin().await.unwrap();
    assert_eq!(nhom::xac_nhan_doi_ma(&mut tx, &fb, &ds, &[loa.to_string()]).await.unwrap_err(), nhom::CHI_ADMIN);
    drop(tx);
    assert_eq!(ma_cua(loa).await, "KT-CH-LF-00001");
    // Admin xác nhận đúng ID đã tích: Loa full đổi, Đèn par chưa tích thì giữ
    let mut tx = p.begin().await.unwrap();
    let doi = nhom::xac_nhan_doi_ma(&mut tx, &q, &ds, &[loa.to_string()]).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(doi.len(), 1);
    assert_eq!(ma_cua(loa).await, "KT-AT-LF-00001");
    assert_eq!(ma_cua(den).await, "KT-CH-DP-00001");
    // Bỏ khỏi nhóm: ID chờ về CH, vẫn cần admin xác nhận
    let mut tx = p.begin().await.unwrap();
    nhom::luu_nhom(&mut tx, &q, &ds, &dong("AT", "A", "AS", vec![], vec![den])).await.unwrap();
    tx.commit().await.unwrap();
    let cho = nhom::cho_doi_ma(&p, &nhom::nhom_luu(&p).await.unwrap(), &ds, &q).await.unwrap();
    assert!(cho.iter().any(|d| d.ma_cu == "KT-AT-LF-00001" && d.ma_moi == "KT-CH-LF-00001"));
    assert_eq!(ma_cua(loa).await, "KT-AT-LF-00001");
}
