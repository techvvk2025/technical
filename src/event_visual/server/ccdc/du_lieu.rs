//! LOGIC đọc / ghi database của CHECKS-CC-DC.
//! - Bảng thiết bị, tiêu chuẩn, sảnh: nhóm `kho_cc_dc` (database chính hoặc database riêng, `routing`).
//! - Tiệc: nhóm `tiec`. Hai nhóm có thể ở hai database khác nhau nên không có câu lệnh nào đọc chung hai nhóm:
//!   đọc riêng rồi ghép trong app (quy tắc mục D).
//! - Người được sửa, bộ phận, nhật ký: database chính.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde_json::json;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, Transaction};

use super::ma;
use super::quyen::{Quyen, KHONG_SUA};
use super::tinh::{so_khach, CachTinh, CauHinh, HeSo, NguonSo, Tam, ThietBi, Tiec, TieuChuan, TuKhoa};
use crate::event_visual::api::ccdc::{CachTinhTbCcdc, DungCuCcdc, HeSoCcdc, LoaiSuKienCcdc, SanhCcdc, ThietBiCcdc, TieuChuanCcdc, TuKhoaCcdc};

pub const NHOM: &str = "kho_cc_dc";

/// Lỗi database: ghi log, chỉ trả câu chung cho người dùng.
pub fn db(e: sqlx::Error) -> String {
    tracing::error!("lỗi database CHECKS-CC-DC: {e}");
    "Lỗi hệ thống, vui lòng thử lại.".to_string()
}

/// Thiết bị kèm thứ tự, nhóm và kiểu đếm theo nhóm (ô 13, 3a: chưa có nhóm hoặc nhóm chưa đặt kiểu = B).
/// "Có trong kho" ở đây là số đã lưu; thiết bị tự đếm (4a) được thay bằng số đếm ở `nhom::ap_co_trong_kho`.
pub async fn thiet_bi(kho: &PgPool) -> Result<Vec<ThietBi>, sqlx::Error> {
    type Row = (Uuid, String, String, String, i32, bool, bool, Option<String>, Option<Uuid>, bool, Vec<String>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT t.an_id, t.ten, t.bo_phan, t.nguon_so, t.co_trong_kho, t.cong_du_phong, t.hien, t.cach_tinh, t.nhom_id, \
                COALESCE(n.kieu_dem = 'A', FALSE), COALESCE(n.tu_khoa, '{}') \
         FROM ccdc_thiet_bi t LEFT JOIN ccdc_nhom n ON n.nhom_id = t.nhom_id ORDER BY t.stt, lower(t.ten), t.an_id",
    )
    .fetch_all(kho)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(an_id, ten, bo_phan, nguon, kho, dp, hien, cach, nhom_id, kieu_a, tu_khoa_nhom)| ThietBi {
            an_id,
            ten,
            bo_phan,
            nguon_so: NguonSo::from_db(&nguon),
            co_trong_kho: kho,
            cong_du_phong: dp,
            hien,
            cach_tinh: cach.as_deref().and_then(CachTinh::from_db),
            nhom_id,
            kieu_a,
            tu_khoa_nhom,
        })
        .collect())
}

pub async fn tieu_chuan(kho: &PgPool) -> Result<Vec<TieuChuan>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String, i32, i32, i32, i32)> = sqlx::query_as(
        "SELECT an_id, bo_phan, loai_su_kien, so_line, khach_tu, khach_den, du_phong FROM ccdc_tieu_chuan \
         ORDER BY bo_phan, stt, lower(loai_su_kien), so_line, khach_tu, an_id",
    )
    .fetch_all(kho)
    .await?;
    let sl: Vec<(Uuid, Uuid, i32)> = sqlx::query_as("SELECT tieu_chuan_id, thiet_bi_id, so_luong FROM ccdc_tieu_chuan_so_luong").fetch_all(kho).await?;
    let mut by: HashMap<Uuid, HashMap<Uuid, i32>> = HashMap::new();
    for (t, b, n) in sl {
        by.entry(t).or_default().insert(b, n);
    }
    Ok(rows
        .into_iter()
        .map(|(an_id, bo_phan, loai_su_kien, so_line, khach_tu, khach_den, du_phong)| TieuChuan {
            an_id,
            bo_phan,
            loai_su_kien,
            so_line,
            khach_tu,
            khach_den,
            du_phong,
            so_luong: by.remove(&an_id).unwrap_or_default(),
        })
        .collect())
}

/// Sảnh nhập tay: (id, tên, số line).
pub async fn sanh(kho: &PgPool) -> Result<Vec<(Uuid, String, i32)>, sqlx::Error> {
    sqlx::query_as("SELECT an_id, ten, so_line FROM ccdc_sanh ORDER BY lower(ten)").fetch_all(kho).await
}

type TiecRow = (i64, NaiveDate, i32, String, String, String, Option<i32>, Option<i32>, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, String);

/// Tiệc (phiếu BEO mới nhất, như Lịch tuần) từ `tu` đến `den`, kèm số tấm sân khấu / catwalk (`stage_info`).
pub async fn tiec(pool: &PgPool, tu: NaiveDate, den: NaiveDate) -> Result<Vec<Tiec>, sqlx::Error> {
    let rows: Vec<TiecRow> = sqlx::query_as(
        "SELECT id, event_date, slot, event_name, event_type, location, guests_guaranteed, guests_reserve, \
         menu_text, drinks_text, arrangement_text, service_text, specifics_text, technical || E'\\n' || banner FROM events \
         WHERE event_date BETWEEN $1 AND $2 ORDER BY event_date, slot, id",
    )
    .bind(tu)
    .bind(den)
    .fetch_all(pool)
    .await?;
    let ids: Vec<i64> = rows.iter().map(|r| r.0).collect();
    let info = super::super::stage_info::load_with(pool, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|(id, ngay, slot, ten, loai, vi_tri, g1, g2, thuc_don, thuc_uong, sap_xep, hinh_thuc, cu_the, chu_beo)| {
            let t = info.get(&id).map(|i| i.tiles.clone()).unwrap_or_default();
            let tam = Tam {
                san_khau_lon: t.stage.as_ref().map(|p| p.large).unwrap_or(0),
                san_khau_nho: t.stage.as_ref().map(|p| p.small).unwrap_or(0),
                catwalk_lon: t.catwalk.as_ref().map(|p| p.large).unwrap_or(0),
                catwalk_nho: t.catwalk.as_ref().map(|p| p.small).unwrap_or(0),
            };
            Tiec { id, ngay, slot, ten, loai, vi_tri, khach: so_khach(g1, g2), tam, thuc_don, thuc_uong, sap_xep, hinh_thuc, cu_the, chu_beo }
        })
        .collect())
}

