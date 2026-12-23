//! "So sánh nguồn": so các mục đang dùng của hai nguồn trong cùng danh sách theo ID Hạng mục.

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::danh_sach;
use super::dong_bo::{hien, O};
use super::NHOM;
use crate::api::du_lieu_chung::{Cot, DongSo, KieuSo, LocSoSanh, SoSanh};
use crate::server::databases::routing;

/// Nội dung theo các cột đang dùng của danh sách (cột đã bỏ không tính là khác nhau).
fn noi_dung(cot: &[Cot], b: &str) -> String {
    let v: Vec<String> = cot
        .iter()
        .filter(|c| c.key != "ma")
        // Khóa cột riêng do máy chủ đặt (`c1`, `c2`…)
        .map(|c| if c.goc { format!("'{0}', {b}.{0}::text", c.key) } else { format!("'{0}', {b}.them->>'{0}'", c.key) })
        .collect();
    format!("jsonb_build_object({})", v.join(", "))
}

pub async fn trang(pool: &PgPool, l: &LocSoSanh, moi_trang: i64) -> Result<Option<SoSanh>, sqlx::Error> {
    let (Ok(ds), Ok(a), Ok(b)) = (Uuid::parse_str(&l.ds), Uuid::parse_str(&l.a), Uuid::parse_str(&l.b)) else { return Ok(None) };
    let Some(h) = danh_sach::mot(pool, ds).await? else { return Ok(None) };
    let nguon = danh_sach::nguon(pool, Some(ds)).await?;
    let ten = |id: Uuid| nguon.iter().find(|n| n.1 == id).map(|n| n.2.clone());
    let (Some(ten_a), Some(ten_b)) = (ten(a), ten(b)) else { return Ok(None) };
    let data = routing::pool_or(NHOM, pool);
    let cot = h.cot();
    // `OFFSET 0`: điều kiện lọc không được đẩy vào trong, phép ghép luôn là FULL JOIN (chỉ ghép băm hoặc trộn). Nếu không,
    // nguồn vừa đồng bộ (chưa có thống kê) bị ghép lồng từng dòng: 50.000 dòng chạy quá 8 phút.
    let ghep = format!(
        "FROM (SELECT COALESCE(a.ma, b.ma) AS ma, COALESCE(a.ten, b.ten) AS ten, a.o AS oa, b.o AS ob FROM (SELECT ma, ten, {} AS o FROM dlc_muc x WHERE source_id = $1 AND NOT ngung) a \
         FULL JOIN (SELECT ma, ten, {} AS o FROM dlc_muc x WHERE source_id = $2 AND NOT ngung) b ON b.ma = a.ma OFFSET 0) g",
        noi_dung(&cot, "x"),
        noi_dung(&cot, "x")
    );
    let dk = |k: KieuSo| match k {
        KieuSo::Khac => "oa <> ob",
        KieuSo::ChiA => "ob IS NULL",
        KieuSo::ChiB => "oa IS NULL",
        KieuSo::Giong => "oa = ob",
    };
    let dem: (i64, i64, i64, i64) = sqlx::query_as(&format!("SELECT {} {ghep}", KieuSo::ALL.map(|k| format!("count(*) FILTER (WHERE {})", dk(k))).join(", ")))
        .bind(a)
        .bind(b)
        .fetch_one(&data)
        .await?;
    let hang: Vec<(String, String, Option<O>, Option<O>)> = sqlx::query_as(&format!(
        "SELECT ma, ten, oa, ob {ghep} WHERE {} ORDER BY 1 LIMIT $3 OFFSET $4",
        dk(l.kieu)
    ))
    .bind(a)
    .bind(b)
    .bind(moi_trang)
    .bind((l.trang.max(1) - 1).saturating_mul(moi_trang))
    .fetch_all(&data)
    .await?;
    let mut dong = Vec::new();
    for (ma, ten, oa, ob) in hang {
        match (l.kieu, oa, ob) {
            (KieuSo::Khac, Some(oa), Some(ob)) => {
                for c in cot.iter().filter(|c| c.key != "ma") {
                    let o = |x: &O| x.0.get(&c.key).cloned().flatten();
                    let (x, y) = (o(&oa), o(&ob));
                    if x != y {
                        let h = |v: Option<String>| v.map(|v| hien(c.kieu, &v)).unwrap_or_default();
                        dong.push(DongSo { ma: ma.clone(), cot: c.ten.clone(), a: h(x), b: h(y) });
                    }
                }
            }
            _ => dong.push(DongSo { ma, cot: String::new(), a: ten, b: String::new() }),
        }
    }
    Ok(Some(SoSanh { ten_ds: h.ten, ten_a, ten_b, dem: [dem.0, dem.1, dem.2, dem.3], dong }))
}
