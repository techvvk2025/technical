//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch: DROP SCHEMA public). Chạy `--test-threads=1`.
//! Dữ liệu giả, tên giả; không gọi Google.

use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{doc, dong_bo::chay_du_lieu, NHOM};
use crate::components::ui::day::Day;
use crate::components::ui::period::{Ky, Period};
use crate::nang_luong::cot::{FILES, NUOC_CAP};
use crate::server::databases::group_migrations::run_bundled_on;
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheet_sync::db::SyncError;

pub(super) async fn dung() -> Option<(PgPool, Uuid)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    run_bundled_on(&p, NHOM).await.expect("cập nhật nhóm");
    let me = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('thu', 'Thử', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
    Some((p, me))
}

pub(super) async fn nguon(p: &PgPool, kind: &str, ma: &str) -> SheetSourceRow {
    let id: Uuid = sqlx::query_scalar("INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ($1, $2, $3) RETURNING id")
        .bind(kind)
        .bind(format!("Nguồn {ma}"))
        .bind(ma.repeat(30))
        .fetch_one(p)
        .await
        .unwrap();
    crate::server::sheet_sources::get(p, id).await.unwrap().unwrap()
}

/// Sheet nước thủy cục: (ngày tháng 11/2026, chỉ số mới, tổng m3)
fn sheet(ngay: &[(u32, i64, Value)]) -> Vec<Vec<Value>> {
    let mut v = vec![["NGÀY", "CHỈ SỐ CỦ", "CHỈ SỐ MỚI", "TỔNG/M3", "ĐƠN GIÁ", "THÀNH TIỀN", "USER NHẬP"].map(|s| json!(s)).to_vec()];
    v.extend(ngay.iter().map(|(d, moi, tong)| vec![json!(format!("{d:02}/11/2026")), json!(0), json!(moi), tong.clone(), json!(15700), json!(1000), json!("ktv01")]));
    v
}

async fn dem(p: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(p).await.unwrap()
}

