//! CHECKS-CC-DC (Lịch tiệc › CHECKS-CC-DC): kiểm tra thiết bị trong kho có đủ phục vụ tiệc không.
//!
//! Tổ chức theo 3 loại:
//! - BẢO MẬT: `quyen.rs` (9a: admin mọi bộ phận, người trong bộ phận chỉ bộ phận mình, người không có bộ phận không xem).
//! - LOGIC: `tinh.rs` (tính số lượng, thông báo thiếu tiêu chuẩn, hàm thuần), `ma.rs` (ID theo Dữ liệu chung),
//!   `nhom.rs` (ô 13 Nhóm thiết bị, kiểu đếm, Có trong kho tự đếm, admin xác nhận đổi ID),
//!   `du_lieu.rs` (đọc / ghi database), `xuat.rs` (file Excel).
//! - GIAO DIỆN: `src/event_visual/giao_dien/ccdc/`.
//! Hàm ở đây là thân của các hàm server trong `api/ccdc.rs`.

pub mod bo_phan_kt;
pub mod doc_beo;
pub mod du_lieu;
pub mod ma;
pub mod nhom;
pub mod quyen;
pub mod tinh;
pub mod xuat;

use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{internal, main_pool};
use crate::event_visual::api::ccdc::*;
use crate::server::auth::users::AuthUser;
use crate::server::databases::{lookup, routing};
use du_lieu::{db, NHOM};
use quyen::{BoPhan, Quyen};
use tinh::{CanTiec, ThietBi};

