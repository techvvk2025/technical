//! Form Thêm ngày / Sửa số liệu: kiểm rồi đưa vào hàng chờ ghi Sheet. Số trong app chỉ đổi sau khi Sheet đã đổi.

use chrono::{Datelike, NaiveDate};
use leptos::prelude::ServerFnError;
use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::doc_sheet::{doc_so, O};
use super::ghi::{hien, mo_ta, Nhap};
use super::{loi_he_thong, NHOM};
use crate::api::auth::{feature_allowed, require_user};
use crate::api::equipment::MutationResult;
use crate::nang_luong::api::{DongCho, NgayTruoc, NhapNgay};
use crate::nang_luong::cot::{FileNangLuong, FILES};
use crate::server::auto_plan::today_vn;
use crate::server::databases::routing;
use crate::server::ghi_sheet::ghi::{ngay_hien, nhat_ky};
use crate::server::ghi_sheet::hang_cho::{self, Viec, ViecMoi};
use crate::server::ghi_sheet::ghi_nen;
use crate::server::import::text::clean;

fn file(slug: &str) -> Result<&'static FileNangLuong, ServerFnError> {
    FILES.iter().find(|f| f.slug == slug).ok_or_else(|| ServerFnError::new("Trang không hợp lệ."))
}

/// Nguồn sẽ ghi vào: phải có đúng một nguồn loại này đang bật.
pub async fn nguon_nhap(pool: &PgPool, f: &FileNangLuong) -> Result<Option<Uuid>, sqlx::Error> {
    Ok(match hang_cho::nguon_bat(pool, f.kind).await?.as_slice() {
        [s] => Some(s.id),
        _ => None,
    })
}

pub async fn dang_cho(pool: &PgPool, f: &FileNangLuong) -> Result<Vec<DongCho>, sqlx::Error> {
    type Dong = (Uuid, String, String, String, String, String, String, String);
    let ds: Vec<Dong> = sqlx::query_as(
        "SELECT id, viec, ma, khoa, cu, moi, trang_thai, loi FROM sheet_cho_ghi \
         WHERE kind = $1 AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT') ORDER BY ma DESC, khoa",
    )
    .bind(f.kind)
    .fetch_all(pool)
    .await?;
    let o = f.o_nhap();
    Ok(ds
        .into_iter()
        .map(|(id, viec, ma, khoa, cu, moi, trang_thai, loi)| {
            let noi_dung = match o.iter().find(|o| o.khoa == khoa) {
                Some(o) => format!("{}: {} → {}", o.ten, hien(o, &cu), hien(o, &moi)),
                None => moi,
            };
            DongCho { id: id.to_string(), ngay: ngay_hien(&ma), moi: viec == "THEM", xung_dot: trang_thai == "XUNG_DOT", noi_dung, loi }
        })
        .collect())
}

/// Số người dùng gõ → dạng máy. "3.379" hiểu là 3379 như lúc đọc Sheet.
fn so_go(v: &str) -> Option<String> {
    match doc_so(Some(&Value::String(v.to_string()))) {
        O::Trong => Some(String::new()),
        O::So(x) | O::Doan(x) if x >= 0.0 => Some(x.to_string()),
        _ => None,
    }
}

type DongApp = (NaiveDate, String, Vec<Option<f64>>);