/// Ghi một dòng vào Nhật ký thay đổi (database chính). Lỗi ghi nhật ký chỉ ghi log, không làm hỏng thao tác đã xong.
pub async fn nhat_ky(main: &PgPool, actor: Uuid, entity_id: Option<Uuid>, action: &str, summary: String, after: serde_json::Value) {
    let r = sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) VALUES ($1, 'event', $2, $3, $4, $5)",
    )
    .bind(actor)
    .bind(entity_id)
    .bind(action)
    .bind(summary)
    .bind(after)
    .execute(main)
    .await;
    if let Err(e) = r {
        tracing::error!("ghi nhật ký CHECKS-CC-DC: {e}");
    }
}

pub(super) fn uuid(s: &str) -> Result<Option<Uuid>, String> {
    if s.trim().is_empty() {
        return Ok(None);
    }
    Uuid::parse_str(s.trim()).map(Some).map_err(|_| "Dòng không hợp lệ, tải lại trang rồi thử lại.".to_string())
}

fn ten_sach(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Một thay đổi đã ghi (để ghi nhật ký sau khi xong).
#[derive(Debug)]
pub struct Doi {
    pub id: Option<Uuid>,
    pub action: &'static str,
    pub summary: String,
    pub after: serde_json::Value,
}

/// Lưu Danh mục thiết bị. Dòng của bộ phận không được sửa thì bỏ qua. Thiết bị mới: app tạo ID (kiểm trùng trong
/// cùng giao dịch, khóa bảng để hai người lưu cùng lúc không ra cùng số).
pub async fn luu_danh_muc(tx: &mut Transaction<'_, Postgres>, q: &Quyen, dong: &[ThietBiCcdc]) -> Result<Vec<Doi>, String> {
    sqlx::query("LOCK TABLE ccdc_thiet_bi IN SHARE ROW EXCLUSIVE MODE").execute(&mut **tx).await.map_err(db)?;
    let mut da_co: Vec<String> = sqlx::query_scalar("SELECT ma FROM ccdc_thiet_bi").fetch_all(&mut **tx).await.map_err(db)?;
    let mut stt: i32 = sqlx::query_scalar("SELECT COALESCE(max(stt), 0) FROM ccdc_thiet_bi").fetch_one(&mut **tx).await.map_err(db)?;
    let mut doi = Vec::new();
    for d in dong {
        if d.co_trong_kho < 0 {
            return Err(format!("\"{}\": Có trong kho không được âm.", d.ten));
        }
        match uuid(&d.id)? {
            None => {
                let ten = ten_sach(&d.ten);
                if ten.is_empty() {
                    continue;
                }
                if ten.chars().count() > 120 {
                    return Err("Tên thiết bị tối đa 120 ký tự.".to_string());
                }
                if !q.sua(&d.bo_phan) {
                    return Err(KHONG_SUA.to_string());
                }
                let trung: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM ccdc_thiet_bi WHERE bo_phan = $1 AND lower(ten) = lower($2))")
                    .bind(&d.bo_phan)
                    .bind(&ten)
                    .fetch_one(&mut **tx)
                    .await
                    .map_err(db)?;
                if trung {
                    return Err(format!("Thiết bị \"{ten}\" đã có trong danh mục của bộ phận này."));
                }
                let m = ma::ma_moi(&d.bo_phan, &ten, &da_co);
                stt += 1;
                let id: Uuid = sqlx::query_scalar(
                    "INSERT INTO ccdc_thiet_bi (ma, ten, bo_phan, co_trong_kho, cong_du_phong, hien, stt) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING an_id",
                )
                .bind(&m)
                .bind(&ten)
                .bind(&d.bo_phan)
                .bind(d.co_trong_kho)
                .bind(d.cong_du_phong)
                .bind(d.hien)
                .bind(stt)
                .fetch_one(&mut **tx)
                .await
                .map_err(db)?;
                da_co.push(m);
                doi.push(Doi {
                    id: Some(id),
                    action: "CREATE",
                    summary: format!("CHECKS-CC-DC: thêm thiết bị \"{ten}\" vào danh mục"),
                    after: json!({ "ten": ten, "bo_phan": d.bo_phan, "co_trong_kho": d.co_trong_kho, "cong_du_phong": d.cong_du_phong, "hien": d.hien }),
                });
            }
            Some(id) => {
                // tu_dem (4a): kiểu B đã có nhóm, "Có trong kho" tự đếm nên số gửi lên bị bỏ qua (giữ số nhập tay cũ)
                let cu: Option<(String, String, i32, bool, bool, bool)> = sqlx::query_as(
                    "SELECT t.ten, t.bo_phan, t.co_trong_kho, t.cong_du_phong, t.hien, \
                            (t.nhom_id IS NOT NULL AND COALESCE(n.kieu_dem, 'B') = 'B') \
                     FROM ccdc_thiet_bi t LEFT JOIN ccdc_nhom n ON n.nhom_id = t.nhom_id WHERE t.an_id = $1",
                )
                .bind(id)
                .fetch_optional(&mut **tx)
                .await
                .map_err(db)?;
                let Some((ten, bo_phan, kho, dp, hien, tu_dem)) = cu else { continue };
                let kho_moi = if tu_dem { kho } else { d.co_trong_kho };
                if !q.sua(&bo_phan) || (kho, dp, hien) == (kho_moi, d.cong_du_phong, d.hien) {
                    continue;
                }
                sqlx::query("UPDATE ccdc_thiet_bi SET co_trong_kho = $2, cong_du_phong = $3, hien = $4, updated_at = now() WHERE an_id = $1")
                    .bind(id)
                    .bind(kho_moi)
                    .bind(d.cong_du_phong)
                    .bind(d.hien)
                    .execute(&mut **tx)
                    .await
                    .map_err(db)?;
                doi.push(Doi {
                    id: Some(id),
                    action: "UPDATE",
                    summary: format!("CHECKS-CC-DC: sửa thiết bị \"{ten}\""),
                    after: json!({ "co_trong_kho": [kho, kho_moi], "cong_du_phong": [dp, d.cong_du_phong], "hien": [hien, d.hien] }),
                });
            }
        }
    }
    Ok(doi)
}