const THU: [&str; 7] = ["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "CN"];

fn kho_pool() -> PgPool {
    routing::pool(NHOM)
}

/// Database đang giữ Danh sách thiết bị (nhóm dữ liệu `thiet_bi`): nhóm thiết bị và số đếm Có trong kho (ô 13).
fn ds_pool(main: &PgPool) -> PgPool {
    routing::pool_or(lookup::THIET_BI, main)
}

fn loi(s: String) -> ServerFnError {
    ServerFnError::new(s)
}

async fn quyen_cua(user: &AuthUser) -> Result<(Quyen, Vec<BoPhan>), ServerFnError> {
    let main = main_pool();
    let mut q = quyen::doc(&main, user).await.map_err(loi)?;
    // "Nhập thông số tiêu chuẩn" (Cài đặt ứng dụng): không có quyền này thì chỉ xem, dù là trưởng bộ phận hay người được sửa.
    if (q.truong || q.duoc_sua) && !crate::api::auth::feature_allowed(user, "events.ccdc_edit").await? {
        q.chi_xem();
    }
    let all = quyen::bo_phan_tat_ca(&main).await.map_err(internal)?;
    Ok((q, all))
}

fn bo_phan_api(b: &BoPhan) -> BoPhanCcdc {
    BoPhanCcdc { ma: b.ma.clone(), ten: b.ten.clone(), mau: b.mau.clone() }
}

/// Khoảng ngày của phạm vi và các nhãn điều hướng. Tuần: Thứ 2 – Chủ nhật chứa ngày `d`.
pub fn khoang(pham_vi: &str, d: NaiveDate) -> (NaiveDate, NaiveDate, String, NaiveDate, NaiveDate) {
    match pham_vi {
        "thang" => {
            let dau = d.with_day(1).unwrap_or(d);
            let sau = if d.month() == 12 { NaiveDate::from_ymd_opt(d.year() + 1, 1, 1) } else { NaiveDate::from_ymd_opt(d.year(), d.month() + 1, 1) }.unwrap_or(dau);
            let truoc = (dau - Duration::days(1)).with_day(1).unwrap_or(dau);
            (dau, sau - Duration::days(1), format!("Tháng {}/{}", d.month(), d.year()), truoc, sau)
        }
        "tuan" => {
            let dau = d - Duration::days(i64::from(d.weekday().num_days_from_monday()));
            let cuoi = dau + Duration::days(6);
            let nhan = format!("Tuần {} – {}", dau.format("%d/%m"), cuoi.format("%d/%m/%Y"));
            (dau, cuoi, nhan, dau - Duration::days(7), dau + Duration::days(7))
        }
        _ => {
            let nhan = format!("{}, {}", THU[d.weekday().num_days_from_monday() as usize], d.format("%d/%m/%Y"));
            (d, d, nhan, d - Duration::days(1), d + Duration::days(1))
        }
    }
}

/// Dữ liệu đã tính của thẻ 1 (dùng chung cho màn hình và file Excel).
pub async fn so_luong(user: &AuthUser, q: CcdcQuery) -> Result<CcdcView, ServerFnError> {
    let (quyen, all) = quyen_cua(user).await?;
    let xem = quyen.xem(&all);
    let pham_vi = match q.pham_vi.as_str() {
        "tuan" | "thang" => q.pham_vi.clone(),
        _ => "ngay".to_string(),
    };
    let hom_nay = super::events::today_vn();
    let ngay = NaiveDate::parse_from_str(q.ngay.trim(), "%Y-%m-%d").unwrap_or(hom_nay);
    let (tu, den, nhan_ngay, truoc, sau) = khoang(&pham_vi, ngay);

    // Bộ phận của bảng: người không phải admin luôn là bộ phận mình; admin chọn một bộ phận hoặc tất cả (trống).
    let bo_phan = if quyen.admin {
        if all.iter().any(|b| b.ma == q.bo_phan) { q.bo_phan.clone() } else { String::new() }
    } else {
        quyen.bo_phan.as_ref().map(|b| b.ma.clone()).unwrap_or_default()
    };

    let kho = kho_pool();
    let mut tb = du_lieu::thiet_bi(&kho).await.map_err(internal)?;
    nhom::ap_co_trong_kho(&mut tb, &ds_pool(&main_pool())).await.map_err(internal)?;
    let cfg = du_lieu::cau_hinh(&kho).await.map_err(internal)?;
    let ds = du_lieu::tiec(&super::pool(), tu, den).await.map_err(internal)?;

    // Thiết bị tính cho thông báo: mọi bộ phận người này được nhận thông báo (admin: tất cả; người khác: bộ phận mình).
    let tinh_tb: Vec<ThietBi> = tb.iter().filter(|x| x.hien && quyen.xem_ma(&x.bo_phan)).cloned().collect();
    let can: HashMap<i64, CanTiec> = ds.iter().map(|t| (t.id, tinh::can_theo_cau_hinh(t, &tinh_tb, &cfg))).collect();
    let mut bo_phan_tb: Vec<String> = tinh_tb.iter().map(|x| x.bo_phan.clone()).collect();
    bo_phan_tb.sort();
    bo_phan_tb.dedup();
    let ten_bp: HashMap<String, String> = all.iter().map(|b| (b.ma.clone(), b.ten.clone())).collect();
    let thieu = tinh::thong_bao(&ds, &can, &bo_phan_tb, &ten_bp);

    // Bảng: thiết bị đang Hiện của bộ phận đang lọc.
    let bang_tb: Vec<ThietBi> = tinh_tb.iter().filter(|x| bo_phan.is_empty() || x.bo_phan == bo_phan).cloned().collect();
    // Ô "Sự kiện" (phạm vi Ngày): một tiệc thì bảng theo tiệc như cũ; Tất cả, Tuần, Tháng thì bảng thu gọn.
    let tiec_chon = if pham_vi == "ngay" { q.tiec.as_ref().and_then(|v| v.first().copied()).filter(|id| ds.iter().any(|t| t.id == *id)) } else { None };
    let tiec = if pham_vi == "ngay" { tinh::chip_tiec(&ds, tiec_chon.map(|i| vec![i]).as_deref()) } else { Vec::new() };
    let gon = tiec_chon.is_none();
    let bang = match tiec_chon {
        Some(id) => {
            let mot: Vec<tinh::Tiec> = ds.iter().filter(|t| t.id == id).cloned().collect();
            tinh::dung_bang(&mot, &can, &bang_tb)
        }
        None => tinh::dung_bang_gon(&ds, &can, &bang_tb),
    };

    Ok(CcdcView {
        pham_vi,
        ngay: ngay.format("%Y-%m-%d").to_string(),
        nhan_ngay,
        truoc: truoc.format("%Y-%m-%d").to_string(),
        sau: sau.format("%Y-%m-%d").to_string(),
        hom_nay: hom_nay.format("%Y-%m-%d").to_string(),
        bo_phan,
        bo_phan_chon: xem.iter().map(bo_phan_api).collect(),
        tat_ca: quyen.admin,
        tiec,
        tiec_chon,
        gon,
        cot: bang.cot,
        ket_qua_cot: bang.ket_qua_cot,
        hang: bang.hang,
        thieu,
    })
}

pub async fn xuat_excel(user: &AuthUser, q: CcdcQuery) -> Result<CcdcFile, ServerFnError> {
    if !crate::api::auth::feature_allowed(user, "events.export").await? {
        return Err(ServerFnError::new("Bạn không được xuất file."));
    }
    let v = so_luong(user, q).await?;
    let bytes = xuat::excel(&v).map_err(internal)?;
    let ten = format!("CHECKS-CC-DC_{}.xlsx", v.ngay);
    Ok(CcdcFile { ten, base64: xuat::base64(&bytes) })
}

fn uuid(s: &str) -> Result<Uuid, ServerFnError> {
    Uuid::parse_str(s.trim()).map_err(|_| ServerFnError::new("Dòng không hợp lệ, tải lại trang rồi thử lại."))
}

pub async fn cai_dat(user: &AuthUser, bo_phan_tc: String) -> Result<CcdcSettings, ServerFnError> {
    let (quyen, all) = quyen_cua(user).await?;
    let xem = quyen.xem(&all);
    let main = main_pool();
    let kho = kho_pool();

    let names = crate::server::databases::groups::names(&main).await.map_err(loi)?;
    let nguon = crate::server::databases::groups::shown_name(NHOM, &names);
    let nguon_noi = if routing::on_main(NHOM) { "Database chính" } else { "Database riêng" }.to_string();

    // Người được sửa: trưởng bộ phận (luôn được sửa) rồi người được chọn.
    let ids: Vec<Uuid> = xem.iter().map(|b| b.id).collect();
    let nhieu = xem.len() > 1;
    let ten_bp = |id: Uuid| all.iter().find(|b| b.id == id).map(|b| b.ten.clone()).unwrap_or_default();
    let truong: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT department_id FROM users WHERE is_department_head AND is_active AND department_id = ANY($1)",
    )
    .bind(&ids)
    .fetch_all(&main)
    .await
    .map_err(internal)?;
    let mut nguoi_sua: Vec<NguoiSuaCcdc> = xem
        .iter()
        .filter(|b| truong.contains(&b.id))
        .map(|b| NguoiSuaCcdc { user_id: String::new(), bo_phan_id: b.id.to_string(), nhan: format!("Trưởng bộ phận {}", b.ten), bo_duoc: false })
        .collect();
    let chon: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT n.user_id, n.department_id, u.full_name FROM ccdc_nguoi_sua n JOIN users u ON u.id = n.user_id \
         WHERE n.department_id = ANY($1) AND u.department_id = n.department_id ORDER BY lower(u.full_name)",
    )
    .bind(&ids)
    .fetch_all(&main)
    .await
    .map_err(internal)?;
    for (u, d, ten) in &chon {
        let nhan = if nhieu { format!("{ten} · {}", ten_bp(*d)) } else { ten.clone() };
        nguoi_sua.push(NguoiSuaCcdc { user_id: u.to_string(), bo_phan_id: d.to_string(), nhan, bo_duoc: quyen.chon_nguoi(*d) });
    }
    let quan_ly: Vec<Uuid> = xem.iter().filter(|b| quyen.chon_nguoi(b.id)).map(|b| b.id).collect();
    let uv: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT u.id, u.department_id, u.full_name FROM users u WHERE u.is_active AND NOT u.is_department_head \
         AND u.department_id = ANY($1) AND NOT EXISTS (SELECT 1 FROM ccdc_nguoi_sua n WHERE n.user_id = u.id AND n.department_id = u.department_id) \
         ORDER BY lower(u.full_name)",
    )
    .bind(&quan_ly)
    .fetch_all(&main)
    .await
    .map_err(internal)?;
    let ung_vien = uv
        .into_iter()
        .map(|(u, d, ten)| UngVienCcdc { user_id: u.to_string(), bo_phan_id: d.to_string(), nhan: if nhieu { format!("{ten} · {}", ten_bp(d)) } else { ten } })
        .collect();

    let ds = ds_pool(&main);
    let mut tb = du_lieu::thiet_bi(&kho).await.map_err(internal)?;
    let (nhom_ds, nhom_luu, ()) =
        tokio::try_join!(nhom::nhom_ds(&ds), nhom::nhom_luu(&kho), nhom::ap_co_trong_kho(&mut tb, &ds)).map_err(internal)?;
    let doi_ma = nhom::cho_doi_ma(&kho, &nhom_luu, &nhom_ds, &quyen).await.map_err(internal)?;
    let thiet_bi: Vec<ThietBiCcdc> = tb
        .iter()
        .filter(|x| quyen.xem_ma(&x.bo_phan))
        .map(|x| ThietBiCcdc {
            id: x.an_id.to_string(),
            ten: x.ten.clone(),
            bo_phan: x.bo_phan.clone(),
            co_trong_kho: x.co_trong_kho,
            cong_du_phong: x.cong_du_phong,
            hien: x.hien,
            tu_tinh: x.nguon_so != tinh::NguonSo::TieuChuan,
            sua_duoc: quyen.sua(&x.bo_phan),
            tu_dem: x.tu_dem(),
        })
        .collect();
    let sanh = du_lieu::sanh(&kho)
        .await
        .map_err(internal)?
        .into_iter()
        .map(|(id, ten, n)| SanhCcdc { id: id.to_string(), ten, so_line: Some(n) })
        .collect();

    let bo_phan_tc = if xem.iter().any(|b| b.ma == bo_phan_tc) {
        bo_phan_tc
    } else {
        quyen.bo_phan.as_ref().map(|b| b.ma.clone()).or_else(|| xem.first().map(|b| b.ma.clone())).unwrap_or_default()
    };
    // Cách tính theo bộ phận: cột của Thông số tiêu chuẩn chỉ gồm thiết bị đang tính theo bảng tiêu chuẩn.
    let md = du_lieu::mac_dinh(&kho, &bo_phan_tc).await.map_err(internal)?;
    let cua_bp: Vec<&ThietBi> = tb.iter().filter(|x| x.bo_phan == bo_phan_tc && x.nguon_so == tinh::NguonSo::TieuChuan).collect();
    let cot: Vec<&ThietBi> = cua_bp.iter().copied().filter(|x| x.cach_tinh.unwrap_or(md) == tinh::CachTinh::TieuChuan).collect();
    let loai_rows = du_lieu::loai_su_kien(&kho).await.map_err(internal)?;
    let hs_rows = du_lieu::he_so(&kho).await.map_err(internal)?;
    let tk_rows = du_lieu::tu_khoa(&kho).await.map_err(internal)?;
    let ids_bp: Vec<Uuid> = cua_bp.iter().map(|x| x.an_id).collect();
    let tc = du_lieu::tieu_chuan(&kho).await.map_err(internal)?;
    let tieu_chuan = tc
        .iter()
        .filter(|d| d.bo_phan == bo_phan_tc)
        .map(|d| TieuChuanCcdc {
            id: d.an_id.to_string(),
            loai_su_kien: d.loai_su_kien.clone(),
            bo_phan: d.bo_phan.clone(),
            so_line: d.so_line,
            khach_tu: Some(d.khach_tu),
            khach_den: Some(d.khach_den),
            du_phong: (d.du_phong != 0).then_some(d.du_phong),
            so_luong: cot.iter().map(|x| (x.an_id.to_string(), d.so_luong.get(&x.an_id).copied())).collect(),
        })
        .collect();

    let loai_su_kien = du_lieu::api_loai(&loai_rows, &bo_phan_tc);
    let tu_khoa_mon = du_lieu::api_tu_khoa(&tk_rows, &bo_phan_tc, "mon");
    let tu_khoa_thuc_uong = du_lieu::api_tu_khoa(&tk_rows, &bo_phan_tc, "thuc_uong");
    Ok(CcdcSettings {
        nguon,
        nguon_noi,
        nguoi_sua,
        ung_vien,
        bo_phan_chon: xem.iter().map(bo_phan_api).collect(),
        tat_ca: quyen.admin,
        sua_bo_phan: xem.iter().filter(|b| quyen.sua(&b.ma)).map(|b| b.ma.clone()).collect(),
        thiet_bi,
        sanh_co_dinh: tinh::SANH_CO_DINH.iter().map(|(t, n)| (t.to_string(), *n)).collect(),
        sanh,
        sua_sanh: quyen.sua_sanh(),
        sua_tc: quyen.sua(&bo_phan_tc),
        bo_phan_tc,
        thiet_bi_cot: cot.iter().map(|x| (x.an_id.to_string(), x.ten.clone())).collect(),
        tieu_chuan,
        loai_su_kien,
        sua_loai_chung: quyen.admin,
        cach_tinh_ds: tinh::CACH_TINH.iter().map(|c| (c.ma().to_string(), c.ten().to_string())).collect(),
        cach_tinh_mac_dinh: md.ma().to_string(),
        cach_tinh_tb: cua_bp
            .iter()
            .map(|x| CachTinhTbCcdc { id: x.an_id.to_string(), ten: x.ten.clone(), cach_tinh: x.cach_tinh.map(|c| c.ma().to_string()).unwrap_or_default() })
            .collect(),
        he_so: du_lieu::api_he_so(&hs_rows, &ids_bp),
        tu_khoa_mon,
        tu_khoa_thuc_uong,
        nhom: nhom::api_nhom(&nhom_ds, &nhom_luu, &tb, &quyen),
        sua_nhom: quyen.sua_sanh(),
        doi_ma,
        xac_nhan_ma: quyen.admin,
    })
}