/// Kiểm và đưa vào hàng chờ. `Ok(true)` = có ngày mới cần ghi ngay.
pub async fn luu(pool: &PgPool, f: &'static FileNangLuong, nguoi: Uuid, ten_nguoi: &str, n: &NhapNgay) -> Result<(MutationResult, bool), sqlx::Error> {
    let hong = |m: String| Ok((MutationResult::failure(m), false));
    let Some(source) = nguon_nhap(pool, f).await? else {
        return hong(format!("Cần đúng một nguồn {} đang bật ở Cài đặt › Nguồn dữ liệu.", f.ten));
    };
    let Some(ngay) = n.ngay.parse::<NaiveDate>().ok().filter(|d| d.year() >= 2000) else { return hong("Ngày không hợp lệ.".into()) };
    if ngay > today_vn() {
        return hong("Ngày này chưa tới.".into());
    }
    let cac_o = f.o_nhap();
    let mut nhap = Nhap::new();
    for o in &cac_o {
        let go = n.o.get(&o.khoa).map(|v| clean(v)).unwrap_or_default();
        let v = if o.so.is_some() { so_go(&go) } else { Some(go) };
        let Some(v) = v else { return hong(format!("{} phải là số, không âm.", o.ten)) };
        if v.chars().count() > 500 {
            return hong(format!("{} dài quá 500 ký tự.", o.ten));
        }
        if o.bat_buoc && v.is_empty() {
            return hong(format!("Nhập {}.", o.ten));
        }
        nhap.insert(o.khoa.clone(), v);
    }
    let co: Option<DongApp> = sqlx::query_as("SELECT ngay, su_kien, so FROM nang_luong_ngay WHERE source_id = $1 AND loai = $2 AND ngay = $3")
        .bind(source)
        .bind(f.kind)
        .bind(ngay)
        .fetch_optional(&routing::pool_or(NHOM, pool))
        .await?;
    let ma = ngay.to_string();
    let hien_ngay = ngay_hien(&ma);
    let viec = |v: &str, khoa: &str, cu: String, moi: String, du_lieu: Option<Value>| Viec {
        id: Uuid::nil(),
        source_id: Some(source),
        kind: f.kind.into(),
        viec: v.into(),
        ma: ma.clone(),
        khoa: khoa.into(),
        cu,
        moi,
        tren_sheet: String::new(),
        du_lieu,
        so_ban: None,
        trang_thai: if v == "THEM" { "CHO_GHI" } else { "CHO_DUYET" }.into(),
    };
    let ds = match (n.sua, co) {
        (false, Some(_)) => return hong(format!("Ngày {hien_ngay} đã có số liệu. Bấm Sửa ở dòng đó.")),
        (true, None) => return hong("Ngày này không còn số liệu trong app. Hãy tải lại trang.".into()),
        (false, None) => vec![viec("THEM", "", String::new(), mo_ta(f, &nhap), Some(json!({ "o": nhap, "nguoi": ten_nguoi })))],
        (true, Some((_, su_kien, so))) => {
            let mut ds = Vec::new();
            for o in &cac_o {
                let cu = match o.so {
                    Some(k) => so.get(k).copied().flatten().map(|x| x.to_string()).unwrap_or_default(),
                    None => su_kien.clone(),
                };
                let moi = nhap.remove(&o.khoa).unwrap_or_default();
                if cu != moi {
                    ds.push(viec("SUA", &o.khoa, cu, moi, None));
                }
            }
            ds
        }
    };
    if n.sua {
        // Đổi về đúng số đang có trên Sheet: thôi không sửa nữa
        let con: Vec<String> = ds.iter().map(|v| v.khoa.clone()).collect();
        let bo = sqlx::query(
            "UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $4, xong_luc = now() \
             WHERE kind = $1 AND ma = $2 AND viec = 'SUA' AND khoa <> ALL($3) AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT')",
        )
        .bind(f.kind)
        .bind(&ma)
        .bind(&con)
        .bind(nguoi)
        .execute(pool)
        .await?
        .rows_affected();
        if ds.is_empty() {
            let m = if bo > 0 { "Đã bỏ phần sửa đang chờ duyệt." } else { "Không có gì thay đổi." };
            return Ok((MutationResult { ok: true, message: m.into(), code: String::new() }, false));
        }
    }
    for v in &ds {
        let moi = ViecMoi {
            source_id: v.source_id,
            kind: f.kind,
            viec: &v.viec,
            ma: &v.ma,
            khoa: &v.khoa,
            cu: &v.cu,
            moi: &v.moi,
            du_lieu: v.du_lieu.clone(),
            trang_thai: &v.trang_thai,
            nguoi,
        };
        hang_cho::them(pool, moi).await?;
    }
    nhat_ky(pool, nguoi, if n.sua { "Sửa số liệu Năng Lượng, chờ duyệt" } else { "Nhập số liệu Năng Lượng" }, &ds).await?;
    let message = if n.sua { format!("Đã gửi phần sửa ngày {hien_ngay}, chờ duyệt.") } else { format!("Đã lưu {hien_ngay} · {}. Đang ghi lên Sheet.", ds[0].moi) };
    Ok((MutationResult { ok: true, message, code: String::new() }, !n.sua))
}

pub async fn bam_luu(n: NhapNgay) -> Result<MutationResult, ServerFnError> {
    let f = file(&n.loai)?;
    let toi = require_user().await?;
    if !feature_allowed(&toi, f.feature).await? {
        return Ok(MutationResult::failure("Bạn không có quyền xem trang này."));
    }
    let pool = crate::server::db::pool();
    let (r, ghi) = luu(pool, f, toi.id, &toi.full_name, &n).await.map_err(loi_he_thong)?;
    if ghi {
        ghi_nen(pool, f.kind);
    }
    Ok(r)
}

/// Số của ngày gần nhất trước `ngay`, để người nhập so chỉ số.
pub async fn ngay_truoc(loai: String, ngay: String) -> Result<Option<NgayTruoc>, ServerFnError> {
    let f = file(&loai)?;
    let Ok(ngay) = ngay.parse::<NaiveDate>() else { return Ok(None) };
    if !feature_allowed(&require_user().await?, f.feature).await? {
        return Ok(None);
    }
    let pool = crate::server::db::pool();
    let Some(source) = nguon_nhap(pool, f).await.map_err(loi_he_thong)? else { return Ok(None) };
    let d: Option<(NaiveDate, Vec<Option<f64>>)> =
        sqlx::query_as("SELECT ngay, so FROM nang_luong_ngay WHERE source_id = $1 AND loai = $2 AND ngay < $3 ORDER BY ngay DESC LIMIT 1")
            .bind(source)
            .bind(f.kind)
            .bind(ngay)
            .fetch_optional(&routing::pool_or(NHOM, pool))
            .await
            .map_err(loi_he_thong)?;
    Ok(d.map(|(ngay, so)| NgayTruoc { ngay: ngay.format("%d/%m/%Y").to_string(), so }))
}

pub async fn bo(id: String) -> Result<MutationResult, ServerFnError> {
    let toi = require_user().await?;
    let Ok(id) = id.parse::<Uuid>() else { return Ok(MutationResult::failure("Dòng không hợp lệ.")) };
    let mut duoc = Vec::new();
    for f in &FILES {
        if feature_allowed(&toi, f.feature).await? {
            duoc.push(f.kind.to_string());
        }
    }
    // Không xen với lượt đang ghi dòng này
    let _khoa = crate::server::ghi_sheet::khoa().await;
    let n = sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $3, xong_luc = now() WHERE id = $1 AND kind = ANY($2) AND viec = 'THEM' AND trang_thai = 'CHO_GHI'")
        .bind(id)
        .bind(duoc)
        .bind(toi.id)
        .execute(crate::server::db::pool())
        .await
        .map_err(loi_he_thong)?
        .rows_affected();
    Ok(if n > 0 { MutationResult { ok: true, message: "Đã bỏ số liệu chưa ghi.".into(), code: String::new() } } else { MutationResult::failure("Dòng này đã được ghi lên Sheet hoặc đã bỏ.") })
}
