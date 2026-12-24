//! Đồng bộ một nguồn: Sheet → `dlc_muc`. Mỗi nguồn chỉ đụng tới mục của chính nó. Ghi một lượt (một giao dịch): lỗi giữa
//! chừng thì giữ dữ liệu cũ. Dòng không còn trên Sheet được đánh dấu "Ngừng", không xóa.

use std::collections::BTreeMap;

use sqlx::types::{Json, Uuid};
use sqlx::{PgConnection, PgPool};

use super::danh_sach::{self, cot_tim, Hang};
use super::doc_sheet::{self, Dong, KetQua, Loi};
use super::{lich_su, NHOM};
use crate::api::du_lieu_chung::{Cot, Kieu, KIND};
use crate::api::sheet_sync::{SyncChange, SyncLine, SyncPreview, MAX_LIST};
use crate::server::databases::routing;
use crate::server::ghi_sheet;
use crate::server::import::report::IssueCode;
use crate::server::sheet_sources::{self, SheetSourceRow};
use crate::server::sheet_sync::db::SyncError;
use crate::server::sheets::range_tab;
use crate::server::source_issues::{self, RunKind, RunReport};
use crate::server::sync_lock::{self, SyncTarget};

/// Từ số mục này trở lên mà ngừng hơn một nửa thì phải có người xác nhận (tránh nhầm file, nhầm tab).
const NGUNG_NHIEU_TU: i64 = 20;
/// Số dòng mỗi lần gửi vào bảng tạm.
const KHUC_GHI: usize = 5_000;
/// Các cột chữ của `dlc_muc` theo thứ tự ghi (sau `ma`).
const COT_CHU: [&str; 7] = ["ma_cty", "du_an", "hang_muc", "loai", "ten", "model", "vi_tri"];
/// Nội dung của một mục (so sánh, ghi đè). `ma` là khóa.
pub(super) const NOI_DUNG: &str = "ma_cty, ngay, du_an, hang_muc, loai, ten, model, vi_tri, them";

/// Biểu thức SQL gom nội dung một mục của bảng `b` thành `{khóa: chữ}`. Bản cũ lưu trước đợt 3 không có `ma`.
pub(super) fn doi_tuong(b: &str) -> String {
    let v = NOI_DUNG.split(", ").filter(|c| *c != "them").map(|c| format!("'{c}', {b}.{c}::text")).collect::<Vec<_>>().join(", ");
    format!("jsonb_build_object('ma', {b}.ma, {v}) || {b}.them")
}

/// Khai báo của một nguồn: danh sách và ghép cột.
pub async fn khai_bao(pool: &PgPool, source: Uuid) -> Result<Option<(Hang, BTreeMap<String, String>)>, sqlx::Error> {
    let r: Option<(Uuid, Json<BTreeMap<String, String>>)> =
        sqlx::query_as("SELECT danh_sach_id, ghep FROM dlc_nguon WHERE source_id = $1").bind(source).fetch_optional(pool).await?;
    let Some((ds, ghep)) = r else { return Ok(None) };
    Ok(danh_sach::mot(pool, ds).await?.map(|h| (h, ghep.0)))
}

/// Giá trị một ô cho người đọc: ngày `23/12/2026`, số kiểu Việt Nam.
pub fn hien(kieu: Kieu, v: &str) -> String {
    match kieu {
        Kieu::Ngay => v.parse::<chrono::NaiveDate>().map_or(v.to_string(), |d| d.format("%d/%m/%Y").to_string()),
        Kieu::So => {
            let (dau, so) = v.strip_prefix('-').map_or(("", v), |s| ("-", s));
            let (nguyen, le) = so.split_once('.').map_or((so, None), |(a, b)| (a, Some(b)));
            let nguyen = nguyen.parse::<i64>().map_or(nguyen.to_string(), crate::components::format::fmt_int);
            le.map_or(format!("{dau}{nguyen}"), |l| format!("{dau}{nguyen},{l}"))
        }
        _ => v.to_string(),
    }
}