/// Bỏ một thiết bị khỏi danh mục CC-DC (3a). Không đụng Danh sách thiết bị tổng (bảng `equipment`).
/// Còn số lượng > 0 trong Thông số tiêu chuẩn thì từ chối và nêu các loại sự kiện đang dùng.
pub async fn xoa_thiet_bi(tx: &mut Transaction<'_, Postgres>, q: &Quyen, id: Uuid) -> Result<Doi, String> {
    let cu: Option<(String, String)> = sqlx::query_as("SELECT ten, bo_phan FROM ccdc_thiet_bi WHERE an_id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(db)?;
    let Some((ten, bo_phan)) = cu else { return Err("Thiết bị này không còn trong danh mục.".to_string()) };
    if !q.sua(&bo_phan) {
        return Err(KHONG_SUA.to_string());
    }
    let dung: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT t.loai_su_kien FROM ccdc_tieu_chuan_so_luong s JOIN ccdc_tieu_chuan t ON t.an_id = s.tieu_chuan_id \
         WHERE s.thiet_bi_id = $1 AND s.so_luong > 0 ORDER BY 1",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await
    .map_err(db)?;
    if !dung.is_empty() {
        return Err(format!(
            "Chưa xóa được \"{ten}\": đang có số lượng trong Thông số tiêu chuẩn của {}. Đưa số lượng ở các dòng đó về 0 rồi xóa lại.",
            dung.join(", ")
        ));
    }
    let tu_khoa: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT k.tu_khoa FROM ccdc_tu_khoa_dung_cu d JOIN ccdc_tu_khoa k ON k.an_id = d.tu_khoa_id WHERE d.thiet_bi_id = $1 ORDER BY 1",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await
    .map_err(db)?;
    if !tu_khoa.is_empty() {
        return Err(format!("Chưa xóa được \"{ten}\": đang là dụng cụ của từ khóa {}. Bỏ dụng cụ này khỏi bảng từ khóa rồi xóa lại.", tu_khoa.join(", ")));
    }
    sqlx::query("DELETE FROM ccdc_tieu_chuan_so_luong WHERE thiet_bi_id = $1").bind(id).execute(&mut **tx).await.map_err(db)?;
    sqlx::query("DELETE FROM ccdc_thiet_bi WHERE an_id = $1").bind(id).execute(&mut **tx).await.map_err(db)?;
    Ok(Doi {
        id: Some(id),
        action: "DELETE",
        summary: format!("CHECKS-CC-DC: bỏ thiết bị \"{ten}\" khỏi danh mục (Danh sách thiết bị tổng giữ nguyên)"),
        after: json!({ "ten": ten, "bo_phan": bo_phan }),
    })
}

/// Lưu Thông số tiêu chuẩn của bộ phận `bo_phan`.
pub async fn luu_tieu_chuan(tx: &mut Transaction<'_, Postgres>, q: &Quyen, bo_phan: &str, dong: &[TieuChuanCcdc]) -> Result<Vec<Doi>, String> {
    if !q.sua(bo_phan) {
        return Err(KHONG_SUA.to_string());
    }
    let cot: Vec<Uuid> = sqlx::query_scalar("SELECT an_id FROM ccdc_thiet_bi WHERE bo_phan = $1 AND nguon_so = 'tieu_chuan'")
        .bind(bo_phan)
        .fetch_all(&mut **tx)
        .await
        .map_err(db)?;
    let mut stt: i32 = sqlx::query_scalar("SELECT COALESCE(max(stt), 0) FROM ccdc_tieu_chuan WHERE bo_phan = $1")
        .bind(bo_phan)
        .fetch_one(&mut **tx)
        .await
        .map_err(db)?;
    let mut doi = Vec::new();
    for d in dong {
        let loai = ten_sach(&d.loai_su_kien);
        let id = uuid(&d.id)?;
        if let Some(id) = id {
            let cua: Option<String> = sqlx::query_scalar("SELECT bo_phan FROM ccdc_tieu_chuan WHERE an_id = $1").bind(id).fetch_optional(&mut **tx).await.map_err(db)?;
            if cua.as_deref() != Some(bo_phan) {
                continue;
            }
            if loai.is_empty() {
                sqlx::query("DELETE FROM ccdc_tieu_chuan WHERE an_id = $1").bind(id).execute(&mut **tx).await.map_err(db)?;
                doi.push(Doi { id: Some(id), action: "DELETE", summary: "CHECKS-CC-DC: bỏ một dòng Thông số tiêu chuẩn".to_string(), after: json!({ "bo_phan": bo_phan }) });
                continue;
            }
        } else if loai.is_empty() {
            continue;
        }
        if loai.chars().count() > 120 {
            return Err("Loại sự kiện tối đa 120 ký tự.".to_string());
        }
        if !co_loai(tx, bo_phan, &loai).await? {
            return Err(format!("Loại sự kiện \"{loai}\" chưa có trong danh sách Loại sự kiện. Thêm ở khung Loại sự kiện trước."));
        }
        if !(1..=20).contains(&d.so_line) {
            return Err(format!("\"{loai}\": số line sảnh từ 1 đến 20."));
        }
        let (Some(tu), Some(den)) = (d.khach_tu, d.khach_den) else {
            return Err(format!("\"{loai}\": nhập đủ số khách từ – đến."));
        };
        if tu < 0 || den < tu {
            return Err(format!("\"{loai}\": số khách \"đến\" phải lớn hơn hoặc bằng \"từ\"."));
        }
        let du_phong = d.du_phong.unwrap_or(0);
        if !(0..=100).contains(&du_phong) {
            return Err(format!("\"{loai}\": dự phòng từ 0 đến 100 %."));
        }
        let rid: Uuid = match id {
            Some(id) => {
                sqlx::query("UPDATE ccdc_tieu_chuan SET loai_su_kien = $2, so_line = $3, khach_tu = $4, khach_den = $5, du_phong = $6, updated_at = now() WHERE an_id = $1")
                    .bind(id)
                    .bind(&loai)
                    .bind(d.so_line)
                    .bind(tu)
                    .bind(den)
                    .bind(du_phong)
                    .execute(&mut **tx)
                    .await
                    .map_err(db)?;
                id
            }
            None => {
                stt += 1;
                sqlx::query_scalar(
                    "INSERT INTO ccdc_tieu_chuan (bo_phan, loai_su_kien, so_line, khach_tu, khach_den, du_phong, stt) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING an_id",
                )
                .bind(bo_phan)
                .bind(&loai)
                .bind(d.so_line)
                .bind(tu)
                .bind(den)
                .bind(du_phong)
                .bind(stt)
                .fetch_one(&mut **tx)
                .await
                .map_err(db)?
            }
        };
        let mut sl = serde_json::Map::new();
        for (tb, n) in &d.so_luong {
            let Some(tb) = uuid(tb)? else { continue };
            if !cot.contains(&tb) {
                continue;
            }
            let n = n.unwrap_or(0);
            if n < 0 {
                return Err(format!("\"{loai}\": số lượng không được âm."));
            }
            sqlx::query(
                "INSERT INTO ccdc_tieu_chuan_so_luong (tieu_chuan_id, thiet_bi_id, so_luong) VALUES ($1, $2, $3) \
                 ON CONFLICT (tieu_chuan_id, thiet_bi_id) DO UPDATE SET so_luong = EXCLUDED.so_luong",
            )
            .bind(rid)
            .bind(tb)
            .bind(n)
            .execute(&mut **tx)
            .await
            .map_err(db)?;
            sl.insert(tb.to_string(), json!(n));
        }
        doi.push(Doi {
            id: Some(rid),
            action: if id.is_some() { "UPDATE" } else { "CREATE" },
            summary: format!("CHECKS-CC-DC: lưu Thông số tiêu chuẩn \"{loai}\" ({} line, {tu}–{den} khách)", d.so_line),
            after: json!({ "bo_phan": bo_phan, "loai_su_kien": loai, "so_line": d.so_line, "khach_tu": tu, "khach_den": den, "du_phong": du_phong, "so_luong": sl }),
        });
    }
    Ok(doi)
}

/// Lưu bảng Sảnh – số line: danh sách đầy đủ, sảnh không còn trong danh sách bị xóa.
pub async fn luu_sanh(tx: &mut Transaction<'_, Postgres>, dong: &[SanhCcdc]) -> Result<Vec<Doi>, String> {
    let mut seen: Vec<String> = super::tinh::SANH_CO_DINH.iter().map(|(t, _)| t.to_uppercase()).collect();
    let mut giu: Vec<Uuid> = Vec::new();
    let mut ghi: Vec<(Option<Uuid>, String, i32)> = Vec::new();
    for d in dong {
        let ten = ten_sach(&d.ten);
        if ten.is_empty() {
            continue;
        }
        if ten.chars().count() > 60 {
            return Err("Tên sảnh tối đa 60 ký tự.".to_string());
        }
        if seen.contains(&ten.to_uppercase()) {
            return Err(format!("Sảnh \"{ten}\" bị trùng."));
        }
        seen.push(ten.to_uppercase());
        let Some(n) = d.so_line.filter(|n| (1..=20).contains(n)) else {
            return Err(format!("Sảnh \"{ten}\": số line từ 1 đến 20."));
        };
        let id = uuid(&d.id)?;
        if let Some(id) = id {
            giu.push(id);
        }
        ghi.push((id, ten, n));
    }
    let cu: Vec<(Uuid, String, i32)> = sqlx::query_as("SELECT an_id, ten, so_line FROM ccdc_sanh").fetch_all(&mut **tx).await.map_err(db)?;
    let mut doi = Vec::new();
    for (id, ten, _) in cu.iter().filter(|(id, _, _)| !giu.contains(id)) {
        sqlx::query("DELETE FROM ccdc_sanh WHERE an_id = $1").bind(id).execute(&mut **tx).await.map_err(db)?;
        doi.push(Doi { id: Some(*id), action: "DELETE", summary: format!("CHECKS-CC-DC: xóa sảnh \"{ten}\""), after: json!({}) });
    }
    for (id, ten, n) in ghi {
        match id {
            Some(id) => {
                let Some((_, t0, n0)) = cu.iter().find(|(i, _, _)| *i == id) else { continue };
                if *t0 == ten && *n0 == n {
                    continue;
                }
                sqlx::query("UPDATE ccdc_sanh SET ten = $2, so_line = $3, updated_at = now() WHERE an_id = $1")
                    .bind(id)
                    .bind(&ten)
                    .bind(n)
                    .execute(&mut **tx)
                    .await
                    .map_err(db)?;
                doi.push(Doi { id: Some(id), action: "UPDATE", summary: format!("CHECKS-CC-DC: sửa sảnh \"{ten}\" = {n} line"), after: json!({ "ten": ten, "so_line": n }) });
            }
            None => {
                let id: Uuid = sqlx::query_scalar("INSERT INTO ccdc_sanh (ten, so_line) VALUES ($1, $2) RETURNING an_id")
                    .bind(&ten)
                    .bind(n)
                    .fetch_one(&mut **tx)
                    .await
                    .map_err(db)?;
                doi.push(Doi { id: Some(id), action: "CREATE", summary: format!("CHECKS-CC-DC: thêm sảnh \"{ten}\" = {n} line"), after: json!({ "ten": ten, "so_line": n }) });
            }
        }
    }
    Ok(doi)
}

// ---------------------------------------------------------------------------------------------------------------
// Cách tính theo bộ phận (task-ccdc-cai-dat.md, 21/12/2026): loại sự kiện (3.1), cách tính (3.2), hệ số (3.3 b, c),
// bảng từ khóa món / thức uống (3.3 d, e; 4a).

/// Loại sự kiện: (id, tên, mã bộ phận; '' = chung).
pub async fn loai_su_kien(kho: &PgPool) -> Result<Vec<(Uuid, String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT an_id, ten, bo_phan FROM ccdc_loai_su_kien ORDER BY bo_phan <> '', stt, lower(ten), an_id").fetch_all(kho).await
}

/// Mọi cài đặt dùng để tính thẻ 1.
pub async fn cau_hinh(kho: &PgPool) -> Result<CauHinh, sqlx::Error> {
    let tc = tieu_chuan(kho).await?;
    let sanh = sanh(kho).await?.into_iter().map(|(_, t, n)| (t, n)).collect();
    let md: Vec<(String, String)> = sqlx::query_as("SELECT bo_phan, cach_tinh FROM ccdc_bo_phan_cach_tinh").fetch_all(kho).await?;
    let mac_dinh = md.into_iter().filter_map(|(bp, c)| CachTinh::from_db(&c).map(|c| (bp, c))).collect();
    let hs: Vec<(Uuid, String, f64)> = sqlx::query_as("SELECT thiet_bi_id, loai_su_kien, he_so FROM ccdc_he_so").fetch_all(kho).await?;
    let he_so = hs.into_iter().map(|(thiet_bi, loai, he_so)| HeSo { thiet_bi, loai, he_so }).collect();
    let tu_khoa = tu_khoa(kho).await?.into_iter().map(|(_, bo_phan, loai, tu_khoa, dung_cu)| TuKhoa { bo_phan, thuc_uong: loai == "thuc_uong", tu_khoa, dung_cu }).collect();
    Ok(CauHinh { tc, sanh, mac_dinh, he_so, tu_khoa })
}

/// Cách tính mặc định của bộ phận (chưa đặt = bảng tiêu chuẩn).
pub async fn mac_dinh(kho: &PgPool, bo_phan: &str) -> Result<CachTinh, sqlx::Error> {
    let c: Option<String> = sqlx::query_scalar("SELECT cach_tinh FROM ccdc_bo_phan_cach_tinh WHERE bo_phan = $1").bind(bo_phan).fetch_optional(kho).await?;
    Ok(c.as_deref().and_then(CachTinh::from_db).unwrap_or(CachTinh::TieuChuan))
}

/// Hệ số: (thiết bị, loại sự kiện, hệ số).
pub async fn he_so(kho: &PgPool) -> Result<Vec<(Uuid, String, f64)>, sqlx::Error> {
    sqlx::query_as("SELECT thiet_bi_id, loai_su_kien, he_so FROM ccdc_he_so ORDER BY loai_su_kien <> '', lower(loai_su_kien)").fetch_all(kho).await
}

type TuKhoaRow = (Uuid, String, String, String, Vec<(Uuid, i32, bool)>);

/// Từ khóa: (id, bộ phận, loại "mon" | "thuc_uong", từ khóa, dụng cụ (thiết bị, số lượng, theo bàn)).
pub async fn tu_khoa(kho: &PgPool) -> Result<Vec<TuKhoaRow>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String, String)> =
        sqlx::query_as("SELECT an_id, bo_phan, loai, tu_khoa FROM ccdc_tu_khoa ORDER BY bo_phan, loai, stt, lower(tu_khoa), an_id").fetch_all(kho).await?;
    let dc: Vec<(Uuid, Uuid, i32, bool)> = sqlx::query_as(
        "SELECT d.tu_khoa_id, d.thiet_bi_id, d.so_luong, d.theo_ban FROM ccdc_tu_khoa_dung_cu d JOIN ccdc_thiet_bi b ON b.an_id = d.thiet_bi_id ORDER BY b.stt, lower(b.ten)",
    )
    .fetch_all(kho)
    .await?;
    let mut by: HashMap<Uuid, Vec<(Uuid, i32, bool)>> = HashMap::new();
    for (k, b, n, theo_ban) in dc {
        by.entry(k).or_default().push((b, n, theo_ban));
    }
    Ok(rows.into_iter().map(|(id, bp, loai, chu)| (id, bp, loai, chu, by.remove(&id).unwrap_or_default())).collect())
}

