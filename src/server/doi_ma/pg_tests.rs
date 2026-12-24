//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). Phần ghi Google Sheet: `tests/ghi_sheet_pg.rs`.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{chay, soan};
use crate::server::auth::users::{AuthUser, Role};
use crate::server::chuyen_doi::tinh::Nguon;
use crate::server::ma_thiet_bi::{self, BangMa};
use crate::server::quet_qr::quet;
use crate::tool::kieu::Loai;
use crate::tool::kieu_doi_ma::*;

async fn hai(p: &PgPool, sql: &str) -> Vec<(String, String)> {
    sqlx::query_as(sql).fetch_all(p).await.unwrap()
}

fn cap(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|x| (x.0.to_string(), x.1.to_string())).collect()
}

const TB: &str = "SELECT code, name FROM equipment ORDER BY name";

async fn doi(p: &PgPool, me: &AuthUser) -> String {
    let x = chay::xem(p, me.id).await.unwrap();
    let k = chay::chay(p, me, &x.dau).await.unwrap();
    assert!(k.ok, "{}", k.message);
    k.ma
}

#[tokio::test]
async fn doi_id_roi_tra_lai() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    let id: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan', 'quan', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
    let me = AuthUser { id, username: "quan".into(), full_name: "quan".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    sqlx::raw_sql(
        "INSERT INTO equipment_groups (name) VALUES ('Điện');
         INSERT INTO equipment (code, name, group_id, type_label, frequency_label) SELECT m, t, id, 'X', 'Chưa đặt' FROM equipment_groups, (VALUES ('A1', 'Bơm số 1'), ('A2', 'Bơm số 2'), ('A3', 'Máy phát điện')) v(m, t);
         INSERT INTO anh_thiet_bi (ma, du_lieu) VALUES ('A1', '\\x00');
         INSERT INTO qr_mau (id, ma_ngan, ten, cau_hinh, nguoi) VALUES (gen_random_uuid(), 'abc', 'Tem', '{\"form\": [\"thiet_bi\"]}', 'quan');
         INSERT INTO qr_ma (mau_id, ma, ten, stt) SELECT id, 'A1', 'Bơm số 1', 1 FROM qr_mau;",
    )
    .execute(&p)
    .await
    .unwrap();

    // Gợi ý: chỉ điền ô còn trống, giữ dòng đã gõ tay
    let l = LocDoi { trang: 1, ..Default::default() };
    let t = soan::trang(&p, me.id, &l).await.unwrap();
    let ma_id = |ma: &str| t.dong.iter().find(|d| d.ma == ma).unwrap().id.clone();
    soan::sua(&p, me.id, &ma_id("A3"), "x-9", "").await.unwrap();
    soan::goi_y(&p, me.id, &l).await.unwrap();
    let t = soan::trang(&p, me.id, &l).await.unwrap();
    assert_eq!(t.dong.iter().map(|d| d.ma_moi.as_str()).collect::<Vec<_>>(), ["KT-DI-BOM-00001", "KT-DI-BOM-00002", "X-9"]);
    assert_eq!((t.so_doi, t.so_loi, t.so_nhac, t.tat_ca), (3, 0, 0, 3));

    // 3a: hai ID cũ về một ID mới thì chặn
    soan::sua(&p, me.id, &ma_id("A2"), "KT-DI-BOM-00001", "").await.unwrap();
    let t = soan::trang(&p, me.id, &LocDoi { xem: "loi".into(), ..l.clone() }).await.unwrap();
    assert_eq!((t.tong, t.dong[0].loi.as_str()), (2, "Trùng ID mới với A2"));
    let x = chay::xem(&p, me.id).await.unwrap();
    assert!(!x.chan.is_empty() && !chay::chay(&p, &me, &x.dau).await.unwrap().ok);
    assert_eq!(hai(&p, TB).await, cap(&[("A1", "Bơm số 1"), ("A2", "Bơm số 2"), ("A3", "Máy phát điện")]));

    // Bảng từ Excel: dòng tiêu đề không nằm đầu, ID lạ và ID lặp thì báo dòng
    let r = [["Danh sách", "", ""], ["ID cũ", "Tên mới", "ID MỚI"], ["a2", "", ""], ["A1", "Bơm tầng 1", "B1"], ["Z9", "", "B2"], ["A1", "", "B3"]];
    let n = Nguon { id: Uuid::nil(), loai: Loai::Excel, ten: "x".into(), dia_chi: serde_json::json!({}), tieu_de: 0, luoi: r.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect() };
    soan::bo_het(&p, me.id).await.unwrap();
    let k = soan::nhan(&p, me.id, &n).await.unwrap();
    assert_eq!((k.ok, k.message.as_str()), (true, "Đã nhận 1 thiết bị. Bỏ qua 2 dòng: dòng 5: không có thiết bị Z9; dòng 6: A1 đã có ở dòng 4."));

    // Bảng đổi sau khi xem thì phải xem lại
    let x = chay::xem(&p, me.id).await.unwrap();
    assert_eq!((x.so_ma, x.so_ten, x.anh, x.qr), (1, 1, 1, 1));
    soan::sua(&p, me.id, &ma_id("A2"), "B2", "").await.unwrap();
    assert!(!chay::chay(&p, &me, &x.dau).await.unwrap().ok);
    let lan = doi(&p, &me).await;
    assert_eq!(hai(&p, TB).await, cap(&[("B2", "Bơm số 2"), ("B1", "Bơm tầng 1"), ("A3", "Máy phát điện")]));
    assert_eq!(hai(&p, "SELECT ma, ten FROM qr_ma").await, cap(&[("B1", "Bơm tầng 1")]).to_vec());
    assert_eq!(hai(&p, "SELECT ma, '' FROM anh_thiet_bi").await, cap(&[("B1", "")]));
    assert_eq!(soan::trang(&p, me.id, &l).await.unwrap().so_doi, 0, "đổi xong thì bảng soạn trống");
    assert_eq!(hai(&p, "SELECT summary, after_data->>'code' FROM maintenance_history WHERE entity_type = 'equipment' ORDER BY 1").await[0], ("Đổi ID thiết bị A1 → B1, tên: Bơm số 1 → Bơm tầng 1".to_string(), "B1".to_string()));

    // Tem in trước khi đổi (ghi A1) và tem mới đều ra thiết bị
    let mau: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();
    for ma in ["A1", "a1", "B1"] {
        let q = quet(&p, &me, &mau, ma, &[]).await.unwrap();
        assert_eq!((q.loi.as_str(), q.ma.as_str()), ("", "B1"), "{ma}");
    }
    assert_ne!(quet(&p, &me, &mau, "A9", &[]).await.unwrap().loi, "");

    // ID cũ không cho thiết bị khác dùng; chính thiết bị đó thì được
    soan::sua(&p, me.id, &ma_id("A3"), "A1", "").await.unwrap();
    assert_eq!(soan::trang(&p, me.id, &LocDoi { xem: "loi".into(), ..l.clone() }).await.unwrap().dong[0].loi, "ID này là ID cũ của B1");
    soan::bo_het(&p, me.id).await.unwrap();

    // Đổi lần hai: mọi ID cũ đều về ID đang dùng, ID gốc giữ nguyên
    soan::sua(&p, me.id, &ma_id("A2"), "C2", "").await.unwrap();
    doi(&p, &me).await;
    let b = BangMa::doc(&p).await.unwrap();
    assert_eq!((b.nay("a2"), b.nay("B2"), b.goc("C2"), b.nay("A3")), ("C2".into(), "C2".into(), "A2", "A3".into()));

    // Trả lại lần đầu: A1 về như cũ, A2 đã đổi tiếp nên giữ nguyên
    let k = chay::tra_lai(&p, &me, &lan).await.unwrap();
    assert_eq!((k.ok, k.canh_bao, k.message.as_str()), (true, true, "Đã trả lại 1 thiết bị. Giữ nguyên 1 thiết bị đã đổi tiếp hoặc đã ẩn: B2."));
    assert_eq!(hai(&p, TB).await, cap(&[("A1", "Bơm số 1"), ("C2", "Bơm số 2"), ("A3", "Máy phát điện")]));
    assert_eq!(quet(&p, &me, &mau, "B1", &[]).await.unwrap().ma, "A1", "tem in lúc còn B1 vẫn quét được");
    assert!(!chay::tra_lai(&p, &me, &lan).await.unwrap().ok, "không trả lại hai lần");
    let (tong, v) = chay::cac_lan(&p, 1).await.unwrap();
    assert_eq!((tong, v[0].tra_lai, v[2].da_tra_lai, v[2].so_ma, v[2].so_ten), (3, true, true, 2, 1));

    // Máy chủ dừng giữa chừng: chặn đổi mới, làm tiếp thì đủ
    sqlx::raw_sql(
        "INSERT INTO doi_ma_lan (id, nguoi) VALUES ('11111111-1111-1111-1111-111111111111', 'quan');
         INSERT INTO doi_ma_dong SELECT '11111111-1111-1111-1111-111111111111', 1, id, 'A3', 'D3', name, name FROM equipment WHERE code = 'A3';
         INSERT INTO ma_thiet_bi SELECT m, id, 'D3', 'A3' FROM equipment, (VALUES ('A3'), ('D3')) v(m) WHERE code = 'A3';",
    )
    .execute(&p)
    .await
    .unwrap();
    assert!(ma_thiet_bi::dang_do(&p).await.unwrap());
    soan::sua(&p, me.id, &ma_id("A1"), "E1", "").await.unwrap();
    let x = chay::xem(&p, me.id).await.unwrap();
    assert_eq!(chay::chay(&p, &me, &x.dau).await.unwrap().message, ma_thiet_bi::DANG_DOI);
    for _ in 0..2 {
        assert!(chay::lam_tiep(&p, &me).await.unwrap().ok);
    }
    assert_eq!(hai(&p, TB).await[2].0, "D3");
    assert!(!ma_thiet_bi::dang_do(&p).await.unwrap());
}