/// Bảng tạm `dlc_moi` = nội dung Sheet; mất khi giao dịch kết thúc.
async fn vao_bang_tam(tx: &mut PgConnection, cot: &[Cot], dong: &[Dong]) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TEMP TABLE dlc_moi (ma TEXT PRIMARY KEY, ma_cty TEXT, ngay DATE, du_an TEXT, hang_muc TEXT, loai TEXT, \
         ten TEXT NOT NULL, model TEXT, vi_tri TEXT, them JSONB NOT NULL) ON COMMIT DROP",
    )
    .execute(&mut *tx)
    .await?;
    let cua = |k: &str| cot.iter().position(|c| c.key == k).expect("cột gốc luôn có");
    let (i_ngay, i_chu) = (cua("ngay"), COT_CHU.map(cua));
    let rieng: Vec<(usize, &str)> = cot.iter().enumerate().filter(|(_, c)| !c.goc).map(|(i, c)| (i, c.key.as_str())).collect();
    for khuc in dong.chunks(KHUC_GHI) {
        let them: Vec<String> = khuc
            .iter()
            .map(|d| {
                let m: serde_json::Map<String, serde_json::Value> =
                    rieng.iter().filter_map(|(i, k)| Some((k.to_string(), d.o[*i].clone()?.into()))).collect();
                serde_json::Value::Object(m).to_string()
            })
            .collect();
        let mut q = sqlx::query(
            "INSERT INTO dlc_moi (ma, ngay, them, ma_cty, du_an, hang_muc, loai, ten, model, vi_tri) \
             SELECT ma, ngay::date, them::jsonb, a, b, c, d, e, f, g FROM UNNEST($1::text[], $2::text[], $3::text[], \
             $4::text[], $5::text[], $6::text[], $7::text[], $8::text[], $9::text[], $10::text[]) AS u(ma, ngay, them, a, b, c, d, e, f, g)",
        )
        .bind(khuc.iter().map(|d| d.ma.clone()).collect::<Vec<_>>())
        .bind(khuc.iter().map(|d| d.o[i_ngay].clone()).collect::<Vec<_>>())
        .bind(them);
        for i in i_chu {
            q = q.bind(khuc.iter().map(|d| d.o[i].clone()).collect::<Vec<_>>());
        }
        q.execute(&mut *tx).await?;
    }
    sqlx::query("ANALYZE dlc_moi").execute(&mut *tx).await?;
    Ok(())
}