fn cung(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Loại sự kiện `loai` có trong danh sách (chung hoặc riêng của `bo_phan`) không.
pub async fn co_loai(tx: &mut Transaction<'_, Postgres>, bo_phan: &str, loai: &str) -> Result<bool, String> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM ccdc_loai_su_kien WHERE bo_phan IN ('', $1) AND lower(btrim(ten)) = lower(btrim($2)))")
        .bind(bo_phan)
        .bind(loai)
        .fetch_one(&mut **tx)
        .await
        .map_err(db)
}

/// Lưu danh sách loại sự kiện: loại chung (chỉ khi `q.admin`) và loại riêng của `bo_phan` (khi sửa được bộ phận).
/// Đổi tên thì Thông số tiêu chuẩn và hệ số đang dùng tên cũ đổi theo; xóa loại đang dùng thì từ chối.
pub async fn luu_loai_su_kien(tx: &mut Transaction<'_, Postgres>, q: &Quyen, bo_phan: &str, dong: &[LoaiSuKienCcdc]) -> Result<Vec<Doi>, String> {
    let sua_rieng = q.sua(bo_phan);
    if !q.admin && !sua_rieng {
        return Err(KHONG_SUA.to_string());
    }
    sqlx::query("LOCK TABLE ccdc_loai_su_kien IN SHARE ROW EXCLUSIVE MODE").execute(&mut **tx).await.map_err(db)?;
    let cu: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT an_id, ten, bo_phan FROM ccdc_loai_su_kien WHERE bo_phan IN ('', $1)").bind(bo_phan).fetch_all(&mut **tx).await.map_err(db)?;
    // phạm vi được sửa: chung (admin), riêng (người sửa được bộ phận)
    let duoc = |rieng: bool| if rieng { sua_rieng } else { q.admin };
    let mut ten_moi: Vec<String> = Vec::new();
    let mut giu: Vec<Uuid> = Vec::new();
    let mut ghi: Vec<(Option<Uuid>, String, bool)> = Vec::new();
    for d in dong {
        let ten = ten_sach(&d.ten);
        if ten.is_empty() {
            continue;
        }
        if ten.chars().count() > 120 {
            return Err("Loại sự kiện tối đa 120 ký tự.".to_string());
        }
        if ten_moi.iter().any(|t| cung(t, &ten)) {
            return Err(format!("Loại sự kiện \"{ten}\" bị trùng."));
        }
        ten_moi.push(ten.clone());
        let id = uuid(&d.id)?;
        if let Some(id) = id {
            giu.push(id);
        }
        ghi.push((id, ten, d.rieng));
    }
    let mut doi = Vec::new();
    let pham_vi = |bp: &str| if bp.is_empty() { "chung".to_string() } else { format!("riêng của bộ phận {bp}") };
    for (id, ten, bp) in cu.iter().filter(|(id, _, bp)| !giu.contains(id) && duoc(!bp.is_empty())) {
        let dung: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT bo_phan FROM ccdc_tieu_chuan WHERE lower(btrim(loai_su_kien)) = lower(btrim($1)) AND ($2 = '' OR bo_phan = $2) ORDER BY 1",
        )
        .bind(ten)
        .bind(bp)
        .fetch_all(&mut **tx)
        .await
        .map_err(db)?;
        if !dung.is_empty() {
            return Err(format!("Chưa xóa được loại \"{ten}\": đang dùng ở Thông số tiêu chuẩn của bộ phận {}. Xóa các dòng đó trước.", dung.join(", ")));
        }
        sqlx::query("DELETE FROM ccdc_he_so WHERE lower(btrim(loai_su_kien)) = lower(btrim($1)) AND ($2 = '' OR thiet_bi_id IN (SELECT an_id FROM ccdc_thiet_bi WHERE bo_phan = $2))")
            .bind(ten)
            .bind(bp)
            .execute(&mut **tx)
            .await
            .map_err(db)?;
        sqlx::query("DELETE FROM ccdc_loai_su_kien WHERE an_id = $1").bind(id).execute(&mut **tx).await.map_err(db)?;
        doi.push(Doi { id: Some(*id), action: "DELETE", summary: format!("CHECKS-CC-DC: xóa loại sự kiện \"{ten}\" ({})", pham_vi(bp)), after: json!({}) });
    }
    let mut stt: i32 = sqlx::query_scalar("SELECT COALESCE(max(stt), 0) FROM ccdc_loai_su_kien").fetch_one(&mut **tx).await.map_err(db)?;
    for (id, ten, rieng) in ghi {
        match id {
            Some(id) => {
                let Some((_, t0, bp)) = cu.iter().find(|(i, _, _)| *i == id) else { continue };
                if !duoc(!bp.is_empty()) || *t0 == ten {
                    continue;
                }
                sqlx::query("UPDATE ccdc_loai_su_kien SET ten = $2, updated_at = now() WHERE an_id = $1").bind(id).bind(&ten).execute(&mut **tx).await.map_err(|e| trung_loai(e, &ten))?;
                sqlx::query("UPDATE ccdc_tieu_chuan SET loai_su_kien = $1, updated_at = now() WHERE lower(btrim(loai_su_kien)) = lower(btrim($2)) AND ($3 = '' OR bo_phan = $3)")
                    .bind(&ten)
                    .bind(t0)
                    .bind(bp)
                    .execute(&mut **tx)
                    .await
                    .map_err(db)?;
                sqlx::query("UPDATE ccdc_he_so SET loai_su_kien = $1 WHERE lower(btrim(loai_su_kien)) = lower(btrim($2)) AND ($3 = '' OR thiet_bi_id IN (SELECT an_id FROM ccdc_thiet_bi WHERE bo_phan = $3))")
                    .bind(&ten)
                    .bind(t0)
                    .bind(bp)
                    .execute(&mut **tx)
                    .await
                    .map_err(db)?;
                doi.push(Doi { id: Some(id), action: "UPDATE", summary: format!("CHECKS-CC-DC: đổi tên loại sự kiện \"{t0}\" thành \"{ten}\" ({})", pham_vi(bp)), after: json!({ "ten": [t0, ten] }) });
            }
            None => {
                if !duoc(rieng) {
                    return Err(if rieng { KHONG_SUA.to_string() } else { "Chỉ quản trị viên thêm được loại sự kiện chung.".to_string() });
                }
                let bp = if rieng { bo_phan.to_string() } else { String::new() };
                stt += 1;
                let id: Uuid = sqlx::query_scalar("INSERT INTO ccdc_loai_su_kien (ten, bo_phan, stt) VALUES ($1, $2, $3) RETURNING an_id")
                    .bind(&ten)
                    .bind(&bp)
                    .bind(stt)
                    .fetch_one(&mut **tx)
                    .await
                    .map_err(|e| trung_loai(e, &ten))?;
                doi.push(Doi { id: Some(id), action: "CREATE", summary: format!("CHECKS-CC-DC: thêm loại sự kiện \"{ten}\" ({})", pham_vi(&bp)), after: json!({ "ten": ten, "bo_phan": bp }) });
            }
        }
    }
    Ok(doi)
}