/// Chạy `f` trong một giao dịch trên database đang giữ nhóm kho_cc_dc (bị từ chối khi nhóm đang chuyển dữ liệu),
/// rồi ghi nhật ký các thay đổi.
async fn ghi<F>(user: &AuthUser, f: F) -> Result<usize, ServerFnError>
where
    F: for<'a> FnOnce(&'a mut sqlx::Transaction<'static, sqlx::Postgres>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<du_lieu::Doi>, String>> + Send + 'a>>,
{
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let mut tx = w.pool.begin().await.map_err(internal)?;
    let doi = f(&mut tx).await.map_err(loi)?;
    tx.commit().await.map_err(|e| loi(db(e)))?;
    drop(w);
    let main = main_pool();
    for d in &doi {
        du_lieu::nhat_ky(&main, user.id, d.id, d.action, d.summary.clone(), d.after.clone()).await;
    }
    Ok(doi.len())
}

fn da_luu(n: usize) -> String {
    if n == 0 {
        "Không có thay đổi.".to_string()
    } else {
        "Đã lưu.".to_string()
    }
}

pub async fn luu_danh_muc(user: &AuthUser, dong: Vec<ThietBiCcdc>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    let n = ghi(user, move |tx| Box::pin(async move { du_lieu::luu_danh_muc(tx, &q, &dong).await })).await?;
    Ok(da_luu(n))
}