/// Mục còn thay đổi chưa ghi xong lên Sheet: coi như Sheet đang có đúng nội dung của app, nên lượt này không đụng tới.
/// Ghi xong (hoặc bỏ thay đổi) thì lượt sau so lại bình thường.
async fn giu_muc_cho_ghi(tx: &mut PgConnection, source: Uuid, ma: &[String]) -> Result<(), sqlx::Error> {
    if ma.is_empty() {
        return Ok(());
    }
    sqlx::query("DELETE FROM dlc_moi WHERE ma = ANY($1)").bind(ma).execute(&mut *tx).await?;
    sqlx::query(&format!("INSERT INTO dlc_moi (ma, {NOI_DUNG}) SELECT ma, {NOI_DUNG} FROM dlc_muc WHERE source_id = $1 AND ma = ANY($2) AND NOT ngung"))
        .bind(source)
        .bind(ma)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

/// Đọc một mục thành `{khóa: chữ}` để so từng cột.
pub(super) type O = Json<BTreeMap<String, Option<String>>>;

pub(super) fn doi_gi(cot: &[Cot], cu: &O, moi: &O, tung_ngung: bool) -> (String, String) {
    let (mut ten, mut chi_tiet) = (Vec::new(), Vec::new());
    if tung_ngung {
        ten.push("Tình trạng".to_string());
        chi_tiet.push("Tình trạng: \"Ngừng\" → \"Đang dùng\"".to_string());
    }
    for c in cot {
        // Bản cũ không ghi mã: không coi là đổi mã
        if c.key == "ma" && !(cu.0.contains_key("ma") && moi.0.contains_key("ma")) {
            continue;
        }
        let (a, b) = (cu.0.get(&c.key).cloned().flatten(), moi.0.get(&c.key).cloned().flatten());
        if a != b {
            let h = |v: Option<String>| v.map(|v| hien(c.kieu, &v)).unwrap_or_default();
            ten.push(c.ten.clone());
            chi_tiet.push(format!("{}: \"{}\" → \"{}\"", c.ten, h(a), h(b)));
        }
    }
    (ten.join(", "), chi_tiet.join("; "))
}

#[allow(clippy::too_many_arguments)]
async fn chay_trong(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, h: &Hang, kq: &KetQua, commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let cot = h.cot();
    let mut p = SyncPreview {
        ok: true,
        kind: KIND.into(),
        label: src.label.clone(),
        total_rows: kq.tong,
        blank_rows: kq.trong,
        error_rows: kq.dong_loi,
        columns: kq.cot.clone(),
        issues: kq.loi.clone(),
        issues_truncated: kq.con_loi,
        ..Default::default()
    };
    let writer = if commit { Some(routing::writer_with(NHOM, pool).map_err(SyncError::Blocked)?) } else { None };
    let data = writer.as_ref().map(|w| w.pool.clone()).unwrap_or_else(|| routing::pool_or(NHOM, pool));
    let mut tx = data.begin().await?;
    if !sync_lock::try_xact(&mut tx, SyncTarget::DuLieuChung).await? {
        return Err(SyncError::Busy);
    }
    vao_bang_tam(&mut tx, &cot, &kq.dong).await?;
    giu_muc_cho_ghi(&mut tx, src.id, &super::sua::ma_cho_ghi(pool, src.id).await?).await?;
    let m_nd = NOI_DUNG.split(", ").map(|c| format!("m.{c}")).collect::<Vec<_>>().join(", ");
    let c_nd = m_nd.replace("m.", "c.");
    let khac = format!("(c.ngung OR ({c_nd}) IS DISTINCT FROM ({m_nd}))");
    let (moi, sua, giu): (i64, i64, i64) = sqlx::query_as(&format!(
        "SELECT count(*) FILTER (WHERE c.id IS NULL), count(*) FILTER (WHERE c.id IS NOT NULL AND {khac}), \
                count(*) FILTER (WHERE c.id IS NOT NULL AND NOT {khac}) \
         FROM dlc_moi m LEFT JOIN dlc_muc c ON c.source_id = $1 AND c.ma = m.ma"
    ))
    .bind(src.id)
    .fetch_one(&mut *tx)
    .await?;
    let (dang_co, se_ngung): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE m.ma IS NULL) FROM dlc_muc c LEFT JOIN dlc_moi m ON m.ma = c.ma WHERE c.source_id = $1 AND NOT c.ngung",
    )
    .bind(src.id)
    .fetch_one(&mut *tx)
    .await?;
    (p.new_rows, p.updated_rows, p.unchanged_rows, p.not_in_sheet_total) = (moi as usize, sua as usize, giu as usize, se_ngung as usize);
    let max = MAX_LIST as i64;
    if moi > 0 {
        let v: Vec<(String, String)> =
            sqlx::query_as("SELECT m.ma, m.ten FROM dlc_moi m WHERE NOT EXISTS (SELECT 1 FROM dlc_muc c WHERE c.source_id = $1 AND c.ma = m.ma) ORDER BY m.ma LIMIT $2")
                .bind(src.id)
                .bind(max)
                .fetch_all(&mut *tx)
                .await?;
        p.new_items = v.into_iter().map(|(code, text)| SyncLine { code, text }).collect();
    }
    if sua > 0 {
        let v: Vec<(String, O, O, bool)> = sqlx::query_as(&format!(
            "SELECT m.ma, {}, {}, c.ngung FROM dlc_moi m JOIN dlc_muc c ON c.source_id = $1 AND c.ma = m.ma WHERE {khac} ORDER BY m.ma LIMIT $2",
            doi_tuong("c"),
            doi_tuong("m")
        ))
        .bind(src.id)
        .bind(max)
        .fetch_all(&mut *tx)
        .await?;
        p.changes = v
            .into_iter()
            .map(|(code, cu, moi, ngung)| {
                let (fields, detail) = doi_gi(&cot, &cu, &moi, ngung);
                SyncChange { code, fields, detail }
            })
            .collect();
    }
    if se_ngung > 0 {
        p.not_in_sheet = sqlx::query_scalar(
            "SELECT c.ma FROM dlc_muc c WHERE c.source_id = $1 AND NOT c.ngung AND NOT EXISTS (SELECT 1 FROM dlc_moi m WHERE m.ma = c.ma) ORDER BY c.ma LIMIT $2",
        )
        .bind(src.id)
        .bind(max)
        .fetch_all(&mut *tx)
        .await?;
    }
    if dang_co >= NGUNG_NHIEU_TU && se_ngung * 2 > dang_co {
        p.confirm_reason = format!("Thay đổi lớn: sẽ ngừng {se_ngung}/{dang_co} mục đang dùng (hơn 50 %).");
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
        tx.rollback().await?;
        return Ok(p);
    }

    // Giữ bản cũ trước khi ghi đè; lần chạy không có gì đổi thì không ghi lịch sử
    let lan = if moi + sua + se_ngung > 0 {
        let nguoi = if tu_dong { String::new() } else { lich_su::ten_nguoi(pool, actor).await? };
        let so = lich_su::So { them: moi, sua, ngung: se_ngung, loi: kq.dong_loi as i64 };
        let lan = lich_su::mo_lan(&mut tx, h.id, src.id, &src.label, &nguoi, tu_dong, "", so).await?;
        sqlx::query(&format!(
            "INSERT INTO dlc_cu (muc_id, lan_id, cu, ngung) SELECT c.id, $2, {}, c.ngung FROM dlc_muc c LEFT JOIN dlc_moi m ON m.ma = c.ma \
             WHERE c.source_id = $1 AND ((m.ma IS NULL AND NOT c.ngung) OR (m.ma IS NOT NULL AND {khac}))",
            doi_tuong("c")
        ))
        .bind(src.id)
        .bind(lan)
        .execute(&mut *tx)
        .await?;
        Some(lan)
    } else {
        None
    };
    if moi + sua > 0 {
        let gan = NOI_DUNG.split(", ").map(|c| format!("{c} = EXCLUDED.{c}")).collect::<Vec<_>>().join(", ");
        let ex = NOI_DUNG.split(", ").map(|c| format!("EXCLUDED.{c}")).collect::<Vec<_>>().join(", ");
        sqlx::query(&format!(
            "INSERT INTO dlc_muc AS c (danh_sach_id, source_id, ma, {NOI_DUNG}, tim, lan_tao) SELECT $1, $2, m.ma, {m_nd}, {}, $3 FROM dlc_moi m \
             ON CONFLICT (source_id, ma) DO UPDATE SET {gan}, tim = EXCLUDED.tim, ngung = false, sua_luc = now() \
             WHERE c.ngung OR ({c_nd}) IS DISTINCT FROM ({ex})",
            cot_tim(&cot, "m")
        ))
        .bind(h.id)
        .bind(src.id)
        .bind(lan)
        .execute(&mut *tx)
        .await?;
    }
    if se_ngung > 0 {
        sqlx::query("UPDATE dlc_muc c SET ngung = true, sua_luc = now() WHERE c.source_id = $1 AND NOT c.ngung AND NOT EXISTS (SELECT 1 FROM dlc_moi m WHERE m.ma = c.ma)")
            .bind(src.id)
            .execute(&mut *tx)
            .await?;
    }
    let tom_tat = format!("thêm {moi}, sửa {sua}, không đổi {giu}, ngừng {se_ngung}");
    p.committed = true;
    p.message = format!("Đã đồng bộ {}: {tom_tat}", src.label);
    if moi + sua + se_ngung == 0 {
        // Lượt tự động không có gì mới: không ghi thêm dòng nhật ký
        tx.commit().await?;
        return Ok(p);
    }
    let nhat_ky = sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) VALUES ($1, 'sheet_source', $2, 'IMPORT', $3, $4)",
    )
    .bind(actor)
    .bind(src.id)
    .bind(format!("Đồng bộ Dữ liệu chung › {} từ \"{}\": {tom_tat}", h.ten, src.label))
    .bind(serde_json::json!({ "kind": KIND, "new": moi, "updated": sua, "unchanged": giu, "stopped": se_ngung }));
    if writer.as_ref().is_none_or(|w| w.on_main) {
        nhat_ky.execute(&mut *tx).await?;
        tx.commit().await?;
    } else {
        tx.commit().await?;
        if let Err(e) = nhat_ky.execute(pool).await {
            tracing::error!("đồng bộ Dữ liệu chung: đã lưu mục nhưng chưa ghi được nhật ký thay đổi: {e}");
        }
    }
    Ok(p)
}