fn trung_loai(e: sqlx::Error, ten: &str) -> String {
    if e.as_database_error().is_some_and(|d| d.is_unique_violation()) {
        format!("Loại sự kiện \"{ten}\" đã có trong danh sách.")
    } else {
        db(e)
    }
}

/// Thiết bị của bộ phận dùng được cho cách tính (trừ tấm sân khấu / catwalk): (id, tên).
async fn thiet_bi_cua(tx: &mut Transaction<'_, Postgres>, bo_phan: &str) -> Result<Vec<(Uuid, String)>, String> {
    sqlx::query_as("SELECT an_id, ten FROM ccdc_thiet_bi WHERE bo_phan = $1 AND nguon_so = 'tieu_chuan' ORDER BY stt, lower(ten)")
        .bind(bo_phan)
        .fetch_all(&mut **tx)
        .await
        .map_err(db)
}

/// Lưu cách tính mặc định của bộ phận và cách tính riêng từng thiết bị (`cach_tinh` trống = theo mặc định).
pub async fn luu_cach_tinh(tx: &mut Transaction<'_, Postgres>, q: &Quyen, bo_phan: &str, mac_dinh: &str, dong: &[CachTinhTbCcdc]) -> Result<Vec<Doi>, String> {
    if !q.sua(bo_phan) {
        return Err(KHONG_SUA.to_string());
    }
    let md = CachTinh::from_db(mac_dinh).ok_or("Chọn cách tính mặc định của bộ phận.")?;
    let cu: Option<String> = sqlx::query_scalar("SELECT cach_tinh FROM ccdc_bo_phan_cach_tinh WHERE bo_phan = $1").bind(bo_phan).fetch_optional(&mut **tx).await.map_err(db)?;
    let mut doi = Vec::new();
    if cu.as_deref().unwrap_or("tieu_chuan") != md.ma() {
        sqlx::query(
            "INSERT INTO ccdc_bo_phan_cach_tinh (bo_phan, cach_tinh) VALUES ($1, $2) ON CONFLICT (bo_phan) DO UPDATE SET cach_tinh = EXCLUDED.cach_tinh, updated_at = now()",
        )
        .bind(bo_phan)
        .bind(md.ma())
        .execute(&mut **tx)
        .await
        .map_err(db)?;
        doi.push(Doi { id: None, action: "UPDATE", summary: format!("CHECKS-CC-DC: cách tính mặc định của bộ phận {bo_phan} = {}", md.ten()), after: json!({ "bo_phan": bo_phan, "cach_tinh": md.ma() }) });
    }
    let cua = thiet_bi_cua(tx, bo_phan).await?;
    for d in dong {
        let Some(id) = uuid(&d.id)? else { continue };
        let Some((_, ten)) = cua.iter().find(|(i, _)| *i == id) else { continue };
        let moi = if d.cach_tinh.trim().is_empty() { None } else { Some(CachTinh::from_db(d.cach_tinh.trim()).ok_or("Cách tính không hợp lệ, tải lại trang rồi thử lại.")?) };
        let cu: Option<String> = sqlx::query_scalar("SELECT cach_tinh FROM ccdc_thiet_bi WHERE an_id = $1").bind(id).fetch_one(&mut **tx).await.map_err(db)?;
        if cu.as_deref() == moi.map(|c| c.ma()) {
            continue;
        }
        sqlx::query("UPDATE ccdc_thiet_bi SET cach_tinh = $2, updated_at = now() WHERE an_id = $1").bind(id).bind(moi.map(|c| c.ma())).execute(&mut **tx).await.map_err(db)?;
        doi.push(Doi {
            id: Some(id),
            action: "UPDATE",
            summary: format!("CHECKS-CC-DC: cách tính của \"{ten}\" = {}", moi.map(|c| c.ten()).unwrap_or("theo mặc định của bộ phận")),
            after: json!({ "cach_tinh": [cu, moi.map(|c| c.ma())] }),
        });
    }
    Ok(doi)
}

