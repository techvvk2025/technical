//! Đọc số liệu đã đồng bộ cho Trang chủ, Tổng quan, các trang số liệu và file xuất.
//! Một ngày có ở nhiều nguồn cùng loại (ví dụ đổi file) thì lấy dòng ghi sau cùng.

use chrono::NaiveDate;
use leptos::prelude::ServerFnError;
use sqlx::PgPool;

use super::{loi_he_thong, NHOM};
use crate::api::auth::{feature_allowed, require_user};
use crate::components::ui::day::Day;
use crate::components::ui::period::{Ky, Period, PeriodQuery};
use crate::nang_luong::api::{Ngay, OSo, SoLieu, TheTrangChu, TongQuan};
use crate::nang_luong::cot::{FileNangLuong, DIEN, FILES, KINDS, NUOC_CAP, NUOC_THAI, W_CAFE};
use crate::nang_luong::logic::{bieu_do, ky_truoc, nam_truoc, o_so, TheoNgay};
use crate::server::auto_plan::today_vn;
use crate::server::databases::routing;

type Dong = (NaiveDate, String, String, Vec<Option<f64>>);

/// Các ngày của một file trong kỳ, mới nhất trước.
pub async fn dong_cua(pool: &PgPool, f: &FileNangLuong, p: Period) -> Result<Vec<Ngay>, sqlx::Error> {
    let (tu, den) = p.range();
    let rows: Vec<Dong> = sqlx::query_as(
        "SELECT DISTINCT ON (ngay) ngay, su_kien, nguoi_nhap, so FROM nang_luong_ngay \
         WHERE loai = $1 AND ngay BETWEEN $2 AND $3 ORDER BY ngay DESC, ghi_luc DESC, source_id",
    )
    .bind(f.kind)
    .bind(tu.to_naive())
    .bind(den.to_naive())
    .fetch_all(&routing::pool_or(NHOM, pool))
    .await?;
    Ok(rows.into_iter().map(|(d, su_kien, nguoi_nhap, so)| Ngay { ngay: Day::from(d).dmy(), su_kien, nguoi_nhap, so }).collect())
}

/// Số của 4 file (theo thứ tự `FILES`) trong kỳ, kỳ trước và cùng kỳ năm trước.
struct SoBonFile(Vec<Vec<(Day, Vec<Option<f64>>)>>);

impl SoBonFile {
    fn cot(&self, file: usize, cot: usize) -> TheoNgay {
        self.0[file].iter().filter_map(|(d, so)| Some((*d, so.get(cot).copied().flatten()?))).collect()
    }
}

async fn so_bon_file(pool: &PgPool, p: Period) -> Result<SoBonFile, sqlx::Error> {
    let ky = [p, ky_truoc(p), nam_truoc(p)].map(|k| k.range());
    let rows: Vec<(String, NaiveDate, Vec<Option<f64>>)> = sqlx::query_as(
        "SELECT DISTINCT ON (loai, ngay) loai, ngay, so FROM nang_luong_ngay \
         WHERE loai = ANY($1) AND (ngay BETWEEN $2 AND $3 OR ngay BETWEEN $4 AND $5 OR ngay BETWEEN $6 AND $7) \
         ORDER BY loai, ngay, ghi_luc DESC, source_id",
    )
    .bind(KINDS.map(String::from).to_vec())
    .bind(ky[0].0.to_naive())
    .bind(ky[0].1.to_naive())
    .bind(ky[1].0.to_naive())
    .bind(ky[1].1.to_naive())
    .bind(ky[2].0.to_naive())
    .bind(ky[2].1.to_naive())
    .fetch_all(&routing::pool_or(NHOM, pool))
    .await?;
    let mut out = vec![Vec::new(); FILES.len()];
    for (loai, ngay, so) in rows {
        if let Some(i) = KINDS.iter().position(|k| *k == loai) {
            out[i].push((Day::from(ngay), so));
        }
    }
    Ok(SoBonFile(out))
}

/// Đã khai nguồn loại này chưa (`None` = bất kỳ loại nào của Năng Lượng).
async fn co_nguon(pool: &PgPool, loai: Option<&str>) -> Result<bool, sqlx::Error> {
    let loai: Vec<String> = loai.map_or(KINDS.map(String::from).to_vec(), |k| vec![k.to_string()]);
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sheet_sources WHERE kind = ANY($1))").bind(loai).fetch_one(pool).await
}

