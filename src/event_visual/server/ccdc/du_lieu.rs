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
use super::tinh::{so_khach, NguonSo, Tam, ThietBi, Tiec, TieuChuan};
use crate::event_visual::api::ccdc::{SanhCcdc, ThietBiCcdc, TieuChuanCcdc};

pub const NHOM: &str = "kho_cc_dc";

/// Lỗi database: ghi log, chỉ trả câu chung cho người dùng.
pub fn db(e: sqlx::Error) -> String {
    tracing::error!("lỗi database CHECKS-CC-DC: {e}");
    "Lỗi hệ thống, vui lòng thử lại.".to_string()
}

/// Thiết bị kèm thứ tự.
pub async fn thiet_bi(kho: &PgPool) -> Result<Vec<ThietBi>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String, String, i32, bool, bool)> = sqlx::query_as(
        "SELECT an_id, ten, bo_phan, nguon_so, co_trong_kho, cong_du_phong, hien FROM ccdc_thiet_bi ORDER BY stt, lower(ten), an_id",
    )
    .fetch_all(kho)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(an_id, ten, bo_phan, nguon, kho, dp, hien)| ThietBi {
            an_id,
            ten,
            bo_phan,
            nguon_so: NguonSo::from_db(&nguon),
            co_trong_kho: kho,
            cong_du_phong: dp,
            hien,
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

type TiecRow = (i64, NaiveDate, i32, String, String, String, Option<i32>, Option<i32>);

/// Tiệc (phiếu BEO mới nhất, như Lịch tuần) từ `tu` đến `den`, kèm số tấm sân khấu / catwalk (`stage_info`).
pub async fn tiec(pool: &PgPool, tu: NaiveDate, den: NaiveDate) -> Result<Vec<Tiec>, sqlx::Error> {
    let rows: Vec<TiecRow> = sqlx::query_as(
        "SELECT id, event_date, slot, event_name, event_type, location, guests_guaranteed, guests_reserve FROM events \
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
        .map(|(id, ngay, slot, ten, loai, vi_tri, g1, g2)| {
            let t = info.get(&id).map(|i| i.tiles.clone()).unwrap_or_default();
            let tam = Tam {
                san_khau_lon: t.stage.as_ref().map(|p| p.large).unwrap_or(0),
                san_khau_nho: t.stage.as_ref().map(|p| p.small).unwrap_or(0),
                catwalk_lon: t.catwalk.as_ref().map(|p| p.large).unwrap_or(0),
                catwalk_nho: t.catwalk.as_ref().map(|p| p.small).unwrap_or(0),
            };
            Tiec { id, ngay, slot, ten, loai, vi_tri, khach: so_khach(g1, g2), tam }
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

fn uuid(s: &str) -> Result<Option<Uuid>, String> {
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
                let cu: Option<(String, String, i32, bool, bool)> =
                    sqlx::query_as("SELECT ten, bo_phan, co_trong_kho, cong_du_phong, hien FROM ccdc_thiet_bi WHERE an_id = $1")
                        .bind(id)
                        .fetch_optional(&mut **tx)
                        .await
                        .map_err(db)?;
                let Some((ten, bo_phan, kho, dp, hien)) = cu else { continue };
                if !q.sua(&bo_phan) || (kho, dp, hien) == (d.co_trong_kho, d.cong_du_phong, d.hien) {
                    continue;
                }
                sqlx::query("UPDATE ccdc_thiet_bi SET co_trong_kho = $2, cong_du_phong = $3, hien = $4, updated_at = now() WHERE an_id = $1")
                    .bind(id)
                    .bind(d.co_trong_kho)
                    .bind(d.cong_du_phong)
                    .bind(d.hien)
                    .execute(&mut **tx)
                    .await
                    .map_err(db)?;
                doi.push(Doi {
                    id: Some(id),
                    action: "UPDATE",
                    summary: format!("CHECKS-CC-DC: sửa thiết bị \"{ten}\""),
                    after: json!({ "co_trong_kho": [kho, d.co_trong_kho], "cong_du_phong": [dp, d.cong_du_phong], "hien": [hien, d.hien] }),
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
