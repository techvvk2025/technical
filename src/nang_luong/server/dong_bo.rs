//! Đồng bộ một nguồn Google Sheet của Năng Lượng vào `nang_luong_ngay`. Chiều Sheet -> app; chiều ngược lại ở `ghi.rs`.
//! Mỗi nguồn chỉ thêm, sửa, xóa dòng của chính nó.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use leptos::prelude::ServerFnError;
use serde_json::Value;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::doc_sheet::{bang_chu, doc, NgaySo};
use crate::server::sheet_sync::parse::bao_cao_cot;
use super::{loi_he_thong, NHOM};
use crate::api::sheet_sync::{SyncChange, SyncLine, SyncPreview, MAX_LIST};
use crate::nang_luong::cot::{theo_kind, FileNangLuong};
use crate::nang_luong::logic::viet_so;
use crate::server::auto_plan::today_vn;
use crate::server::databases::routing;
use crate::server::ghi_sheet;
use crate::server::import::report::IssueCode;
use crate::server::sheet_sources::{self, SheetSourceRow};
use crate::server::sheet_sync::db::SyncError;
use crate::server::sheets::{self, GoogleApp, SheetError};
use crate::server::source_issues::{self, RunKind, RunReport};
use crate::server::sync_lock::{self, SyncTarget};

/// Từ số ngày này trở lên mà mất hơn một nửa thì phải có người xác nhận (tránh nhầm file, nhầm tab).
const XOA_NHIEU_TU: usize = 20;

#[derive(Debug, Default)]
struct KeHoach {
    moi: Vec<NgaySo>,
    /// (dòng mới, các cột đổi, chi tiết trước -> sau)
    sua: Vec<(NgaySo, String, String)>,
    xoa: Vec<NaiveDate>,
    giu: usize,
}

fn so_chu(f: &FileNangLuong, k: usize, v: Option<f64>) -> String {
    v.map_or("trống".to_string(), |x| viet_so(x, f.so[k].so))
}

fn khac(f: &FileNangLuong, cu: &NgaySo, moi: &NgaySo) -> Option<(String, String)> {
    let mut ten = Vec::new();
    let mut chi_tiet = Vec::new();
    let mut chu = |nhan: &str, a: &str, b: &str| {
        if a != b {
            ten.push(nhan.to_string());
            chi_tiet.push(format!("{nhan}: \"{a}\" → \"{b}\""));
        }
    };
    chu("Sự kiện", &cu.su_kien, &moi.su_kien);
    chu("User nhập", &cu.nguoi_nhap, &moi.nguoi_nhap);
    for (k, cot) in f.so.iter().enumerate() {
        let (a, b) = (cu.so.get(k).copied().flatten(), moi.so.get(k).copied().flatten());
        if a != b {
            ten.push(cot.ten.to_string());
            chi_tiet.push(format!("{}: {} → {}", cot.ten, so_chu(f, k, a), so_chu(f, k, b)));
        }
    }
    (!ten.is_empty()).then(|| (ten.join(", "), chi_tiet.join("; ")))
}

fn so_sanh(f: &FileNangLuong, dang_co: Vec<NgaySo>, tu_sheet: Vec<NgaySo>) -> KeHoach {
    let mut cu: BTreeMap<NaiveDate, NgaySo> = dang_co.into_iter().map(|n| (n.ngay, n)).collect();
    let mut kh = KeHoach::default();
    for n in tu_sheet {
        match cu.remove(&n.ngay) {
            None => kh.moi.push(n),
            Some(c) => match khac(f, &c, &n) {
                Some((ten, chi_tiet)) => kh.sua.push((n, ten, chi_tiet)),
                None => kh.giu += 1,
            },
        }
    }
    kh.xoa = cu.into_keys().collect();
    kh
}