pub async fn dung_tong_quan(pool: &PgPool, p: Period, today: Day) -> Result<TongQuan, sqlx::Error> {
    let (so, co_nguon) = tokio::try_join!(so_bon_file(pool, p), co_nguon(pool, None))?;
    let o = |ten: &str, don_vi: &str, file: usize, cot: usize| o_so(ten, don_vi, &so.cot(file, cot), p, today);
    let tien = |file: usize| FILES[file].tien.expect("file có cột tiền");
    // Thứ tự và tên theo bản vẽ NangLuong
    let o_so = vec![
        o("Điện · Tổng Kw", "Kw", DIEN, FILES[DIEN].tong),
        o("Điện · Tổng tiền", "đ", DIEN, tien(DIEN)),
        o("Nước thủy cục · Tổng/m3", "m³", NUOC_CAP, FILES[NUOC_CAP].tong),
        o("Nước thủy cục · Thành tiền", "đ", NUOC_CAP, tien(NUOC_CAP)),
        o("Nước thải · Tổng/m3", "m³", NUOC_THAI, FILES[NUOC_THAI].tong),
        o("Điện W Cafe · Tổng W-Cafe (Kw)", "Kw", W_CAFE, FILES[W_CAFE].tong),
    ];
    let ve = |ten: &str, file: usize| bieu_do(ten, FILES[file].don_vi, &so.cot(file, FILES[file].tong), p, today);
    let bieu_do = vec![
        ve("Điện · Tổng Kw", DIEN),
        ve("Điện W Cafe · Tổng W-Cafe", W_CAFE),
        ve("Nước thủy cục · Tổng/m3", NUOC_CAP),
        ve("Nước thải · Tổng/m3", NUOC_THAI),
    ];
    Ok(TongQuan { co_nguon, o_so, bieu_do })
}

pub async fn dung_the(pool: &PgPool, today: Day) -> Result<TheTrangChu, sqlx::Error> {
    let p = Period { ky: Ky::Month(today.month), year: today.year };
    let (so, co_nguon) = tokio::try_join!(so_bon_file(pool, p), co_nguon(pool, None))?;
    let o = |ten: &str, file: usize| -> OSo { o_so(ten, FILES[file].don_vi, &so.cot(file, FILES[file].tong), p, today) };
    Ok(TheTrangChu { co_nguon, nhan: p.label(), so: vec![o("Điện", DIEN), o("W Cafe", W_CAFE), o("Nước", NUOC_CAP)] })
}

async fn duoc_xem(feature: &str) -> Result<bool, ServerFnError> {
    // Khi dựng trang trên máy chủ, lớp chặn theo đường dẫn không chạy: tự kiểm ở đây
    feature_allowed(&require_user().await?, feature).await
}

pub async fn tong_quan(ky: Option<String>, nam: Option<i32>) -> Result<Option<TongQuan>, ServerFnError> {
    if !duoc_xem("nangluong.overview").await? {
        return Ok(None);
    }
    let today = Day::from(today_vn());
    let p = PeriodQuery::from_raw(ky.as_deref(), nam).resolve(today);
    dung_tong_quan(crate::server::db::pool(), p, today).await.map(Some).map_err(loi_he_thong)
}

pub async fn the_trang_chu() -> Result<Option<TheTrangChu>, ServerFnError> {
    if !duoc_xem("nangluong.overview").await? {
        return Ok(None);
    }
    dung_the(crate::server::db::pool(), Day::from(today_vn())).await.map(Some).map_err(loi_he_thong)
}

/// Trang số liệu của một file (vị trí trong `FILES`).
pub async fn so_lieu(file: usize, ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    let f = &FILES[file];
    if !duoc_xem(f.feature).await? {
        return Ok(None);
    }
    let pool = crate::server::db::pool();
    let p = PeriodQuery::from_raw(ky.as_deref(), nam).resolve(Day::from(today_vn()));
    let ngay = dong_cua(pool, f, p).await.map_err(loi_he_thong)?;
    let co_nguon = co_nguon(pool, Some(f.kind)).await.map_err(loi_he_thong)?;
    let (nhap, cho) = tokio::try_join!(super::nhap::nguon_nhap(pool, f), super::nhap::dang_cho(pool, f)).map_err(loi_he_thong)?;
    Ok(Some(SoLieu { co_nguon, ky: p.label(), ngay, nhap: nhap.is_some(), hom_nay: today_vn().to_string(), cho }))
}
