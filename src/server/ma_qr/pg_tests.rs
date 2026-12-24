//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). Dữ liệu giả; không gọi Google.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{lich_su, mau, tai};
use crate::server::auth::users::{AuthUser, Role};
use crate::server::quet_qr::quet;
use crate::tool::kieu::Loai;
use crate::tool::kieu_qr::*;

const GOC: &str = "https://ky-thuat.example.com";

async fn dung() -> Option<(PgPool, AuthUser)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    let id: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan', 'quan', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
    let me = AuthUser { id, username: "quan".into(), full_name: "quan".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    sqlx::raw_sql(
        "INSERT INTO equipment_groups (name) VALUES ('Nhóm thử'); \
         INSERT INTO equipment (code, name, group_id, frequency_label) SELECT 'TB-' || i, 'Thiết bị ' || i, (SELECT id FROM equipment_groups LIMIT 1), '3 tháng' FROM generate_series(1, 3) i; \
         INSERT INTO cd_bang (id, ten, cot) VALUES ('00000000-0000-0000-0000-000000000001', 'Danh mục', '[{\"ten\":\"ID\",\"la_so\":false},{\"ten\":\"Tên\",\"la_so\":false},{\"ten\":\"Khu\",\"la_so\":false}]'); \
         INSERT INTO cd_bang_dong SELECT '00000000-0000-0000-0000-000000000001', i, jsonb_build_array('TB-' || i, 'Thiết bị ' || i, CASE WHEN i % 2 = 0 THEN 'Bếp' ELSE 'Kho' END) FROM generate_series(1, 60) i;",
    )
    .execute(&p)
    .await
    .unwrap();
    Some((p, me))
}

fn cau_hinh() -> CauHinh {
    CauHinh {
        nguon: NguonQr { loai: Loai::Db, bang: "bang:00000000-0000-0000-0000-000000000001".into(), ..Default::default() },
        cot_ma: "ID".into(),
        cot_ten: "Tên".into(),
        form: vec!["bao_sua".into(), "bao_tri".into()],
    }
}

async fn luu(p: &PgPool, me: &AuthUser, id: &str, ten: &str, c: &CauHinh, tu: &str) -> crate::tool::kieu::KetQua {
    let k = mau::kiem_mau(p, me, &[], id, ten, c, GOC).await.unwrap();
    mau::luu(p, me, id, ten, k, tu).await.unwrap()
}

#[tokio::test]
async fn mau_qr_kiem_luu_ban_khoi_phuc() {
    let Some((p, a)) = dung().await else { return };
    let n = mau::kiem_nguon(&p, &a, &[], &cau_hinh().nguon).await;
    assert!(n.ok && n.so_dong == 60 && n.goi_y == ("ID".to_string(), "Tên".to_string()), "{n:?}");

    // Chưa đạt thì không lưu
    assert!(!luu(&p, &a, "", " ", &cau_hinh(), "").await.ok, "chưa đặt tên");
    assert!(!luu(&p, &a, "", "Mẫu", &CauHinh { form: vec![], ..cau_hinh() }, "").await.ok, "chưa có form");
    assert!(!luu(&p, &a, "", "Mẫu", &CauHinh { cot_ma: "Mã lạ".into(), ..cau_hinh() }, "").await.ok);
    let r = luu(&p, &a, "", "Mẫu", &CauHinh { cot_ma: "Khu".into(), ..cau_hinh() }, "").await;
    assert!(r.message.contains("2 mã có nhiều tên khác nhau"), "{}", r.message);
    assert!(mau::cac_mau(&p).await.unwrap().is_empty());

    let r = luu(&p, &a, "", "Tem thiết bị", &cau_hinh(), "").await;
    assert!(r.ok, "{}", r.message);
    let id = r.ma;
    assert!(!luu(&p, &a, "", "tem THIẾT bị", &cau_hinh(), "").await.ok, "trùng tên");
    let m = mau::cac_mau(&p).await.unwrap().remove(0);
    assert_eq!((m.so_ma, m.ban, m.nguon.as_str(), m.form.len()), (60, 1, "Danh mục", 2));

    // Danh sách mã: lọc theo cột, theo chữ
    let l = |cot: &str, tim: &str| LocMa { mau: id.clone(), tim: tim.into(), cot: [cot.into(), String::new(), String::new()], trang: 1 };
    let t = mau::trang_ma(&p, &l("", "")).await.unwrap().unwrap();
    assert_eq!((t.tong, t.dong.len(), t.loc[0].ten.as_str(), t.loc[0].gia_tri.join(",")), (60, 50, "Khu", "Bếp,Kho".to_string()));
    assert_eq!(mau::trang_ma(&p, &l("Bếp", "tb-1")).await.unwrap().unwrap().tong, 5);
    assert_eq!(mau::trang_ma(&p, &l("", "tb-60")).await.unwrap().unwrap().loc[0].gia_tri, ["Bếp"], "ô lọc chỉ còn giá trị có trong kết quả");
    assert_eq!(mau::het_ma(&p, &l("Kho", "")).await.unwrap().len(), 30);

    // Sửa, xóa, khôi phục: mỗi lần một bản
    assert!(luu(&p, &a, &id, "Tem mới", &CauHinh { form: vec!["bao_sua".into()], ..cau_hinh() }, "").await.ok);
    assert!(mau::xoa(&p, &a, &id).await.unwrap().ok);
    assert!(!mau::xoa(&p, &a, &id).await.unwrap().ok);
    assert!(mau::trang_ma(&p, &l("", "")).await.unwrap().is_none());
    let cu = mau::mot(&p, &id, Some(1)).await.unwrap().unwrap();
    assert!(cu.da_xoa && cu.ten == "Tem thiết bị" && cu.cau_hinh.form.len() == 2);
    assert!(luu(&p, &a, &id, &cu.ten, &cu.cau_hinh, "bản 1").await.ok);
    let sao = luu(&p, &a, "", "Tem thiết bị (bản sao)", &cu.cau_hinh, "Tem thiết bị, bản 1").await;
    assert!(sao.ok && sao.ma != id);
    let ls = lich_su::cac_ban(&p, &LocQr { mau: id.clone(), ..Default::default() }).await.unwrap();
    assert_eq!(ls.dong.iter().map(|b| (b.ban, b.viec.as_str())).collect::<Vec<_>>(), [(4, "khoi_phuc"), (3, "xoa"), (2, "sua"), (1, "tao")]);
    assert_eq!((ls.mau.len(), ls.nguoi.len()), (2, 1));

    // Đọc lại nguồn
    sqlx::raw_sql("DELETE FROM cd_bang_dong WHERE stt > 58; INSERT INTO cd_bang_dong VALUES ('00000000-0000-0000-0000-000000000001', 61, '[\"TB-61\",\"Mới\",\"Kho\"]')").execute(&p).await.unwrap();
    let r = mau::doc_lai(&p, &a, &[], &id, GOC).await.unwrap();
    assert!(r.ok && r.message.contains("59 mã, thêm 1, bớt 2"), "{}", r.message);
}

