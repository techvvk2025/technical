//! Danh sách và bộ cột: đọc, tạo, sửa.

use std::collections::{HashMap, HashSet};

use serde_json::json;
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::{bo_dau, NHOM};
use crate::api::du_lieu_chung::{cot_goc, Cot, DanhSach, NguonTom, COT_GOC, COT_THEM_TOI_DA};
use crate::api::equipment::MutationResult;
use crate::server::databases::routing;
use crate::server::import::text::{clean, key};

/// Một danh sách như trong database (chưa có số mục).
pub struct Hang {
    pub id: Uuid,
    pub ten: String,
    /// Cột riêng, gồm cả cột đã bỏ
    pub them: Vec<Cot>,
    pub tim_goc: Vec<String>,
}

type HangDb = (Uuid, String, Json<Vec<Cot>>, Vec<String>);

const CHON: &str = "SELECT id, ten, cot_them, tim_goc FROM dlc_danh_sach";

impl From<HangDb> for Hang {
    fn from((id, ten, them, tim_goc): HangDb) -> Self {
        Self { id, ten, them: them.0, tim_goc }
    }
}

impl Hang {
    /// Cột đang dùng: cột gốc rồi cột riêng.
    pub fn cot(&self) -> Vec<Cot> {
        let mut v = cot_goc(Some(&self.tim_goc));
        v.extend(self.them.iter().filter(|c| !c.bo).cloned());
        v
    }
}

pub async fn mot(pool: &PgPool, id: Uuid) -> Result<Option<Hang>, sqlx::Error> {
    let r: Option<HangDb> = sqlx::query_as(&format!("{CHON} WHERE id = $1")).bind(id).fetch_optional(pool).await?;
    Ok(r.map(Hang::from))
}

/// Nguồn của các danh sách: (danh sách, nguồn, tên nguồn).
pub async fn nguon(pool: &PgPool, ds: Option<Uuid>) -> Result<Vec<(Uuid, Uuid, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT n.danh_sach_id, s.id, s.label FROM dlc_nguon n JOIN sheet_sources s ON s.id = n.source_id \
         WHERE $1::uuid IS NULL OR n.danh_sach_id = $1 ORDER BY s.sort_order, s.label",
    )
    .bind(ds)
    .fetch_all(pool)
    .await
}

/// Nguồn cho giao diện: tên, chiều đồng bộ, các cột đã ghép.
pub async fn nguon_tom(pool: &PgPool, ds: Option<Uuid>) -> Result<Vec<(Uuid, NguonTom)>, sqlx::Error> {
    let r: Vec<(Uuid, Uuid, String, bool, Json<std::collections::BTreeMap<String, String>>)> = sqlx::query_as(
        "SELECT n.danh_sach_id, s.id, s.label, n.hai_chieu, n.ghep FROM dlc_nguon n JOIN sheet_sources s ON s.id = n.source_id \
         WHERE $1::uuid IS NULL OR n.danh_sach_id = $1 ORDER BY s.sort_order, s.label",
    )
    .bind(ds)
    .fetch_all(pool)
    .await?;
    Ok(r.into_iter().map(|(ds, id, ten, hai_chieu, ghep)| (ds, NguonTom { id: id.to_string(), ten, hai_chieu, cot: ghep.0.into_keys().collect() })).collect())
}

pub fn doi(h: &Hang, nguon: Vec<NguonTom>, so_muc: i64, so_trung: i64) -> DanhSach {
    DanhSach { id: h.id.to_string(), ten: h.ten.clone(), cot: h.cot(), nguon, so_muc, so_trung }
}

pub async fn tat_ca(pool: &PgPool) -> Result<Vec<DanhSach>, sqlx::Error> {
    let hang: Vec<HangDb> = sqlx::query_as(&format!("{CHON} ORDER BY tao_luc, ten")).fetch_all(pool).await?;
    if hang.is_empty() {
        return Ok(Vec::new());
    }
    let mut theo: HashMap<Uuid, Vec<NguonTom>> = HashMap::new();
    for (ds, n) in nguon_tom(pool, None).await? {
        theo.entry(ds).or_default().push(n);
    }
    let dem: Vec<(Uuid, i64, i64)> = sqlx::query_as(
        "SELECT danh_sach_id, sum(n)::bigint, count(*) FILTER (WHERE n > 1) \
         FROM (SELECT danh_sach_id, ma, count(*) AS n FROM dlc_muc WHERE NOT ngung GROUP BY danh_sach_id, ma) t GROUP BY danh_sach_id",
    )
    .fetch_all(&routing::pool_or(NHOM, pool))
    .await?;
    let dem: HashMap<Uuid, (i64, i64)> = dem.into_iter().map(|(id, a, b)| (id, (a, b))).collect();
    Ok(hang
        .into_iter()
        .map(|h| {
            let h = Hang::from(h);
            let (a, b) = dem.get(&h.id).copied().unwrap_or_default();
            doi(&h, theo.remove(&h.id).unwrap_or_default(), a, b)
        })
        .collect())
}