/// Lưu hệ số của các thiết bị thuộc `bo_phan` (danh sách đầy đủ của bộ phận đó).
pub async fn luu_he_so(tx: &mut Transaction<'_, Postgres>, q: &Quyen, bo_phan: &str, dong: &[HeSoCcdc]) -> Result<Vec<Doi>, String> {
    if !q.sua(bo_phan) {
        return Err(KHONG_SUA.to_string());
    }
    let cua = thiet_bi_cua(tx, bo_phan).await?;
    let ids: Vec<Uuid> = cua.iter().map(|(i, _)| *i).collect();
    let mut moi: Vec<(Uuid, String, f64)> = Vec::new();
    for d in dong {
        let Some(id) = uuid(&d.thiet_bi_id)? else { continue };
        let Some((_, ten)) = cua.iter().find(|(i, _)| *i == id) else { continue };
        let loai = ten_sach(&d.loai_su_kien);
        let Some(hs) = d.he_so else { return Err(format!("\"{ten}\": nhập hệ số.")) };
        if !(0.0..=1000.0).contains(&hs) || !hs.is_finite() {
            return Err(format!("\"{ten}\": hệ số từ 0 đến 1000."));
        }
        if !loai.is_empty() && !co_loai(tx, bo_phan, &loai).await? {
            return Err(format!("Loại sự kiện \"{loai}\" chưa có trong danh sách Loại sự kiện."));
        }
        if moi.iter().any(|(i, l, _)| *i == id && cung(l, &loai)) {
            return Err(format!("\"{ten}\": hai dòng hệ số cùng loại sự kiện \"{}\".", if loai.is_empty() { "Mọi loại" } else { &loai }));
        }
        moi.push((id, loai, hs));
    }
    let mut cu: Vec<(Uuid, String, f64)> = sqlx::query_as("SELECT thiet_bi_id, loai_su_kien, he_so FROM ccdc_he_so WHERE thiet_bi_id = ANY($1)")
        .bind(&ids)
        .fetch_all(&mut **tx)
        .await
        .map_err(db)?;
    let key = |v: &mut Vec<(Uuid, String, f64)>| {
        v.sort_by(|a, b| (a.0, a.1.to_lowercase()).cmp(&(b.0, b.1.to_lowercase())));
        v.iter().map(|(i, l, h)| format!("{i}|{}|{h}", l.to_lowercase())).collect::<Vec<_>>()
    };
    let mut m2 = moi.clone();
    if key(&mut cu) == key(&mut m2) {
        return Ok(Vec::new());
    }
    sqlx::query("DELETE FROM ccdc_he_so WHERE thiet_bi_id = ANY($1)").bind(&ids).execute(&mut **tx).await.map_err(db)?;
    for (id, loai, hs) in &moi {
        sqlx::query("INSERT INTO ccdc_he_so (thiet_bi_id, loai_su_kien, he_so) VALUES ($1, $2, $3)").bind(id).bind(loai).bind(hs).execute(&mut **tx).await.map_err(db)?;
    }
    let ten = |id: &Uuid| cua.iter().find(|(i, _)| i == id).map(|(_, t)| t.clone()).unwrap_or_default();
    Ok(vec![Doi {
        id: None,
        action: "UPDATE",
        summary: format!("CHECKS-CC-DC: lưu hệ số theo khách / theo bàn của bộ phận {bo_phan}"),
        after: json!(moi.iter().map(|(i, l, h)| json!({ "thiet_bi": ten(i), "loai_su_kien": l, "he_so": h })).collect::<Vec<_>>()),
    }])
}