/// Chạy với nội dung Sheet đã đọc; lưu kết quả vào "Chi tiết lỗi" của nguồn.
pub async fn chay_du_lieu(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, h: &Hang, doc: Result<KetQua, Loi>, commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let (ket_qua, bao_cao) = match doc {
        Ok(kq) => {
            let r = chay_trong(pool, actor, src, h, &kq, commit, xac_nhan, tu_dong).await;
            let bc = match &r {
                Ok(p) => RunReport::from_preview(p, kq.bao_cao),
                Err(SyncError::Blocked(m)) => RunReport::refusal(m, IssueCode::Other, kq.bao_cao),
                Err(SyncError::Busy) | Err(SyncError::Db(_)) => return r,
            };
            (r, bc)
        }
        Err(l) => {
            let ma = if l.thieu_cot { IssueCode::MissingColumn } else if l.bao_cao.is_some() { IssueCode::Other } else { source_issues::unreadable_code(&l.cau) };
            let bc = RunReport::refusal(&l.cau, ma, l.bao_cao);
            (Err(SyncError::Blocked(l.cau)), bc)
        }
    };
    let ok = ket_qua.as_ref().is_ok_and(|p| p.ok);
    source_issues::save_quiet(pool, src.id, KIND, RunKind::Sync, tu_dong, commit.then_some(ok), &bao_cao).await;
    ket_qua
}