/// Biểu thức SQL của cột `tim`: các cột "Dùng để tìm" của dòng `bang` nối lại, không dấu, chữ thường.
pub fn cot_tim(cot: &[Cot], bang: &str) -> String {
    let v: Vec<String> = cot
        .iter()
        .filter(|c| c.tim)
        .map(|c| match (c.goc, c.key.as_str()) {
            (true, "ngay") => format!("to_char({bang}.ngay, 'DD/MM/YYYY')"),
            (true, k) => format!("{bang}.{k}"),
            // Khóa cột riêng do máy chủ đặt (`c1`, `c2`…), kiểm ở `khoa_hop_le`
            (false, k) => format!("{bang}.them->>'{k}'"),
        })
        .collect();
    if v.is_empty() {
        return "''".into();
    }
    bo_dau(&format!("concat_ws(' ', {})", v.join(", ")))
}

fn khoa_hop_le(k: &str) -> bool {
    k.strip_prefix('c').is_some_and(|n| !n.is_empty() && n.len() <= 4 && n.chars().all(|c| c.is_ascii_digit()))
}

/// Ghép bộ cột người dùng gửi lên với bộ cột đang lưu: đặt khóa cho cột mới, đánh dấu `bo` cho cột bị xóa.
fn gop_cot(cu: &[Cot], moi: Vec<Cot>) -> Result<(Vec<Cot>, Vec<String>), String> {
    let mut tim_goc = Vec::new();
    let mut them: Vec<Cot> = Vec::new();
    let mut ten_da_co: HashSet<String> = COT_GOC.iter().map(|c| key(c.1)).collect();
    let mut so = cu.iter().filter_map(|c| c.key[1..].parse::<u32>().ok()).max().unwrap_or(0);
    for mut c in moi {
        if c.goc {
            if c.tim && COT_GOC.iter().any(|g| g.0 == c.key) {
                tim_goc.push(c.key);
            }
            continue;
        }
        c.ten = clean(&c.ten);
        if c.ten.is_empty() || c.ten.chars().count() > 60 {
            return Err("Tên cột không được để trống và tối đa 60 ký tự".into());
        }
        if !ten_da_co.insert(key(&c.ten)) {
            return Err(format!("Tên cột \"{}\" đã có trong danh sách này", c.ten));
        }
        if c.key.is_empty() {
            so += 1;
            c.key = format!("c{so}");
        } else {
            let Some(truoc) = cu.iter().find(|x| x.key == c.key && !x.bo && khoa_hop_le(&x.key)) else {
                return Err("Danh sách cột vừa được người khác sửa. Đóng cửa sổ này rồi mở lại.".into());
            };
            if truoc.kieu != c.kieu {
                return Err(format!("Cột \"{}\" đã tạo thì không đổi kiểu được. Xóa cột rồi thêm cột mới.", c.ten));
            }
        }
        c.bo = false;
        them.push(c);
    }
    if them.len() > COT_THEM_TOI_DA {
        return Err(format!("Tối đa {COT_THEM_TOI_DA} cột thêm"));
    }
    if tim_goc.is_empty() && !them.iter().any(|c| c.tim) {
        return Err("Chọn ít nhất một cột dùng để tìm".into());
    }
    let con: HashSet<String> = them.iter().map(|c| c.key.clone()).collect();
    them.extend(cu.iter().filter(|c| !con.contains(&c.key)).cloned().map(|mut c| {
        c.bo = true;
        c
    }));
    Ok((them, tim_goc))
}