/// Lưu bảng từ khóa món (`thuc_uong` = false) / thức uống của `bo_phan` (danh sách đầy đủ).
pub async fn luu_tu_khoa(tx: &mut Transaction<'_, Postgres>, q: &Quyen, bo_phan: &str, thuc_uong: bool, dong: &[TuKhoaCcdc]) -> Result<Vec<Doi>, String> {
    if !q.sua(bo_phan) {
        return Err(KHONG_SUA.to_string());
    }
    let loai = if thuc_uong { "thuc_uong" } else { "mon" };
    let bang = if thuc_uong { "bảng từ khóa thức uống" } else { "bảng từ khóa món" };
    let cua = thiet_bi_cua(tx, bo_phan).await?;
    let ten_tb = |id: &Uuid| cua.iter().find(|(i, _)| i == id).map(|(_, t)| t.clone()).unwrap_or_default();
    // chuẩn hóa danh sách mới
    let mut moi: Vec<(Option<Uuid>, String, Vec<(Uuid, i32, bool)>)> = Vec::new();
    for d in dong {
        let chu = ten_sach(&d.tu_khoa);
        if chu.is_empty() {
            continue;
        }
        if chu.chars().count() > 80 {
            return Err("Từ khóa tối đa 80 ký tự.".to_string());
        }
        if moi.iter().any(|(_, c, _)| cung(c, &chu)) {
            return Err(format!("Từ khóa \"{chu}\" bị trùng."));
        }
        let mut dc: Vec<(Uuid, i32, bool)> = Vec::new();
        for x in &d.dung_cu {
            let Some(tb) = uuid(&x.thiet_bi_id)? else { continue };
            if !cua.iter().any(|(i, _)| *i == tb) {
                continue;
            }
            let Some(n) = x.so_luong else { return Err(format!("\"{chu}\": nhập số lượng của \"{}\".", ten_tb(&tb))) };
            if !(0..=1000).contains(&n) {
                return Err(format!("\"{chu}\": số lượng từ 0 đến 1000."));
            }
            if dc.iter().any(|(i, _, _)| *i == tb) {
                return Err(format!("\"{chu}\": \"{}\" chọn hai lần.", ten_tb(&tb)));
            }
            dc.push((tb, n, x.theo_ban));
        }
        if dc.is_empty() {
            return Err(format!("\"{chu}\": chọn ít nhất một dụng cụ."));
        }
        moi.push((uuid(&d.id)?, chu, dc));
    }
    let cu: Vec<TuKhoaRow> = tu_khoa_tx(tx, bo_phan, loai).await?;
    let anh = |v: Vec<(String, Vec<(Uuid, i32, bool)>)>| {
        let mut v: Vec<String> = v.into_iter().map(|(c, mut d)| {
            d.sort();
            format!("{}|{d:?}", c.to_lowercase())
        }).collect();
        v.sort();
        v
    };
    let truoc = anh(cu.iter().map(|r| (r.3.clone(), r.4.clone())).collect());
    let sau = anh(moi.iter().map(|r| (r.1.clone(), r.2.clone())).collect());
    if truoc == sau && cu.len() == moi.len() {
        return Ok(Vec::new());
    }
    sqlx::query("DELETE FROM ccdc_tu_khoa WHERE bo_phan = $1 AND loai = $2").bind(bo_phan).bind(loai).execute(&mut **tx).await.map_err(db)?;
    for (stt, (id, chu, dc)) in moi.iter().enumerate() {
        // giữ cột ẩn của từ khóa đã có (id gửi lên thuộc đúng bộ phận, đúng bảng)
        let giu = id.filter(|i| cu.iter().any(|r| r.0 == *i));
        let rid: Uuid = sqlx::query_scalar("INSERT INTO ccdc_tu_khoa (an_id, bo_phan, loai, tu_khoa, stt) VALUES (COALESCE($1, gen_random_uuid()), $2, $3, $4, $5) RETURNING an_id")
            .bind(giu)
            .bind(bo_phan)
            .bind(loai)
            .bind(chu)
            .bind(stt as i32 + 1)
            .fetch_one(&mut **tx)
            .await
            .map_err(db)?;
        for (tb, n, theo_ban) in dc {
            sqlx::query("INSERT INTO ccdc_tu_khoa_dung_cu (tu_khoa_id, thiet_bi_id, so_luong, theo_ban) VALUES ($1, $2, $3, $4)")
                .bind(rid)
                .bind(tb)
                .bind(n)
                .bind(theo_ban)
                .execute(&mut **tx)
                .await
                .map_err(db)?;
        }
    }
    Ok(vec![Doi {
        id: None,
        action: "UPDATE",
        summary: format!("CHECKS-CC-DC: lưu {bang} của bộ phận {bo_phan}"),
        after: json!(moi
            .iter()
            .map(|(_, c, dc)| json!({ "tu_khoa": c, "dung_cu": dc.iter().map(|(t, n, b)| json!({ "thiet_bi": ten_tb(t), "so_luong": n, "theo_ban": b })).collect::<Vec<_>>() }))
            .collect::<Vec<_>>()),
    }])
}