#[tokio::test]
async fn dong_bo_them_sua_xoa_va_doc_lai() {
    let Some((p, me)) = dung().await else { return };
    let a = nguon(&p, "energy_nuoc_cap", "a").await;
    let b = nguon(&p, "energy_nuoc_cap", "b").await;
    let so = |s: &SheetSourceRow| format!("SELECT count(*) FROM nang_luong_ngay WHERE source_id = '{}'", s.id);
    let nhat_ky = "SELECT count(*) FROM maintenance_history WHERE entity_type = 'sheet_source'";
    let v1 = sheet(&[(1, 150, json!(50)), (2, 210, json!(60.5)), (3, 260, json!(""))]);

    // xem trước: không ghi gì
    let r = chay_du_lieu(&p, me, &a, &v1, false, false, false).await.unwrap();
    assert!(r.ok && !r.committed && r.has_changes());
    assert_eq!((r.new_rows, dem(&p, &so(&a)).await, dem(&p, nhat_ky).await), (3, 0, 0));

    let r = chay_du_lieu(&p, me, &a, &v1, true, false, false).await.unwrap();
    assert!(r.committed, "{r:?}");
    assert_eq!((r.new_rows, dem(&p, &so(&a)).await, dem(&p, nhat_ky).await), (3, 3, 1));
    // cảnh báo thiếu tổng được lưu cho Chi tiết lỗi, kèm kết quả khớp cột
    let ct = crate::server::source_issues::detail(&p, a.id).await.unwrap();
    assert_eq!(ct.sync.issues.len(), 1);
    assert_eq!((ct.sync.issues[0].row_no, ct.sync.issues[0].cell.as_str()), (4, "D4"));
    assert_eq!(ct.header.map(|h| (h.matched, h.expected)), Some((6, 6)));

    // chạy lại y nguyên: không đổi, không thêm nhật ký
    let r = chay_du_lieu(&p, me, &a, &v1, true, false, true).await.unwrap();
    assert!(r.committed && !r.has_changes());
    assert_eq!((r.unchanged_rows, dem(&p, nhat_ky).await), (3, 1));

    // sửa ngày 2, bỏ ngày 3, thêm ngày 4
    let v2 = sheet(&[(1, 150, json!(50)), (2, 210, json!(61)), (4, 300, json!(40))]);
    let r = chay_du_lieu(&p, me, &a, &v2, false, false, false).await.unwrap();
    assert_eq!((r.new_rows, r.updated_rows, r.unchanged_rows, r.not_in_sheet_total), (1, 1, 1, 1));
    assert_eq!(r.changes[0].detail, "Tổng/m3: 60,5 → 61");
    assert_eq!(r.not_in_sheet, ["03/11/2026"]);
    chay_du_lieu(&p, me, &a, &v2, true, false, false).await.unwrap();
    assert_eq!(dem(&p, &so(&a)).await, 3);

    // thiếu cột: từ chối, số cũ giữ nguyên
    let mut thieu = v2.clone();
    thieu[0][3] = json!("TỔNG M³");
    let e = chay_du_lieu(&p, me, &a, &thieu, true, false, false).await.unwrap_err();
    assert!(matches!(&e, SyncError::Blocked(m) if m.starts_with("Không tìm thấy cột bắt buộc: TỔNG/M3")), "{e}");
    assert_eq!(dem(&p, &so(&a)).await, 3);

    // nguồn khác cùng loại không đụng nguồn a; ngày trùng thì lấy dòng ghi sau
    chay_du_lieu(&p, me, &b, &sheet(&[(1, 999, json!(99))]), true, false, false).await.unwrap();
    assert_eq!((dem(&p, &so(&a)).await, dem(&p, &so(&b)).await), (3, 1));
    let ky = Period { ky: Ky::Month(11), year: 2026 };
    let ngay = doc::dong_cua(&p, &FILES[NUOC_CAP], ky).await.unwrap();
    assert_eq!(ngay.iter().map(|n| n.ngay.as_str()).collect::<Vec<_>>(), ["04/11/2026", "02/11/2026", "01/11/2026"]);
    assert_eq!(ngay[2].so[1], Some(99.0));

    let tq = doc::dung_tong_quan(&p, ky, Day { year: 2026, month: 12, day: 23 }).await.unwrap();
    assert!(tq.co_nguon);
    assert_eq!((tq.o_so.len(), tq.bieu_do.len()), (6, 4));
    assert_eq!((tq.o_so[2].ten.as_str(), tq.o_so[2].gia_tri), ("Nước thủy cục · Tổng/m3", Some(200.0)));
    assert_eq!(tq.o_so[0].gia_tri, None);
    let the = doc::dung_the(&p, Day { year: 2026, month: 11, day: 30 }).await.unwrap();
    assert_eq!((the.nhan.as_str(), the.so[2].gia_tri), ("Tháng 11/2026", Some(200.0)));
}

/// Mất hơn một nửa số ngày (nhầm file, nhầm tab): phải có người xác nhận, lượt tự động dừng.
#[tokio::test]
async fn mat_nhieu_ngay_phai_xac_nhan() {
    let Some((p, me)) = dung().await else { return };
    let a = nguon(&p, "energy_nuoc_cap", "c").await;
    let du: Vec<_> = (1..=24).map(|d| (d, 100, json!(5))).collect();
    chay_du_lieu(&p, me, &a, &sheet(&du), true, false, false).await.unwrap();
    let it = sheet(&du[..5]);
    let r = chay_du_lieu(&p, me, &a, &it, true, false, true).await.unwrap();
    assert!(!r.ok && !r.committed && r.confirm_reason.contains("19/24"), "{r:?}");
    assert_eq!(dem(&p, "SELECT count(*) FROM nang_luong_ngay").await, 24);
    let r = chay_du_lieu(&p, me, &a, &it, true, true, false).await.unwrap();
    assert!(r.committed);
    assert_eq!(dem(&p, "SELECT count(*) FROM nang_luong_ngay").await, 5);
}