fn dmy(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// `{1,2.5,NULL}` cho `float8[]` (mỗi dòng một mảng nên không gửi thẳng bằng UNNEST được).
fn mang(so: &[Option<f64>]) -> String {
    let v: Vec<String> = so.iter().map(|x| x.map_or("NULL".to_string(), |x| x.to_string())).collect();
    format!("{{{}}}", v.join(","))
}

async fn chay_trong(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, f: &FileNangLuong, rows: &[Vec<Value>], commit: bool, xac_nhan: bool) -> Result<SyncPreview, SyncError> {
    let kq = doc(f, rows, src.header_row, today_vn()).map_err(SyncError::Blocked)?;
    let (canh_bao, bi_cat) = (kq.loi.iter().take(MAX_LIST).cloned().collect(), kq.loi.len() > MAX_LIST);
    let mut p = SyncPreview {
        ok: true,
        kind: src.kind.clone(),
        label: src.label.clone(),
        total_rows: kq.tong_dong,
        blank_rows: kq.dong_trong,
        error_rows: kq.dong_loi,
        columns: kq.cot,
        issues: canh_bao,
        issues_truncated: bi_cat,
        ..Default::default()
    };
    // `pool` = database chính (nguồn, nhật ký); bảng số liệu ở database của nhóm. Ghi thật thì xin quyền ghi.
    let writer = if commit { Some(routing::writer_with(NHOM, pool).map_err(SyncError::Blocked)?) } else { None };
    let data = writer.as_ref().map(|w| w.pool.clone()).unwrap_or_else(|| routing::pool_or(NHOM, pool));
    let mut tx = data.begin().await?;
    if !sync_lock::try_xact(&mut tx, SyncTarget::NangLuong).await? {
        return Err(SyncError::Busy);
    }
    let dang_co: Vec<(NaiveDate, String, String, Vec<Option<f64>>)> =
        sqlx::query_as("SELECT ngay, su_kien, nguoi_nhap, so FROM nang_luong_ngay WHERE source_id = $1 AND loai = $2")
            .bind(src.id)
            .bind(f.kind)
            .fetch_all(&mut *tx)
            .await?;
    let so_dang_co = dang_co.len();
    let dang_co = dang_co.into_iter().map(|(ngay, su_kien, nguoi_nhap, so)| NgaySo { ngay, su_kien, nguoi_nhap, so }).collect();
    let kh = so_sanh(f, dang_co, kq.ngay);

    p.new_rows = kh.moi.len();
    p.updated_rows = kh.sua.len();
    p.unchanged_rows = kh.giu;
    p.not_in_sheet_total = kh.xoa.len();
    p.not_in_sheet = kh.xoa.iter().take(MAX_LIST).map(|d| dmy(*d)).collect();
    p.changes = kh.sua.iter().take(MAX_LIST).map(|(n, ten, chi_tiet)| SyncChange { code: dmy(n.ngay), fields: ten.clone(), detail: chi_tiet.clone() }).collect();
    p.new_items = kh
        .moi
        .iter()
        .take(MAX_LIST)
        .map(|n| SyncLine { code: dmy(n.ngay), text: format!("{}: {}", f.so[f.tong].ten, so_chu(f, f.tong, n.so[f.tong])) })
        .collect();
    if so_dang_co >= XOA_NHIEU_TU && kh.xoa.len() * 2 > so_dang_co {
        p.confirm_reason = format!("Thay đổi lớn: sẽ xóa {}/{so_dang_co} ngày đang có (hơn 50 %).", kh.xoa.len());
        if commit && !xac_nhan {
            p.ok = false;
            p.message = format!(
                "{} Cần người xác nhận: mở Cài đặt → Nguồn dữ liệu → Đồng bộ app, xem trước, tick xác nhận rồi bấm Đồng bộ app. Chưa ghi gì.",
                p.confirm_reason
            );
            tx.rollback().await?;
            return Ok(p);
        }
    }
    if !commit {
        // Chờ nhả khóa xong mới trả lời: bấm Đồng bộ ngay sau xem trước không bị báo "đang có lượt khác"
        tx.rollback().await?;
        return Ok(p);
    }

    let mut bo = kh.xoa.clone();
    bo.extend(kh.sua.iter().map(|s| s.0.ngay));
    let ghi: Vec<&NgaySo> = kh.moi.iter().chain(kh.sua.iter().map(|s| &s.0)).collect();
    if !bo.is_empty() {
        sqlx::query("DELETE FROM nang_luong_ngay WHERE source_id = $1 AND loai = $2 AND ngay = ANY($3)")
            .bind(src.id)
            .bind(f.kind)
            .bind(&bo)
            .execute(&mut *tx)
            .await?;
    }
    if !ghi.is_empty() {
        sqlx::query(
            "INSERT INTO nang_luong_ngay (source_id, loai, ngay, su_kien, nguoi_nhap, so) \
             SELECT $1, $2, u.ngay, u.su_kien, u.nguoi_nhap, u.so::float8[] \
             FROM UNNEST($3::date[], $4::text[], $5::text[], $6::text[]) AS u(ngay, su_kien, nguoi_nhap, so)",
        )
        .bind(src.id)
        .bind(f.kind)
        .bind(ghi.iter().map(|n| n.ngay).collect::<Vec<_>>())
        .bind(ghi.iter().map(|n| n.su_kien.clone()).collect::<Vec<_>>())
        .bind(ghi.iter().map(|n| n.nguoi_nhap.clone()).collect::<Vec<_>>())
        .bind(ghi.iter().map(|n| mang(&n.so)).collect::<Vec<_>>())
        .execute(&mut *tx)
        .await?;
    }
    let tom_tat = format!("thêm {}, sửa {}, không đổi {}, xóa {}", kh.moi.len(), kh.sua.len(), kh.giu, kh.xoa.len());
    p.committed = true;
    p.message = format!("Đã đồng bộ {}: {tom_tat}", f.ten);
    if bo.is_empty() && ghi.is_empty() {
        // Lượt tự động không có gì mới: không ghi thêm dòng nhật ký
        tx.commit().await?;
        return Ok(p);
    }
    let nhat_ky = sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) \
         VALUES ($1, 'sheet_source', $2, 'IMPORT', $3, $4)",
    )
    .bind(actor)
    .bind(src.id)
    .bind(format!("Đồng bộ Năng Lượng › {} từ \"{}\": {tom_tat}", f.ten, src.label))
    .bind(serde_json::json!({
        "kind": f.kind, "new": kh.moi.len(), "updated": kh.sua.len(), "unchanged": kh.giu, "removed": kh.xoa.len(),
    }));
    if writer.as_ref().is_none_or(|w| w.on_main) {
        nhat_ky.execute(&mut *tx).await?;
        tx.commit().await?;
    } else {
        tx.commit().await?;
        if let Err(e) = nhat_ky.execute(pool).await {
            tracing::error!("đồng bộ Năng Lượng: đã lưu số liệu nhưng chưa ghi được nhật ký thay đổi: {e}");
        }
    }
    Ok(p)
}