/// Đọc Sheet của nguồn rồi chạy. Dùng cho cả nút bấm và bộ lập lịch.
pub async fn chay_nguon(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let Some((h, ghep)) = khai_bao(pool, src.id).await? else {
        return Err(SyncError::Blocked("Nguồn này chưa thuộc danh sách nào. Bấm Sửa để khai lại.".into()));
    };
    // Nguồn Hai chiều: đọc Sheet rồi lưu không được xen với một lượt ghi lên Sheet (nếu không app lưu lại bản Sheet cũ)
    let co_ghi = commit && super::sua::hai_chieu(pool, src.id).await?;
    let _khoa = if co_ghi { Some(ghi_sheet::khoa().await) } else { None };
    let tab = range_tab(&src.sheet_range).unwrap_or_default();
    let doc = doc_sheet::doc(&src.sheet_id, &tab, src.header_row.max(1) as usize, &h.cot(), &ghep).await;
    if doc.is_ok() {
        source_issues::ensure_gid(pool, src, false).await;
    }
    let kq = chay_du_lieu(pool, actor, src, &h, doc, commit, xac_nhan, tu_dong).await;
    if co_ghi {
        ghi_sheet::sau_dong_bo(pool, src).await;
    }
    kq
}

/// Nút "Kiểm tra dữ liệu" / "Đồng bộ app" và lượt đầu sau khi thêm nguồn. Người gọi đã kiểm quyền Admin.
pub async fn bam_tay(pool: &PgPool, actor: Uuid, source: &str, commit: bool, xac_nhan: bool) -> Result<SyncPreview, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(source.trim()) else {
        return Ok(SyncPreview::blocked("Mã nguồn không hợp lệ"));
    };
    let src = match sheet_sources::get(pool, id).await? {
        Some(s) if s.kind == KIND => s,
        _ => return Ok(SyncPreview::blocked("Không tìm thấy nguồn")),
    };
    if !src.is_active {
        return Ok(SyncPreview::blocked("Nguồn đang tắt. Hãy bật nguồn trước khi đồng bộ."));
    }
    let ket_qua = chay_nguon(pool, actor, &src, commit, xac_nhan, false).await;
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
        Err(SyncError::Db(e)) => Err(e),
        Err(e) => Ok(SyncPreview::blocked(e.to_string())),
    }
}

/// Gỡ một nguồn: mục của nguồn đó chuyển sang "Ngừng" (không xóa). Gọi trước khi xóa khai báo nguồn.
pub async fn nguon_sap_go(pool: &PgPool, actor: Uuid, source: Uuid) -> Result<(), SyncError> {
    let khai = khai_bao(pool, source).await?;
    let src = sheet_sources::get(pool, source).await?;
    let nguoi = lich_su::ten_nguoi(pool, actor).await?;
    let w = routing::writer_with(NHOM, pool).map_err(SyncError::Blocked)?;
    let mut tx = w.pool.begin().await?;
    if !sync_lock::try_xact(&mut tx, SyncTarget::DuLieuChung).await? {
        return Err(SyncError::Busy);
    }
    let so: i64 = sqlx::query_scalar("SELECT count(*) FROM dlc_muc WHERE source_id = $1 AND NOT ngung").bind(source).fetch_one(&mut *tx).await?;
    if let (true, Some((h, _)), Some(src)) = (so > 0, khai, src) {
        let lan = lich_su::mo_lan(&mut tx, h.id, source, &src.label, &nguoi, false, "Gỡ nguồn", lich_su::So { ngung: so, ..Default::default() }).await?;
        sqlx::query(&format!("INSERT INTO dlc_cu (muc_id, lan_id, cu, ngung) SELECT c.id, $2, {}, false FROM dlc_muc c WHERE c.source_id = $1 AND NOT c.ngung", doi_tuong("c")))
            .bind(source)
            .bind(lan)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("UPDATE dlc_muc SET ngung = true, sua_luc = now() WHERE source_id = $1 AND NOT ngung").bind(source).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hien_ngay_va_so() {
        for (k, v, kq) in [(Kieu::Ngay, "2026-12-23", "23/12/2026"), (Kieu::So, "1234.5", "1.234,5"), (Kieu::So, "-1000", "-1.000"), (Kieu::So, "0.25", "0,25"), (Kieu::Chu, "0012", "0012")] {
            assert_eq!(hien(k, v), kq);
        }
    }
}