async fn tu_khoa_tx(tx: &mut Transaction<'_, Postgres>, bo_phan: &str, loai: &str) -> Result<Vec<TuKhoaRow>, String> {
    let rows: Vec<(Uuid, String, String, String)> = sqlx::query_as("SELECT an_id, bo_phan, loai, tu_khoa FROM ccdc_tu_khoa WHERE bo_phan = $1 AND loai = $2")
        .bind(bo_phan)
        .bind(loai)
        .fetch_all(&mut **tx)
        .await
        .map_err(db)?;
    let ids: Vec<Uuid> = rows.iter().map(|r| r.0).collect();
    let dc: Vec<(Uuid, Uuid, i32, bool)> = sqlx::query_as("SELECT tu_khoa_id, thiet_bi_id, so_luong, theo_ban FROM ccdc_tu_khoa_dung_cu WHERE tu_khoa_id = ANY($1)")
        .bind(&ids)
        .fetch_all(&mut **tx)
        .await
        .map_err(db)?;
    Ok(rows
        .into_iter()
        .map(|(id, bp, l, c)| {
            let d = dc.iter().filter(|x| x.0 == id).map(|x| (x.1, x.2, x.3)).collect();
            (id, bp, l, c, d)
        })
        .collect())
}

/// Chuyển dữ liệu đọc được sang kiểu của giao diện (dùng ở `mod.rs`).
pub fn api_tu_khoa(rows: &[TuKhoaRow], bo_phan: &str, loai: &str) -> Vec<TuKhoaCcdc> {
    rows.iter()
        .filter(|r| r.1 == bo_phan && r.2 == loai)
        .map(|(id, _, _, chu, dc)| TuKhoaCcdc {
            id: id.to_string(),
            tu_khoa: chu.clone(),
            dung_cu: dc.iter().map(|(t, n, b)| DungCuCcdc { thiet_bi_id: t.to_string(), so_luong: Some(*n), theo_ban: *b }).collect(),
        })
        .collect()
}

pub fn api_he_so(rows: &[(Uuid, String, f64)], thiet_bi: &[Uuid]) -> Vec<HeSoCcdc> {
    rows.iter()
        .filter(|(t, _, _)| thiet_bi.contains(t))
        .map(|(t, l, h)| HeSoCcdc { thiet_bi_id: t.to_string(), loai_su_kien: l.clone(), he_so: Some(*h) })
        .collect()
}

pub fn api_loai(rows: &[(Uuid, String, String)], bo_phan: &str) -> Vec<LoaiSuKienCcdc> {
    rows.iter()
        .filter(|(_, _, bp)| bp.is_empty() || bp == bo_phan)
        .map(|(id, ten, bp)| LoaiSuKienCcdc { id: id.to_string(), ten: ten.clone(), rieng: !bp.is_empty() })
        .collect()
}
