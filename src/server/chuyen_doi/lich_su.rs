//! Lịch sử: ai đã làm gì, lúc nào, từng ô trước và sau. Admin xem mọi lần, người khác chỉ xem lần của mình
//! (người dùng chốt 23/12/2026). Lịch sử không xóa được.

use chrono::NaiveDate;
use sqlx::types::{Json, Uuid};
use sqlx::{PgPool, Postgres, QueryBuilder};

use super::tinh::Doi;
use crate::server::auth::users::AuthUser;
use crate::tool::kieu::{DoiXem, Lan, LocLichSu, MotLan, TrangLichSu, MOI_TRANG};

fn loc(q: &mut QueryBuilder<Postgres>, me: &AuthUser, l: &LocLichSu) {
    q.push(" WHERE true");
    if !me.role.is_admin() {
        q.push(" AND l.nguoi_id = ").push_bind(me.id);
    }
    for (cot, v) in [("viec", &l.viec), ("nguoi", &l.nguoi)] {
        if !v.is_empty() {
            q.push(format!(" AND l.{cot} = ")).push_bind(v.clone());
        }
    }
    if !l.bang.trim().is_empty() {
        q.push(" AND strpos(lower(array_to_string(l.bang, ' ')), lower(").push_bind(l.bang.trim().to_string()).push(")) > 0");
    }
    for (v, dau) in [(&l.tu, ">="), (&l.den, "<=")] {
        if let Ok(n) = NaiveDate::parse_from_str(v, "%Y-%m-%d") {
            q.push(format!(" AND (l.luc AT TIME ZONE 'Asia/Ho_Chi_Minh')::date {dau} ")).push_bind(n);
        }
    }
}

type Hang = (Uuid, String, String, String, Vec<String>, i32, i32, i32, i32, bool, bool, bool);

pub async fn cac_lan(pool: &PgPool, me: &AuthUser, l: &LocLichSu, gioi_han: usize) -> Result<TrangLichSu, sqlx::Error> {
    let mut q = QueryBuilder::new("SELECT count(*) FROM cd_lan l");
    loc(&mut q, me, l);
    let tong: i64 = q.build_query_scalar().fetch_one(pool).await?;
    let mut q = QueryBuilder::new(
        "SELECT l.id, to_char(l.luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), l.nguoi, l.viec, l.bang, l.them, l.sua_chinh, l.sua_phu, l.chua_duoc, l.xong, \
         EXISTS (SELECT 1 FROM cd_lan t WHERE t.tra_lai_cua = l.id), l.viec <> 'tra_lai' AND EXISTS (SELECT 1 FROM cd_nguon n WHERE n.phien_id = l.phien_id AND n.luoi <> '[]') FROM cd_lan l",
    );
    loc(&mut q, me, l);
    q.push(" ORDER BY l.luc DESC, l.id LIMIT ").push_bind(gioi_han as i64).push(" OFFSET ").push_bind((l.trang.max(1) - 1).saturating_mul(gioi_han) as i64);
    let r: Vec<Hang> = q.build_query_as().fetch_all(pool).await?;
    let mut q = QueryBuilder::new("SELECT DISTINCT l.nguoi FROM cd_lan l");
    loc(&mut q, me, &LocLichSu::default());
    q.push(" ORDER BY 1 LIMIT 200");
    Ok(TrangLichSu {
        tong: tong as usize,
        nguoi: q.build_query_scalar().fetch_all(pool).await?,
        lan: r.into_iter().map(|(id, luc, nguoi, viec, bang, them, sua_chinh, sua_phu, chua_duoc, xong, da_tra_lai, con_file)| Lan { id: id.to_string(), luc, nguoi, viec, bang, them, sua_chinh, sua_phu, chua_duoc, xong, da_tra_lai, con_file }).collect(),
    })
}

/// Lần này người này được xem không? Trả (phiên, các lựa chọn đã dùng).
pub async fn duoc_xem(pool: &PgPool, me: &AuthUser, id: &str) -> Result<Option<(Uuid, Option<Uuid>, Vec<String>)>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(None) };
    let r: Option<(Option<Uuid>, Json<Vec<String>>)> = sqlx::query_as("SELECT phien_id, cach FROM cd_lan WHERE id = $1 AND ($2 OR nguoi_id = $3)").bind(id).bind(me.role.is_admin()).bind(me.id).fetch_optional(pool).await?;
    Ok(r.map(|x| (id, x.0, x.1 .0)))
}

pub async fn mot_lan(pool: &PgPool, me: &AuthUser, id: &str, trang: usize, gioi_han: usize) -> Result<Option<MotLan>, sqlx::Error> {
    let Some((id, _, cach)) = duoc_xem(pool, me, id).await? else { return Ok(None) };
    let tong: i64 = sqlx::query_scalar("SELECT count(*) FROM cd_doi WHERE lan_id = $1").bind(id).fetch_one(pool).await?;
    let r: Vec<(String, String, String, String, String, String, String)> = sqlx::query_as("SELECT bang, ten_dong, ten_cot, truoc, sau, do_dau, ket_qua FROM cd_doi WHERE lan_id = $1 ORDER BY stt LIMIT $2 OFFSET $3")
        .bind(id)
        .bind(gioi_han as i64)
        .bind((trang.max(1) - 1).saturating_mul(gioi_han) as i64)
        .fetch_all(pool)
        .await?;
    Ok(Some(MotLan { tong: tong as usize, cach, doi: r.into_iter().map(|(bang, ten_dong, ten_cot, truoc, sau, do_dau, ket_qua)| DoiXem { bang, ten_dong, ten_cot, truoc, sau, do_dau, ket_qua }).collect() }))
}

/// Các thay đổi của một lần, để dựng lại file.
pub async fn doi_cua(pool: &PgPool, lan: Uuid) -> Result<Vec<Doi>, sqlx::Error> {
    let r: Vec<(Uuid, i32, Option<i32>, String, Option<Json<Vec<String>>>)> = sqlx::query_as("SELECT nguon_id, dong, cot, sau, ca_dong FROM cd_doi WHERE lan_id = $1 AND ket_qua IN ('Xong', 'Trong file') ORDER BY stt").bind(lan).fetch_all(pool).await?;
    Ok(r.into_iter()
        .map(|(nguon, dong, cot, sau, ca)| Doi { nguon, dong: dong as usize, cot: cot.map(|c| c as usize), sau, ca_dong: ca.map(|c| c.0).unwrap_or_default(), ten_dong: String::new(), ten_cot: String::new(), truoc: String::new(), do_dau: String::new(), khoa: vec![] })
        .collect())
}

pub const MAC_DINH: usize = MOI_TRANG;
