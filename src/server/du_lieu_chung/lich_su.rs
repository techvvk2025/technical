//! Lịch sử: mỗi lần đồng bộ có thay đổi là một dòng `dlc_lan`; nội dung cũ của mục nằm ở `dlc_cu` (đồng bộ ghi, ở
//! `dong_bo`). Nội dung sau một thay đổi = bản cũ kế tiếp của mục đó, hoặc mục hiện tại.

use std::collections::{HashMap, HashSet};

use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::danh_sach::{self, Hang};
use super::dong_bo::{doi_gi, doi_tuong, O};
use super::NHOM;
use crate::api::du_lieu_chung::{BanCu, Lan, LocLan, MucLichSu, ThayDoi, TrangLan, MOI_TRANG};
use crate::server::databases::routing;

/// Số mục tối đa hiện khi bấm "Xem" một lần, và số bản cũ tối đa của một mục.
pub const XEM_TOI_DA: i64 = 100;
const LUC: &str = "AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'";

#[derive(Clone, Copy, Default)]
pub struct So {
    pub them: i64,
    pub sua: i64,
    pub ngung: i64,
    pub loi: i64,
}

pub async fn ten_nguoi(pool: &PgPool, id: Uuid) -> Result<String, sqlx::Error> {
    Ok(sqlx::query_scalar("SELECT full_name FROM users WHERE id = $1").bind(id).fetch_optional(pool).await?.unwrap_or_default())
}

#[allow(clippy::too_many_arguments)]
pub async fn mo_lan(tx: &mut PgConnection, ds: Uuid, source: Uuid, nguon: &str, nguoi: &str, tu_dong: bool, ghi_chu: &str, so: So) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO dlc_lan (danh_sach_id, source_id, nguon, nguoi, tu_dong, ghi_chu, them, sua, ngung, loi) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
    )
    .bind(ds)
    .bind(source)
    .bind(nguon)
    .bind(nguoi)
    .bind(tu_dong)
    .bind(ghi_chu)
    .bind(so.them as i32)
    .bind(so.sua as i32)
    .bind(so.ngung as i32)
    .bind(so.loi as i32)
    .fetch_one(tx)
    .await
}

type LanDb = (Uuid, String, Uuid, Uuid, String, String, String, i32, i32, i32, i32);

pub async fn cac_lan(pool: &PgPool, l: &LocLan) -> Result<TrangLan, sqlx::Error> {
    let data = routing::pool_or(NHOM, pool);
    let ds = Uuid::parse_str(&l.ds).ok();
    let ngay = l.ngay.clamp(1, 3650);
    const LOC: &str = "FROM dlc_lan WHERE ($1::uuid IS NULL OR danh_sach_id = $1) AND luc > now() - make_interval(days => $2)";
    let tong = sqlx::query_scalar(&format!("SELECT count(*) {LOC}")).bind(ds).bind(ngay).fetch_one(&data).await?;
    let hang: Vec<LanDb> = sqlx::query_as(&format!(
        "SELECT id, to_char(luc {LUC}), danh_sach_id, source_id, nguon, CASE WHEN tu_dong THEN 'Tự động' ELSE nguoi END, ghi_chu, them, sua, ngung, loi \
         {LOC} ORDER BY luc DESC, id LIMIT $3 OFFSET $4"
    ))
    .bind(ds)
    .bind(ngay)
    .bind(MOI_TRANG)
    .bind((l.trang.max(1) - 1).saturating_mul(MOI_TRANG))
    .fetch_all(&data)
    .await?;
    let hai_chieu: HashSet<Uuid> = sqlx::query_scalar("SELECT source_id FROM dlc_nguon WHERE hai_chieu").fetch_all(pool).await?.into_iter().collect();
    let ten: HashMap<Uuid, String> = sqlx::query_as::<_, (Uuid, String)>("SELECT id, ten FROM dlc_danh_sach").fetch_all(pool).await?.into_iter().collect();
    let lan = hang
        .into_iter()
        .map(|(id, luc, ds, src, nguon, nguoi, ghi_chu, them, sua, ngung, loi)| Lan {
            hai_chieu: hai_chieu.contains(&src),
            id: id.to_string(),
            luc,
            danh_sach: ten.get(&ds).cloned().unwrap_or_default(),
            nguon,
            nguoi,
            ghi_chu,
            them,
            sua,
            ngung,
            loi,
        })
        .collect();
    Ok(TrangLan { lan, tong })
}

