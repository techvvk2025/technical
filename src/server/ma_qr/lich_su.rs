//! Lịch sử mã đã tạo: các bản của mẫu, các lần quét, các lần in và tải.

use chrono::NaiveDate;
use sqlx::types::Json;
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::tool::kieu_qr::*;

/// Một loại lịch sử: phần FROM (bảng chính là `h`, mẫu là `m`).
#[derive(Clone, Copy)]
enum Bang {
    Ban,
    Quet,
    In,
}

impl Bang {
    fn from(self) -> &'static str {
        match self {
            Bang::Ban => " FROM qr_ban h JOIN qr_mau m ON m.id = h.mau_id",
            Bang::Quet => " FROM qr_quet h JOIN qr_mau m ON m.id = h.mau_id",
            Bang::In => " FROM qr_in h JOIN qr_mau m ON m.id = h.mau_id",
        }
    }
}

fn loc(q: &mut QueryBuilder<Postgres>, l: &LocQr) {
    q.push(" WHERE true");
    for (cot, v) in [("h.mau_id::text", &l.mau), ("h.nguoi", &l.nguoi)] {
        if !v.is_empty() {
            q.push(format!(" AND {cot} = ")).push_bind(v.clone());
        }
    }
    for (v, dau) in [(&l.tu, ">="), (&l.den, "<=")] {
        if let Ok(n) = NaiveDate::parse_from_str(v, "%Y-%m-%d") {
            q.push(format!(" AND (h.luc AT TIME ZONE 'Asia/Ho_Chi_Minh')::date {dau} ")).push_bind(n);
        }
    }
}

async fn trang<R, T>(pool: &PgPool, b: Bang, cot: &str, l: &LocQr, doi: fn(R) -> T) -> Result<TrangLs<T>, sqlx::Error>
where
    R: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
{
    let mut q = QueryBuilder::new(format!("SELECT count(*){}", b.from()));
    loc(&mut q, l);
    let tong = q.build_query_scalar().fetch_one(pool).await?;
    let mut q = QueryBuilder::new(format!("SELECT to_char(h.luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), h.nguoi, {cot}{}", b.from()));
    loc(&mut q, l);
    q.push(" ORDER BY h.luc DESC, h.mau_id LIMIT ").push_bind(MOI_TRANG as i64).push(" OFFSET ").push_bind((l.trang.max(1) - 1).saturating_mul(MOI_TRANG as i64));
    let r: Vec<R> = q.build_query_as().fetch_all(pool).await?;
    let mau = sqlx::query_as(&format!("SELECT DISTINCT m.id::text, m.ten{} ORDER BY 2 LIMIT 500", b.from())).fetch_all(pool).await?;
    let nguoi = sqlx::query_scalar(&format!("SELECT DISTINCT h.nguoi{} ORDER BY 1 LIMIT 200", b.from())).fetch_all(pool).await?;
    Ok(TrangLs { dong: r.into_iter().map(doi).collect(), tong, mau, nguoi })
}

type HangBan = (String, String, String, i32, String, String, String, Json<CauHinh>);

pub async fn cac_ban(pool: &PgPool, l: &LocQr) -> Result<TrangLs<BanMau>, sqlx::Error> {
    trang(pool, Bang::Ban, "h.mau_id::text, h.ban, h.ten, h.viec, h.tu_ban, h.cau_hinh", l, |(luc, nguoi, mau, ban, ten, viec, tu_ban, c): HangBan| BanMau { mau, ban, ten, viec, tu_ban, cau_hinh: c.0, nguoi, luc }).await
}

pub async fn cac_quet(pool: &PgPool, l: &LocQr) -> Result<TrangLs<LanQuet>, sqlx::Error> {
    trang(pool, Bang::Quet, "h.ma, h.ten, m.ten", l, |(luc, nguoi, ma, ten, mau): (String, String, String, String, String)| LanQuet { luc, nguoi, ma, ten, mau }).await
}

type HangIn = (String, String, String, String, String, i32, String, Vec<String>);

pub async fn cac_in(pool: &PgPool, l: &LocQr) -> Result<TrangLs<LanIn>, sqlx::Error> {
    trang(pool, Bang::In, "h.id::text, m.ten, h.viec, cardinality(h.ma), h.cai_dat, h.ma", l, |(luc, nguoi, id, mau, viec, so_ma, cai_dat, ma): HangIn| LanIn { id, luc, nguoi, mau, viec, so_ma, cai_dat, ma }).await
}