pub async fn xoa_thiet_bi(user: &AuthUser, id: String) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    let id = uuid(&id)?;
    ghi(user, move |tx| Box::pin(async move { du_lieu::xoa_thiet_bi(tx, &q, id).await.map(|d| vec![d]) })).await?;
    Ok("Đã bỏ thiết bị khỏi danh mục CC-DC.".to_string())
}

pub async fn luu_tieu_chuan(user: &AuthUser, bo_phan: String, dong: Vec<TieuChuanCcdc>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    let n = ghi(user, move |tx| Box::pin(async move { du_lieu::luu_tieu_chuan(tx, &q, &bo_phan, &dong).await })).await?;
    Ok(da_luu(n))
}

pub async fn luu_sanh(user: &AuthUser, dong: Vec<SanhCcdc>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    if !q.sua_sanh() {
        return Err(ServerFnError::new(quyen::KHONG_SUA));
    }
    let n = ghi(user, move |tx| Box::pin(async move { du_lieu::luu_sanh(tx, &dong).await })).await?;
    Ok(da_luu(n))
}

pub async fn luu_loai_su_kien(user: &AuthUser, bo_phan: String, dong: Vec<LoaiSuKienCcdc>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    let n = ghi(user, move |tx| Box::pin(async move { du_lieu::luu_loai_su_kien(tx, &q, &bo_phan, &dong).await })).await?;
    Ok(da_luu(n))
}

