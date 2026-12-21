//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch: DROP SCHEMA public). Chạy `--test-threads=1`.
//! Dữ liệu giả, tên giả.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::du_lieu;
use super::quyen::{self, Quyen};
use crate::event_visual::api::ccdc::{SanhCcdc, ThietBiCcdc, TieuChuanCcdc};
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
    ThietBiCcdc { id: String::new(), ten: ten.into(), bo_phan: bp.into(), co_trong_kho: kho, cong_du_phong: false, hien: true, tu_tinh: false, sua_duoc: true }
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
    let au = |id: Uuid, role: Role, dept: Option<Uuid>| AuthUser { id, username: "thu".into(), full_name: "Tên Người Dùng Thử Dài".into(), role, must_change_password: false, department_id: dept };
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