/// Xem trước (`commit = false`) hoặc đồng bộ thật từ các ô đã đọc; lưu kết quả vào "Chi tiết lỗi" của nguồn.
pub async fn chay_du_lieu(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, rows: &[Vec<Value>], commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let Some(f) = theo_kind(&src.kind) else {
        return Err(SyncError::Blocked("Nguồn này không phải nguồn Năng Lượng".into()));
    };
    let ket_qua = chay_trong(pool, actor, src, f, rows, commit, xac_nhan).await;
    let cot = bao_cao_cot(&f.cot_sheet(), &bang_chu(rows), src.header_row);
    let (bao_cao, ok) = match &ket_qua {
        Ok(p) => (RunReport::from_preview(p, cot), p.ok),
        Err(SyncError::Blocked(m)) => {
            let ma = if cot.as_ref().is_some_and(|c| !c.missing_required.is_empty()) { IssueCode::MissingColumn } else { IssueCode::Other };
            (RunReport::refusal(m, ma, cot), false)
        }
        Err(SyncError::Busy) | Err(SyncError::Db(_)) => return ket_qua,
    };
    source_issues::save_quiet(pool, src.id, &src.kind, RunKind::Sync, tu_dong, commit.then_some(ok), &bao_cao).await;
    ket_qua
}