pub async fn luu_cach_tinh(user: &AuthUser, bo_phan: String, mac_dinh: String, dong: Vec<CachTinhTbCcdc>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    let n = ghi(user, move |tx| Box::pin(async move { du_lieu::luu_cach_tinh(tx, &q, &bo_phan, &mac_dinh, &dong).await })).await?;
    Ok(da_luu(n))
}

pub async fn luu_he_so(user: &AuthUser, bo_phan: String, dong: Vec<HeSoCcdc>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    let n = ghi(user, move |tx| Box::pin(async move { du_lieu::luu_he_so(tx, &q, &bo_phan, &dong).await })).await?;
    Ok(da_luu(n))
}

pub async fn luu_tu_khoa(user: &AuthUser, bo_phan: String, thuc_uong: bool, dong: Vec<TuKhoaCcdc>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    let n = ghi(user, move |tx| Box::pin(async move { du_lieu::luu_tu_khoa(tx, &q, &bo_phan, thuc_uong, &dong).await })).await?;
    Ok(da_luu(n))
}

/// Lưu ô 13 Nhóm thiết bị. Nhóm đọc ở database của Danh sách thiết bị trước, rồi ghi ở database Kho CC-DC.
pub async fn luu_nhom(user: &AuthUser, dong: Vec<NhomCcdc>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    let ds = nhom::nhom_ds(&ds_pool(&main_pool())).await.map_err(internal)?;
    let n = ghi(user, move |tx| Box::pin(async move { nhom::luu_nhom(tx, &q, &ds, &dong).await })).await?;
    Ok(da_luu(n))
}