pub async fn luu(pool: &PgPool, actor: Uuid, id: &str, ten: &str, cot: Vec<Cot>) -> Result<MutationResult, sqlx::Error> {
    let loi = |m: String| Ok(MutationResult::failure(m));
    let ten = clean(ten);
    if ten.is_empty() || ten.chars().count() > 60 {
        return loi("Tên danh sách không được để trống và tối đa 60 ký tự".into());
    }
    let cu = if id.is_empty() {
        None
    } else {
        match Uuid::parse_str(id) {
            Ok(id) => match mot(pool, id).await? {
                Some(h) => Some(h),
                None => return loi("Không tìm thấy danh sách".into()),
            },
            Err(_) => return loi("Mã danh sách không hợp lệ".into()),
        }
    };
    let (them, tim_goc) = match gop_cot(cu.as_ref().map_or(&[], |h| &h.them), cot) {
        Ok(v) => v,
        Err(m) => return loi(m),
    };
    let mut tx = pool.begin().await?;
    let r: Result<Uuid, sqlx::Error> = match &cu {
        None => sqlx::query_scalar("INSERT INTO dlc_danh_sach (ten, cot_them, tim_goc) VALUES ($1, $2, $3) RETURNING id"),
        Some(_) => sqlx::query_scalar("UPDATE dlc_danh_sach SET ten = $1, cot_them = $2, tim_goc = $3 WHERE id = $4 RETURNING id"),
    }
    .bind(&ten)
    .bind(Json(&them))
    .bind(&tim_goc)
    .bind(cu.as_ref().map(|h| h.id))
    .fetch_one(&mut *tx)
    .await;
    let ds = match r {
        Ok(id) => id,
        Err(e) if e.as_database_error().is_some_and(|d| d.is_unique_violation()) => return loi(format!("Đã có danh sách \"{ten}\"")),
        Err(e) => return Err(e),
    };
    let moi = Hang { id: ds, ten: ten.clone(), them, tim_goc };
    let ten_cot = |h: &Hang| h.cot().iter().map(|c| c.ten.clone()).collect::<Vec<_>>();
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'common_data', $2, $3, $4, $5, $6)",
    )
    .bind(actor)
    .bind(ds)
    .bind(if cu.is_some() { "UPDATE" } else { "CREATE" })
    .bind(format!("{} danh sách dùng chung {ten}", if cu.is_some() { "Sửa" } else { "Tạo" }))
    .bind(cu.as_ref().map(|h| json!({ "ten": h.ten, "cot": ten_cot(h) })))
    .bind(json!({ "ten": ten, "cot": ten_cot(&moi) }))
    .execute(&mut *tx)
    .await?;

    // Đổi cột "Dùng để tìm": tính lại chữ tìm kiếm của mọi mục
    let khoa = |h: &Hang| h.cot().into_iter().filter(|c| c.tim).map(|c| c.key).collect::<Vec<_>>();
    if let Some(h) = cu.as_ref().filter(|h| khoa(h) != khoa(&moi)) {
        let w = match routing::writer_with(NHOM, pool) {
            Ok(w) => w,
            Err(m) => return loi(m),
        };
        sqlx::query(&format!("UPDATE dlc_muc m SET tim = {} WHERE m.danh_sach_id = $1", cot_tim(&moi.cot(), "m"))).bind(h.id).execute(&w.pool).await?;
    }
    tx.commit().await?;
    Ok(MutationResult { ok: true, message: format!("Đã {} danh sách {ten}", if cu.is_some() { "lưu" } else { "tạo" }), code: ds.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::du_lieu_chung::Kieu;

    fn rieng(key: &str, ten: &str, kieu: Kieu) -> Cot {
        Cot { key: key.into(), ten: ten.into(), kieu, ..Default::default() }
    }

    #[test]
    fn them_bo_cot_rieng_khong_dung_lai_khoa() {
        let mut m = cot_goc(None);
        m.extend([rieng("", "Đơn vị tính", Kieu::Chu), rieng("", " Số  lượng ", Kieu::So)]);
        let (them, tim) = gop_cot(&[], m).unwrap();
        assert_eq!(them.iter().map(|c| (c.key.as_str(), c.ten.as_str())).collect::<Vec<_>>(), [("c1", "Đơn vị tính"), ("c2", "Số lượng")]);
        assert_eq!(tim, ["ma", "ma_cty", "ten", "model", "vi_tri"]);
        // bỏ c2, thêm cột mới: c2 còn trong database nhưng không dùng nữa, cột mới là c3
        let mut m = cot_goc(None);
        m.extend([rieng("c1", "ĐVT", Kieu::Chu), rieng("", "Hạn dùng", Kieu::Ngay)]);
        let (them, _) = gop_cot(&them, m).unwrap();
        assert_eq!(them.iter().map(|c| (c.key.as_str(), c.bo)).collect::<Vec<_>>(), [("c1", false), ("c3", false), ("c2", true)]);
        let h = Hang { id: Uuid::nil(), ten: String::new(), them, tim_goc: vec!["ten".into()] };
        assert_eq!(h.cot().len(), 11);
    }

    #[test]
    fn tu_choi_cot_sai() {
        let thu = |cu: &[Cot], c: Cot| {
            let mut m = cot_goc(None);
            m.push(c);
            gop_cot(cu, m).unwrap_err()
        };
        assert!(thu(&[], rieng("", "tên hạng mục", Kieu::Chu)).contains("đã có"));
        assert!(thu(&[], rieng("", " ", Kieu::Chu)).contains("để trống"));
        assert!(thu(&[], rieng("c1'; DROP", "X", Kieu::Chu)).contains("mở lại"), "khóa lạ không được vào câu SQL");
        assert!(thu(&[rieng("c1", "X", Kieu::Chu)], rieng("c1", "X", Kieu::So)).contains("không đổi kiểu"));
        assert!(gop_cot(&[], cot_goc(Some(&[]))).unwrap_err().contains("ít nhất một cột"));
    }

    #[test]
    fn bieu_thuc_tim() {
        let mut c = cot_goc(Some(&["ma".into(), "ngay".into()]));
        c.push(Cot { tim: true, ..rieng("c1", "X", Kieu::Chu) });
        let s = cot_tim(&c, "m");
        assert!(s.contains("m.ma, to_char(m.ngay, 'DD/MM/YYYY'), m.them->>'c1'"), "{s}");
        assert_eq!(cot_tim(&cot_goc(Some(&[])), "m"), "''");
    }
}