/// Bong bóng thông báo: nguồn Năng Lượng bắt đầu đồng bộ lỗi sau `tu` và vẫn đang lỗi; số liệu nhập sau `tu` chưa ghi được lên Sheet.
pub async fn bong_bong(tu: chrono::DateTime<chrono::Utc>) -> Result<i64, leptos::prelude::ServerFnError> {
    sqlx::query_scalar("SELECT (SELECT count(*) FROM sheet_sources WHERE is_active AND fail_since > $1 AND kind = ANY($2)) \
              + (SELECT count(*) FROM sheet_cho_ghi WHERE kind = ANY($2) AND luc > $1 AND (trang_thai = 'XUNG_DOT' OR trang_thai IN ('CHO_GHI', 'CHO_DUYET') AND loi <> ''))")
        .bind(tu)
        .bind(crate::nang_luong::cot::KINDS.map(String::from).to_vec())
        .fetch_one(crate::server::db::pool())
        .await
        .map_err(|e| leptos::prelude::ServerFnError::new(e.to_string()))
}

/// Đọc Sheet của nguồn rồi chạy. Dùng cho cả nút bấm và bộ lập lịch.
pub async fn chay_nguon(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    // Đọc Sheet rồi lưu không được xen với một lượt ghi lên Sheet (nếu không app lưu lại bản Sheet cũ)
    let _khoa = if commit { Some(ghi_sheet::khoa().await) } else { None };
    let kq = doc_va_chay(pool, actor, src, commit, xac_nhan, tu_dong).await;
    if commit {
        ghi_sheet::sau_dong_bo(pool, src).await;
    }
    kq
}

async fn doc_va_chay(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let loi = |e: SheetError| {
        let email = sheets::service_account_email(GoogleApp::from_source_kind(&src.kind));
        sheets::user_message(&e, &src.sheet_id, &src.sheet_range, email.as_deref())
    };
    let rows = match sheets::fetch_cells(GoogleApp::from_source_kind(&src.kind), &src.sheet_id, &src.sheet_range).await {
        Ok(rows) if !bang_chu(&rows).iter().flatten().all(|c| c.is_empty()) => Ok(rows),
        Ok(_) => Err(loi(SheetError::Empty)),
        Err(e) => Err(loi(e)),
    };
    let rows = match rows {
        Ok(r) => r,
        Err(m) => {
            source_issues::record_unreadable(pool, src, tu_dong, commit, &m).await;
            return Err(SyncError::Blocked(m));
        }
    };
    source_issues::ensure_gid(pool, src, false).await;
    chay_du_lieu(pool, actor, src, &rows, commit, xac_nhan, tu_dong).await
}

/// Nút "Kiểm tra dữ liệu" / "Đồng bộ app" (chỉ Admin).
pub async fn bam_tay(source_id: String, commit: bool, xac_nhan: bool) -> Result<SyncPreview, ServerFnError> {
    let Ok(me) = crate::api::auth::require_admin().await else {
        return Ok(SyncPreview::blocked("Chỉ quản trị viên được thực hiện thao tác này"));
    };
    let Ok(id) = Uuid::parse_str(source_id.trim()) else {
        return Ok(SyncPreview::blocked("Mã nguồn không hợp lệ"));
    };
    let pool = crate::server::db::pool();
    let Some(src) = sheet_sources::get(pool, id).await.map_err(loi_he_thong)? else {
        return Ok(SyncPreview::blocked("Không tìm thấy nguồn"));
    };
    if theo_kind(&src.kind).is_none() {
        return Ok(SyncPreview::blocked("Nguồn này không phải nguồn Năng Lượng"));
    }
    if !src.is_active {
        return Ok(SyncPreview::blocked("Nguồn đang tắt. Hãy bật nguồn trước khi đồng bộ."));
    }
    let ket_qua = chay_nguon(pool, me.id, &src, commit, xac_nhan, false).await;
    if commit {
        let ghi = match &ket_qua {
            Ok(p) if p.ok => Some((true, p.summary_line())),
            Ok(p) => Some((false, p.message.clone())),
            Err(SyncError::Blocked(m)) => Some((false, m.clone())),
            Err(_) => None,
        };
        if let Some((ok, cau)) = ghi {
            crate::server::sync_schedule::record(pool, id, ok, &cau, false).await;
        }
    }
    match ket_qua {
        Ok(p) => Ok(p),
        Err(SyncError::Db(e)) => Err(loi_he_thong(e)),
        Err(e) => Ok(SyncPreview::blocked(e.to_string())),
    }
}