/// Admin xác nhận đổi ID thiết bị theo nhóm (2b, quy tắc đổi mã: không có admin xác nhận thì không đổi).
pub async fn xac_nhan_doi_ma(user: &AuthUser, ids: Vec<String>) -> Result<String, ServerFnError> {
    let (q, _) = quyen_cua(user).await?;
    if !q.admin {
        return Err(ServerFnError::new(nhom::CHI_ADMIN));
    }
    let ds = nhom::nhom_ds(&ds_pool(&main_pool())).await.map_err(internal)?;
    let n = ghi(user, move |tx| Box::pin(async move { nhom::xac_nhan_doi_ma(tx, &q, &ds, &ids).await })).await?;
    Ok(format!("Đã đổi {n} ID."))
}

/// Thêm / bỏ người được sửa (database chính). Người được chọn phải đang ở chính bộ phận đó.
pub async fn nguoi_sua(user: &AuthUser, bo_phan_id: String, user_id: String, them: bool) -> Result<String, ServerFnError> {
    let (q, all) = quyen_cua(user).await?;
    let (bp, uid) = (uuid(&bo_phan_id)?, uuid(&user_id)?);
    if !q.chon_nguoi(bp) {
        return Err(ServerFnError::new(quyen::KHONG_SUA));
    }
    let main = main_pool();
    let ten: Option<String> = sqlx::query_scalar("SELECT full_name FROM users WHERE id = $1 AND department_id = $2 AND is_active")
        .bind(uid)
        .bind(bp)
        .fetch_optional(&main)
        .await
        .map_err(internal)?;
    let ten_bp = all.iter().find(|b| b.id == bp).map(|b| b.ten.clone()).unwrap_or_default();
    if them {
        let Some(ten) = ten else { return Err(ServerFnError::new("Chỉ chọn được người đang ở bộ phận này.")) };
        let n = sqlx::query("INSERT INTO ccdc_nguoi_sua (user_id, department_id, added_by) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
            .bind(uid)
            .bind(bp)
            .bind(user.id)
            .execute(&main)
            .await
            .map_err(internal)?
            .rows_affected();
        if n > 0 {
            du_lieu::nhat_ky(&main, user.id, Some(uid), "CREATE", format!("CHECKS-CC-DC: thêm người được sửa \"{ten}\" ({ten_bp})"), serde_json::json!({ "bo_phan": ten_bp })).await;
        }
        Ok("Đã thêm người được sửa.".to_string())
    } else {
        let n = sqlx::query("DELETE FROM ccdc_nguoi_sua WHERE user_id = $1 AND department_id = $2")
            .bind(uid)
            .bind(bp)
            .execute(&main)
            .await
            .map_err(internal)?
            .rows_affected();
        if n > 0 {
            let ten = ten.unwrap_or_default();
            du_lieu::nhat_ky(&main, user.id, Some(uid), "DELETE", format!("CHECKS-CC-DC: bỏ người được sửa \"{ten}\" ({ten_bp})"), serde_json::json!({ "bo_phan": ten_bp })).await;
        }
        Ok("Đã bỏ người được sửa.".to_string())
    }
}

#[cfg(test)]
#[path = "pg_tests.rs"]
mod pg_tests;

#[cfg(test)]
mod khoang_tests {
    use super::*;

    #[test]
    fn khoang_ngay_tuan_thang() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(); // Chủ nhật
        let (tu, den, nhan, truoc, sau) = khoang("tuan", d);
        assert_eq!((tu.to_string(), den.to_string()), ("2026-12-14".to_string(), "2026-12-20".to_string()));
        assert_eq!(nhan, "Tuần 14/12 – 20/12/2026");
        assert_eq!((truoc.to_string(), sau.to_string()), ("2026-12-07".to_string(), "2026-12-21".to_string()));
        let (tu, den, nhan, _, _) = khoang("ngay", d);
        assert_eq!((tu, den, nhan.as_str()), (d, d, "CN, 20/12/2026"));
        let (tu, den, _, _, sau) = khoang("thang", d);
        assert_eq!((tu.to_string(), den.to_string(), sau.to_string()), ("2026-12-01".to_string(), "2026-12-31".to_string(), "2027-01-01".to_string()));
    }
}