/// (nội dung cũ, đang ngừng lúc đó, nội dung sau, ngừng sau đó) → chữ.
fn cau(h: &Hang, cu: &O, cu_ngung: bool, moi: &O, moi_ngung: bool) -> String {
    let mut v = Vec::new();
    if moi_ngung && !cu_ngung {
        v.push("Ngừng".to_string());
    }
    let d = doi_gi(&h.cot(), cu, moi, cu_ngung && !moi_ngung).1;
    if !d.is_empty() {
        v.push(d);
    }
    if v.is_empty() { "Đổi cột đã bỏ khỏi danh sách".into() } else { v.join("; ") }
}

/// Nội dung và tình trạng ngay SAU dòng `c` của `dlc_cu`; `m` = mục hiện tại.
fn sau() -> String {
    format!(
        "LEFT JOIN LATERAL (SELECT k.cu, k.ngung FROM dlc_cu k WHERE k.muc_id = c.muc_id AND k.luc > c.luc ORDER BY k.luc LIMIT 1) s ON true \
         CROSS JOIN LATERAL (SELECT COALESCE(s.cu, {}) AS cu, COALESCE(s.ngung, m.ngung) AS ngung) n",
        doi_tuong("m")
    )
}

pub async fn mot_lan(pool: &PgPool, id: &str) -> Result<Vec<ThayDoi>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(Vec::new()) };
    let data = routing::pool_or(NHOM, pool);
    let Some(ds) = sqlx::query_scalar::<_, Uuid>("SELECT danh_sach_id FROM dlc_lan WHERE id = $1").bind(id).fetch_optional(&data).await? else {
        return Ok(Vec::new());
    };
    let Some(h) = danh_sach::mot(pool, ds).await? else { return Ok(Vec::new()) };
    let doi: Vec<(String, String, O, bool, O, bool)> = sqlx::query_as(&format!(
        "SELECT m.ma, m.ten, c.cu, c.ngung, n.cu, n.ngung FROM dlc_cu c JOIN dlc_muc m ON m.id = c.muc_id {} WHERE c.lan_id = $1 ORDER BY m.ma LIMIT $2",
        sau()
    ))
    .bind(id)
    .bind(XEM_TOI_DA)
    .fetch_all(&data)
    .await?;
    let mut v: Vec<ThayDoi> = doi.into_iter().map(|(ma, ten, a, an, b, bn)| ThayDoi { ma, ten, doi: cau(&h, &a, an, &b, bn) }).collect();
    let con = XEM_TOI_DA - v.len() as i64;
    if con > 0 {
        let moi: Vec<(String, String)> = sqlx::query_as("SELECT ma, ten FROM dlc_muc WHERE lan_tao = $1 ORDER BY ma LIMIT $2").bind(id).bind(con).fetch_all(&data).await?;
        v.extend(moi.into_iter().map(|(ma, ten)| ThayDoi { ma, ten, doi: "Tạo mục".into() }));
    }
    Ok(v)
}

/// Nội dung và tình trạng của mục ngay sau lần thay đổi lúc `luc`; `luc` rỗng = lúc tạo mục.
pub async fn ban(pool: &PgPool, id: Uuid, luc: &str) -> Result<Option<(O, bool)>, sqlx::Error> {
    let data = routing::pool_or(NHOM, pool);
    if luc.is_empty() {
        return sqlx::query_as(&format!(
            "SELECT COALESCE(c.cu, {}), COALESCE(c.ngung, m.ngung) FROM dlc_muc m \
             LEFT JOIN LATERAL (SELECT cu, ngung FROM dlc_cu WHERE muc_id = m.id ORDER BY luc LIMIT 1) c ON true WHERE m.id = $1",
            doi_tuong("m")
        ))
        .bind(id)
        .fetch_optional(&data)
        .await;
    }
    sqlx::query_as(&format!("SELECT n.cu, n.ngung FROM dlc_cu c JOIN dlc_muc m ON m.id = c.muc_id {} WHERE c.muc_id = $1 AND c.luc::text = $2", sau()))
        .bind(id)
        .bind(luc)
        .fetch_optional(&data)
        .await
}