#[tokio::test]
async fn quet_va_xem_truoc_khi_in() {
    let Some((p, a)) = dung().await else { return };
    let id = luu(&p, &a, "", "Tem", &cau_hinh(), "").await.ma;
    let ngan: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();

    // Admin đang xem thử như người này: vẫn mở được, không ghi lịch sử quét
    let xem = AuthUser { xem_thu: true, ..a.clone() };
    assert!(quet(&p, &xem, &ngan, "TB-2", &["bao_sua"]).await.unwrap().loi.is_empty());
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM qr_quet").fetch_one(&p).await.unwrap(), 0);
    let q = quet(&p, &a, &ngan, "TB-2", &["bao_sua", "bao_tri"]).await.unwrap();
    assert_eq!((q.loi.as_str(), q.ten.as_str(), q.form.len()), ("", "Thiết bị 2", 2));
    assert!(q.form[0].1.starts_with("/sua-chua?bao-hong=") && q.form[1].1 == "/maintenance/history?them=TB-2");
    // Mở lại trong 1 phút: không ghi thêm. Không có quyền thì không thấy form
    assert_eq!(quet(&p, &a, &ngan, "TB-2", &["bao_tri"]).await.unwrap().form.len(), 1);
    assert!(quet(&p, &a, &ngan, "TB-2", &[]).await.unwrap().form.is_empty());
    let q = quet(&p, &a, &ngan, "TB-50", &["bao_sua"]).await.unwrap();
    assert!(q.loi.contains("Danh sách thiết bị") && q.form.is_empty());
    assert!(!quet(&p, &a, &ngan, "TB-999", &["bao_sua"]).await.unwrap().loi.is_empty());
    assert!(!quet(&p, &a, "XXXXXX", "TB-2", &["bao_sua"]).await.unwrap().loi.is_empty());
    let ls = lich_su::cac_quet(&p, &LocQr::default()).await.unwrap();
    assert_eq!(ls.dong.iter().map(|d| d.ma.as_str()).collect::<Vec<_>>(), ["TB-50", "TB-2"]);

    let y = |ma: &[&str], cach| YeuCauIn { mau: id.clone(), ma: ma.iter().map(|s| s.to_string()).collect(), cach, tem: CaiTem::default() };
    let x = tai::xem(&p, &y(&["TB-1", "TB-2", "MẤT"], Cach::In), GOC).await.unwrap();
    assert_eq!((x.chan.as_str(), x.dat, x.hong.len(), x.so_trang, x.canh_bao.len()), ("", 2, 0, 1, 1), "{x:?}");
    let x = tai::xem(&p, &y(&["TB-1"], Cach::Anh), GOC).await.unwrap();
    assert!(x.dat == 1 && x.trang.starts_with("<svg"));
    assert!(!tai::xem(&p, &y(&[], Cach::In), GOC).await.unwrap().chan.is_empty());
    let mut r = y(&["TB-1"], Cach::In);
    r.tem.cot = 9;
    assert!(tai::xem(&p, &r, GOC).await.unwrap().chan.contains("không vừa"));
    assert_eq!(lich_su::cac_in(&p, &LocQr::default()).await.unwrap().tong, 0, "xem trước không tính là in");

    // Ô Mã QR ở Chi tiết thiết bị: không phân biệt hoa thường, không ghi lịch sử; mẫu đã xóa thì hết
    let qr = |ma: &'static str| super::thiet_bi::cua(&p, ma, GOC);
    let q = qr("tb-2").await.unwrap().unwrap();
    assert!(q.ma == "TB-2" && q.mau == "Tem" && q.mau_id == id && q.svg.starts_with("<svg"));
    assert!(qr("TB-999").await.unwrap().is_none());
    assert_eq!((lich_su::cac_in(&p, &LocQr::default()).await.unwrap().tong, lich_su::cac_quet(&p, &LocQr::default()).await.unwrap().tong), (0, 2));

    mau::xoa(&p, &a, &id).await.unwrap();
    assert!(qr("TB-2").await.unwrap().is_none());
    assert!(quet(&p, &a, &ngan, "TB-2", &["bao_sua"]).await.unwrap().loi.contains("đã bị xóa"));
}