pub async fn mot_muc(pool: &PgPool, ds: &str, ma: &str) -> Result<Vec<MucLichSu>, sqlx::Error> {
    let Ok(ds) = Uuid::parse_str(ds) else { return Ok(Vec::new()) };
    let Some(h) = danh_sach::mot(pool, ds).await? else { return Ok(Vec::new()) };
    let ten_nguon: HashMap<String, (String, bool)> = danh_sach::nguon_tom(pool, Some(ds)).await?.into_iter().map(|(_, n)| (n.id, (n.ten, n.hai_chieu))).collect();
    let data = routing::pool_or(NHOM, pool);
    let muc: Vec<(Uuid, String, String, Uuid, String, Option<String>, Option<String>)> = sqlx::query_as(&format!(
        "SELECT m.id, m.ma, m.ten, m.source_id, to_char(m.tao_luc {LUC}), l.nguon, NULLIF(l.ghi_chu, '') || ' · ' || l.nguon || ' · ' || l.nguoi FROM dlc_muc m LEFT JOIN dlc_lan l ON l.id = m.lan_tao \
         WHERE m.danh_sach_id = $1 AND m.ma = $2 ORDER BY m.tao_luc LIMIT 20"
    ))
    .bind(ds)
    .bind(ma.trim())
    .fetch_all(&data)
    .await?;
    let mut kq = Vec::new();
    for (id, ma, ten, src, tao, nguon_tao, tao_trong_app) in muc {
        let co = ten_nguon.get(&src.to_string()).cloned();
        let hai_chieu = co.as_ref().is_some_and(|c| c.1);
        let nguon = co.map(|c| c.0).or_else(|| nguon_tao.clone()).unwrap_or_else(|| "Nguồn đã gỡ".into());
        let hang: Vec<(String, String, String, String, String, bool, O, bool, O, bool)> = sqlx::query_as(&format!(
            "SELECT c.luc::text, to_char(c.luc {LUC}), l.nguon, l.nguoi, l.ghi_chu, l.tu_dong, c.cu, c.ngung, n.cu, n.ngung \
             FROM dlc_cu c JOIN dlc_muc m ON m.id = c.muc_id JOIN dlc_lan l ON l.id = c.lan_id {} WHERE c.muc_id = $1 ORDER BY c.luc DESC LIMIT $2",
            sau()
        ))
        .bind(id)
        .bind(XEM_TOI_DA)
        .fetch_all(&data)
        .await?;
        let mut ban: Vec<BanCu> = hang
            .into_iter()
            .map(|(moc, luc, nguon, nguoi, ghi_chu, tu_dong, a, an, b, bn)| {
                let viec = if ghi_chu.is_empty() { "Đồng bộ".to_string() } else { ghi_chu };
                let ai = if tu_dong { "tự động".to_string() } else { nguoi };
                BanCu { luc, boi: format!("{viec} · {nguon} · {ai}"), doi: cau(&h, &a, an, &b, bn), hien_tai: false, khoa: if bn { String::new() } else { format!("{id}|{moc}") } }
            })
            .collect();
        ban.push(BanCu { luc: tao, boi: tao_trong_app.unwrap_or_else(|| format!("Đồng bộ · {}", nguon_tao.unwrap_or_else(|| nguon.clone()))), doi: "Tạo mục".into(), hien_tai: false, khoa: format!("{id}|") });
        (ban[0].hien_tai, ban[0].khoa) = (true, String::new());
        kq.push(MucLichSu { ma, ten, nguon, hai_chieu, ban });
    }
    Ok(kq)
}
