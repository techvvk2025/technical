//! LOGIC ô 13 "Nhóm thiết bị" và "Có trong kho" tự đếm (người dùng chọn 1a 2b 3a 4a, 22/12/2026;
//! `docs/giao-dien/task-ccdc-cai-dat.md` mục cuối).
//! - 1a: nhóm = Nhóm thiết bị của Danh sách thiết bị (`equipment_groups`, nhóm dữ liệu `thiet_bi`). Bảng đó có thể ở
//!   database khác Kho CC-DC nên đọc riêng qua `routing::pool_or(THIET_BI)` rồi ghép trong app (không câu lệnh chéo).
//! - 2b: mỗi nhóm có phần mã nhóm trong ID thiết bị (thay `CH`). Đưa thiết bị vào nhóm hoặc sửa mã nhóm có hiệu lực ngay
//!   cho kiểu đếm và Có trong kho; riêng ID chỉ đổi khi admin xác nhận từng ID (`xac_nhan_doi_ma`).
//! - 3a: kiểu đếm A/B theo nhóm; chưa có nhóm = B.
//! - 4a: kiểu B đã có nhóm: Có trong kho = số thiết bị trong Danh sách thiết bị cùng nhóm, cùng tên (so bằng
//!   `matching::fold`), trừ thiết bị đã ngưng sử dụng hoặc đã xóa. Đếm bằng MỘT câu GROUP BY cho mọi nhóm cần đếm.

use std::collections::HashMap;

use serde_json::json;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, Transaction};

use super::super::matching::fold;
use super::du_lieu::{db, uuid, Doi};
use super::ma::{so_tiep, NHOM_TAM};
use super::quyen::{Quyen, KHONG_SUA};
use super::tinh::ThietBi;
use crate::event_visual::api::ccdc::{DoiMaCcdc, NhomCcdc};

pub const CHI_ADMIN: &str = "Chỉ admin xác nhận đổi ID thiết bị.";

/// Một nhóm của Danh sách thiết bị (`equipment_groups`).
#[derive(Clone, Debug, PartialEq)]
pub struct NhomDs {
    pub id: Uuid,
    pub ten: String,
}

/// Cài đặt đã lưu của một nhóm (`ccdc_nhom`).
#[derive(Clone, Debug, PartialEq)]
pub struct NhomLuu {
    pub ma: String,
    pub kieu_a: bool,
    /// Từ khóa BEO (4a, 24/12/2026)
    pub tu_khoa: Vec<String>,
}

// ------------------------------------------------------------------ hàm thuần (test ở cuối file)

/// Mã nhóm app đặt sẵn: chữ cái đầu mỗi chữ, bỏ dấu, Đ thành D (Âm thanh → AT, Ánh sáng → AS). Tên một chữ lấy 2 chữ
/// cái đầu (Điện → DI). Trùng `CH` (dành cho thiết bị chưa có nhóm) thì thêm số 2.
pub fn ma_nhom_mac_dinh(ten: &str) -> String {
    let chu: Vec<String> =
        fold(ten).split_whitespace().map(|w| w.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>()).filter(|w| !w.is_empty()).collect();
    let s: String = match chu.as_slice() {
        [] => String::new(),
        [mot] => mot.chars().take(2).collect(),
        nhieu => nhieu.iter().filter_map(|w| w.chars().next()).take(8).collect(),
    };
    match s.as_str() {
        "" => "NH".to_string(),
        NHOM_TAM => format!("{NHOM_TAM}2"),
        _ => s,
    }
}

/// Mã nhóm người dùng nhập: bỏ dấu, chữ in hoa, chỉ giữ chữ và số; 1–8 ký tự, khác `CH`.
pub fn ma_nhom_nhap(s: &str) -> Result<String, String> {
    let m: String = fold(s).chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if m.is_empty() || m.len() > 8 {
        Err("mã nhóm gồm 1–8 chữ cái hoặc số.".to_string())
    } else if m == NHOM_TAM {
        Err(format!("mã \"{NHOM_TAM}\" dành cho thiết bị chưa có nhóm, chọn mã khác."))
    } else {
        Ok(m)
    }
}

/// Từ khóa BEO người dùng nhập, cách nhau dấu phẩy: bỏ khoảng trắng thừa, bỏ từ trùng (so bỏ dấu).
pub fn tu_khoa_nhap(s: &str) -> Result<Vec<String>, String> {
    let mut ra: Vec<String> = Vec::new();
    for k in s.split([',', ';', '\n']).map(|k| k.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|k| !k.is_empty()) {
        let f = fold(&k);
        if f.is_empty() {
            return Err(format!("từ khóa \"{k}\" không có chữ hay số."));
        }
        if k.chars().count() > 60 {
            return Err("mỗi từ khóa dài tối đa 60 ký tự.".to_string());
        }
        if !ra.iter().any(|x| fold(x) == f) {
            ra.push(k);
        }
    }
    if ra.len() > 50 {
        return Err("tối đa 50 từ khóa.".to_string());
    }
    Ok(ra)
}

/// Phần nhóm của ID (`KT-CH-LF-00001` → `CH`).
pub fn phan_nhom(ma: &str) -> Option<&str> {
    ma.split('-').nth(1)
}

/// ID mới khi đổi phần nhóm: giữ bộ phận, phần tên và 5 số; ID đó đã có thì lấy số tiếp theo của phần chữ mới.
pub fn ma_theo_nhom(ma_cu: &str, nhom: &str, da_co: &[String]) -> String {
    let p: Vec<&str> = ma_cu.splitn(4, '-').collect();
    let [bp, _, ten, so] = p.as_slice() else { return ma_cu.to_string() };
    let prefix = format!("{bp}-{nhom}-{ten}");
    let thu = format!("{prefix}-{so}");
    if da_co.contains(&thu) {
        so_tiep(&prefix, da_co)
    } else {
        thu
    }
}

/// Phần nhóm đúng của thiết bị: nhóm đã lưu cài đặt → mã đã lưu; nhóm chưa lưu → mã đặt sẵn theo tên; chưa có nhóm →
/// `CH`. None = nhóm không còn trong Danh sách thiết bị (giữ nguyên ID).
pub fn ma_nhom_dung(nhom_id: Option<Uuid>, luu: &HashMap<Uuid, NhomLuu>, ds: &[NhomDs]) -> Option<String> {
    let Some(id) = nhom_id else { return Some(NHOM_TAM.to_string()) };
    luu.get(&id).map(|n| n.ma.clone()).or_else(|| ds.iter().find(|n| n.id == id).map(|n| ma_nhom_mac_dinh(&n.ten)))
}

/// Gộp số đếm (nhóm, tên trong Danh sách thiết bị, số cái) theo (nhóm, tên đã `fold`): "Loa Full" và "loa  full" là một.
pub fn gop_dem(rows: Vec<(Uuid, String, i64)>) -> HashMap<(Uuid, String), i32> {
    let mut m: HashMap<(Uuid, String), i32> = HashMap::new();
    for (g, ten, n) in rows {
        *m.entry((g, fold(&ten))).or_default() += i32::try_from(n).unwrap_or(i32::MAX);
    }
    m
}

/// Thay "Có trong kho" của thiết bị tự đếm (kiểu B đã có nhóm) bằng số đếm; không có thiết bị nào khớp thì 0.
pub fn ap_dem(tb: &mut [ThietBi], dem: &HashMap<(Uuid, String), i32>) {
    for x in tb.iter_mut() {
        if let (true, Some(g)) = (x.tu_dem(), x.nhom_id) {
            x.co_trong_kho = dem.get(&(g, fold(&x.ten))).copied().unwrap_or(0);
        }
    }
}

/// Các ID chờ đổi theo thứ tự `rows` (an_id, tên, ID, nhóm): (an_id, tên, ID cũ, ID mới). ID mới tính lần lượt, dòng
/// sau thấy ID dòng trước đã lấy, nên xem trước và lúc admin xác nhận ra cùng kết quả.
pub fn doi_ma(rows: &[(Uuid, String, String, Option<Uuid>)], luu: &HashMap<Uuid, NhomLuu>, ds: &[NhomDs]) -> Vec<(Uuid, String, String, String)> {
    let mut da_co: Vec<String> = rows.iter().map(|r| r.2.clone()).collect();
    let mut out = Vec::new();
    for (id, ten, ma, nhom) in rows {
        let Some(dung) = ma_nhom_dung(*nhom, luu, ds) else { continue };
        if phan_nhom(ma) == Some(dung.as_str()) {
            continue;
        }
        let moi = ma_theo_nhom(ma, &dung, &da_co);
        if moi == *ma {
            continue;
        }
        da_co.retain(|m| m != ma);
        da_co.push(moi.clone());
        out.push((*id, ten.clone(), ma.clone(), moi));
    }
    out
}

// ------------------------------------------------------------------ đọc

/// Nhóm của Danh sách thiết bị (`ds_pool` = database đang giữ nhóm dữ liệu `thiet_bi`).
pub async fn nhom_ds(ds_pool: &PgPool) -> Result<Vec<NhomDs>, sqlx::Error> {
    let rows: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM equipment_groups ORDER BY name").fetch_all(ds_pool).await?;
    Ok(rows.into_iter().map(|(id, ten)| NhomDs { id, ten }).collect())
}

/// Cài đặt nhóm đã lưu (database Kho CC-DC).
pub async fn nhom_luu(kho: &PgPool) -> Result<HashMap<Uuid, NhomLuu>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String, Vec<String>)> = sqlx::query_as("SELECT nhom_id, ma, kieu_dem, tu_khoa FROM ccdc_nhom").fetch_all(kho).await?;
    Ok(rows.into_iter().map(|(id, ma, k, tu_khoa)| (id, NhomLuu { ma, kieu_a: k == "A", tu_khoa })).collect())
}

/// 4a: thay Có trong kho của thiết bị tự đếm bằng số thiết bị đang dùng trong Danh sách thiết bị (một câu lệnh, chỉ
/// đọc các nhóm cần đếm, đã gộp theo tên ở database).
pub async fn ap_co_trong_kho(tb: &mut [ThietBi], ds_pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut nhom: Vec<Uuid> = tb.iter().filter(|x| x.tu_dem()).filter_map(|x| x.nhom_id).collect();
    if nhom.is_empty() {
        return Ok(());
    }
    nhom.sort();
    nhom.dedup();
    let rows: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "SELECT group_id, name, count(*) FROM equipment \
         WHERE group_id = ANY($1) AND deleted_at IS NULL AND out_of_service_at IS NULL GROUP BY group_id, name",
    )
    .bind(&nhom)
    .fetch_all(ds_pool)
    .await?;
    ap_dem(tb, &gop_dem(rows));
    Ok(())
}

/// Khung ô 13: mọi nhóm của Danh sách thiết bị, mã (đã lưu hoặc đặt sẵn), kiểu đếm, thiết bị người này xem được.
pub fn api_nhom(ds: &[NhomDs], luu: &HashMap<Uuid, NhomLuu>, tb: &[ThietBi], q: &Quyen) -> Vec<NhomCcdc> {
    ds.iter()
        .map(|n| {
            let l = luu.get(&n.id);
            NhomCcdc {
                id: n.id.to_string(),
                ten: n.ten.clone(),
                ma: l.map(|l| l.ma.clone()).unwrap_or_else(|| ma_nhom_mac_dinh(&n.ten)),
                kieu_dem: if l.is_some_and(|l| l.kieu_a) { "A" } else { "B" }.to_string(),
                tu_khoa: l.map(|l| l.tu_khoa.join(", ")).unwrap_or_default(),
                thiet_bi: tb.iter().filter(|x| x.nhom_id == Some(n.id) && q.xem_ma(&x.bo_phan)).map(|x| x.an_id.to_string()).collect(),
            }
        })
        .collect()
}

type TbMa = (Uuid, String, String, Option<Uuid>, String);

async fn tb_ma(kho: &mut sqlx::PgConnection) -> Result<Vec<TbMa>, sqlx::Error> {
    sqlx::query_as("SELECT an_id, ten, ma, nhom_id, bo_phan FROM ccdc_thiet_bi ORDER BY stt, lower(ten), an_id").fetch_all(kho).await
}

fn bo_bo_phan(rows: &[TbMa]) -> Vec<(Uuid, String, String, Option<Uuid>)> {
    rows.iter().map(|(a, t, m, n, _)| (*a, t.clone(), m.clone(), *n)).collect()
}

/// Danh sách ID chờ admin xác nhận đổi (thiết bị người này xem được).
pub async fn cho_doi_ma(kho: &PgPool, luu: &HashMap<Uuid, NhomLuu>, ds: &[NhomDs], q: &Quyen) -> Result<Vec<DoiMaCcdc>, sqlx::Error> {
    let mut c = kho.acquire().await?;
    let rows = tb_ma(&mut *c).await?;
    let bp: HashMap<Uuid, &str> = rows.iter().map(|r| (r.0, r.4.as_str())).collect();
    Ok(doi_ma(&bo_bo_phan(&rows), luu, ds)
        .into_iter()
        .filter(|(id, ..)| bp.get(id).is_some_and(|b| q.xem_ma(b)))
        .map(|(id, ten, ma_cu, ma_moi)| DoiMaCcdc { id: id.to_string(), ten, ma_cu, ma_moi })
        .collect())
}

// ------------------------------------------------------------------ ghi (trong giao dịch của `mod::ghi`)

async fn luu_tx(tx: &mut Transaction<'_, Postgres>) -> Result<HashMap<Uuid, NhomLuu>, String> {
    let rows: Vec<(Uuid, String, String, Vec<String>)> = sqlx::query_as("SELECT nhom_id, ma, kieu_dem, tu_khoa FROM ccdc_nhom").fetch_all(&mut **tx).await.map_err(db)?;
    Ok(rows.into_iter().map(|(id, ma, k, tu_khoa)| (id, NhomLuu { ma, kieu_a: k == "A", tu_khoa })).collect())
}

/// Lưu khung ô 13. Mã nhóm, kiểu đếm (dùng chung mọi bộ phận, như bảng Sảnh): admin hoặc người sửa được bộ phận mình.
/// Thiết bị: chỉ đổi nhóm của thiết bị thuộc bộ phận người này sửa được; thiết bị khác giữ nguyên. ID không đổi ở đây.
pub async fn luu_nhom(tx: &mut Transaction<'_, Postgres>, q: &Quyen, ds: &[NhomDs], dong: &[NhomCcdc]) -> Result<Vec<Doi>, String> {
    if !q.sua_sanh() {
        return Err(KHONG_SUA.to_string());
    }
    sqlx::query("LOCK TABLE ccdc_nhom IN SHARE ROW EXCLUSIVE MODE").execute(&mut **tx).await.map_err(db)?;
    let luu = luu_tx(tx).await?;
    let mut thuoc: HashMap<Uuid, Uuid> = HashMap::new();
    let mut doi = Vec::new();
    for d in dong {
        let Some(n) = uuid(&d.id)?.and_then(|id| ds.iter().find(|n| n.id == id)) else {
            return Err("Có nhóm không còn trong Danh sách thiết bị, tải lại trang rồi thử lại.".to_string());
        };
        let ma = ma_nhom_nhap(&d.ma).map_err(|e| format!("Nhóm \"{}\": {e}", n.ten))?;
        let kieu_a = match d.kieu_dem.as_str() {
            "A" => true,
            "B" => false,
            _ => return Err(format!("Nhóm \"{}\": kiểu đếm là A hoặc B.", n.ten)),
        };
        let tu_khoa = tu_khoa_nhap(&d.tu_khoa).map_err(|e| format!("Nhóm \"{}\": {e}", n.ten))?;
        for t in &d.thiet_bi {
            let Some(tid) = uuid(t)? else { continue };
            if thuoc.insert(tid, n.id).is_some() {
                return Err("Một thiết bị chỉ thuộc một nhóm.".to_string());
            }
        }
        let cu = luu.get(&n.id);
        let can_dong = cu.is_some() || ma != ma_nhom_mac_dinh(&n.ten) || kieu_a || !d.thiet_bi.is_empty() || !tu_khoa.is_empty();
        if !can_dong || cu == Some(&NhomLuu { ma: ma.clone(), kieu_a, tu_khoa: tu_khoa.clone() }) {
            continue;
        }
        let trung: Option<Uuid> = sqlx::query_scalar("SELECT nhom_id FROM ccdc_nhom WHERE ma = $1 AND nhom_id <> $2")
            .bind(&ma)
            .bind(n.id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(db)?;
        if let Some(t) = trung {
            let ten = ds.iter().find(|x| x.id == t).map(|x| x.ten.as_str()).unwrap_or("khác");
            return Err(format!("Mã nhóm \"{ma}\" trùng với nhóm \"{ten}\", sửa lại mã."));
        }
        let kieu = if kieu_a { "A" } else { "B" };
        sqlx::query(
            "INSERT INTO ccdc_nhom (nhom_id, ma, kieu_dem, tu_khoa) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (nhom_id) DO UPDATE SET ma = EXCLUDED.ma, kieu_dem = EXCLUDED.kieu_dem, tu_khoa = EXCLUDED.tu_khoa, updated_at = now()",
        )
        .bind(n.id)
        .bind(&ma)
        .bind(kieu)
        .bind(&tu_khoa)
        .execute(&mut **tx)
        .await
        .map_err(db)?;
        doi.push(Doi {
            id: Some(n.id),
            action: if cu.is_some() { "UPDATE" } else { "CREATE" },
            summary: format!("CHECKS-CC-DC: lưu nhóm thiết bị \"{}\" (mã {ma}, kiểu đếm {kieu}{})", n.ten, if tu_khoa.is_empty() { String::new() } else { format!(", từ khóa BEO: {}", tu_khoa.join(", ")) }),
            after: json!({ "nhom": n.ten, "ma": [cu.map(|c| c.ma.clone()), ma], "kieu_dem": [cu.map(|c| if c.kieu_a { "A" } else { "B" }), kieu], "tu_khoa": [cu.map(|c| c.tu_khoa.clone()), Some(tu_khoa)] }),
        });
    }

    let rows: Vec<(Uuid, String, String, Option<Uuid>)> =
        sqlx::query_as("SELECT an_id, ten, bo_phan, nhom_id FROM ccdc_thiet_bi FOR UPDATE").fetch_all(&mut **tx).await.map_err(db)?;
    let ten_nhom = |id: Option<Uuid>| id.and_then(|i| ds.iter().find(|n| n.id == i)).map(|n| n.ten.clone()).unwrap_or_default();
    for (id, ten, bp, cu) in rows {
        let moi = thuoc.get(&id).copied();
        if moi == cu || !q.sua(&bp) {
            continue;
        }
        sqlx::query("UPDATE ccdc_thiet_bi SET nhom_id = $2, updated_at = now() WHERE an_id = $1").bind(id).bind(moi).execute(&mut **tx).await.map_err(db)?;
        let summary = match moi {
            Some(_) => format!("CHECKS-CC-DC: đưa thiết bị \"{ten}\" vào nhóm \"{}\"", ten_nhom(moi)),
            None => format!("CHECKS-CC-DC: bỏ thiết bị \"{ten}\" khỏi nhóm \"{}\"", ten_nhom(cu)),
        };
        doi.push(Doi { id: Some(id), action: "UPDATE", summary, after: json!({ "nhom": [ten_nhom(cu), ten_nhom(moi)] }) });
    }
    Ok(doi)
}

/// Admin xác nhận đổi ID (quy tắc đổi mã 19/12/2026: admin nào cũng được, không xác nhận thì không đổi). Chỉ đổi các
/// thiết bị trong `ids` còn đang chờ; liên kết nối bằng `an_id` nên chỉ sửa cột `ma`.
pub async fn xac_nhan_doi_ma(tx: &mut Transaction<'_, Postgres>, q: &Quyen, ds: &[NhomDs], ids: &[String]) -> Result<Vec<Doi>, String> {
    if !q.admin {
        return Err(CHI_ADMIN.to_string());
    }
    let mut chon = Vec::new();
    for s in ids {
        if let Some(id) = uuid(s)? {
            chon.push(id);
        }
    }
    sqlx::query("LOCK TABLE ccdc_thiet_bi IN SHARE ROW EXCLUSIVE MODE").execute(&mut **tx).await.map_err(db)?;
    let luu = luu_tx(tx).await?;
    let rows = tb_ma(&mut **tx).await.map_err(db)?;
    // Chỉ các dòng được chọn (thứ tự như danh sách xem trước); dòng không chọn vẫn giữ ID cũ trong danh sách đã có.
    let mut da_co: Vec<String> = rows.iter().map(|r| r.2.clone()).collect();
    let mut doi = Vec::new();
    for (id, ten, ma, nhom, _) in rows.iter().filter(|r| chon.contains(&r.0)) {
        let Some(dung) = ma_nhom_dung(*nhom, &luu, ds) else { continue };
        if phan_nhom(ma) == Some(dung.as_str()) {
            continue;
        }
        let moi = ma_theo_nhom(ma, &dung, &da_co);
        sqlx::query("UPDATE ccdc_thiet_bi SET ma = $2, updated_at = now() WHERE an_id = $1").bind(id).bind(&moi).execute(&mut **tx).await.map_err(db)?;
        da_co.retain(|m| m != ma);
        da_co.push(moi.clone());
        doi.push(Doi {
            id: Some(*id),
            action: "UPDATE",
            summary: format!("CHECKS-CC-DC: đổi ID thiết bị \"{ten}\" {ma} → {moi} (admin xác nhận)"),
            after: json!({ "ma": [ma, moi] }),
        });
    }
    if doi.is_empty() {
        return Err("Không có ID nào cần đổi, tải lại trang rồi thử lại.".to_string());
    }
    Ok(doi)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn ma_nhom_dat_san_theo_quy_tac() {
        assert_eq!(ma_nhom_mac_dinh("ÂM THANH"), "AT");
        assert_eq!(ma_nhom_mac_dinh("Ánh sáng"), "AS");
        assert_eq!(ma_nhom_mac_dinh("ĐIỆN"), "DI");
        assert_eq!(ma_nhom_mac_dinh("Cáp hình"), "CH2");
        assert_eq!(ma_nhom_mac_dinh("  "), "NH");
        assert_eq!(ma_nhom_nhap(" at ").unwrap(), "AT");
        assert_eq!(ma_nhom_nhap("Âm-1").unwrap(), "AM1");
        assert!(ma_nhom_nhap("ch").is_err());
        assert!(ma_nhom_nhap("").is_err());
        assert!(ma_nhom_nhap("ABCDEFGHI").is_err());
    }

    #[test]
    fn doi_phan_nhom_giu_so_tranh_trung() {
        assert_eq!(phan_nhom("KT-CH-LF-00001"), Some("CH"));
        assert_eq!(ma_theo_nhom("KT-CH-LF-00001", "AT", &[]), "KT-AT-LF-00001");
        let da_co = vec!["KT-AT-LF-00001".to_string(), "KT-AT-LF-00004".to_string()];
        assert_eq!(ma_theo_nhom("KT-CH-LF-00001", "AT", &da_co), "KT-AT-LF-00005");
    }

    #[test]
    fn danh_sach_cho_doi_ma() {
        let ds = vec![NhomDs { id: u(1), ten: "ÂM THANH".into() }, NhomDs { id: u(2), ten: "ÁNH SÁNG".into() }];
        let mut luu = HashMap::new();
        luu.insert(u(2), NhomLuu { ma: "DEN".into(), kieu_a: false, tu_khoa: vec![] });
        let rows = vec![
            (u(10), "Loa full".into(), "KT-CH-LF-00001".to_string(), Some(u(1))),
            (u(11), "Loa full 2".into(), "KT-CH-LF-00002".to_string(), Some(u(1))),
            (u(12), "Đèn".into(), "KT-CH-DEN-00001".to_string(), Some(u(2))),
            (u(13), "Micro".into(), "KT-CH-MIC-00001".to_string(), None),
            (u(14), "Cũ".into(), "KT-AT-CU-00001".to_string(), None),
            (u(15), "Mất nhóm".into(), "KT-CH-MN-00001".to_string(), Some(u(99))),
        ];
        let d = doi_ma(&rows, &luu, &ds);
        let moi: Vec<(&str, &str)> = d.iter().map(|x| (x.2.as_str(), x.3.as_str())).collect();
        assert_eq!(
            moi,
            [
                ("KT-CH-LF-00001", "KT-AT-LF-00001"),
                ("KT-CH-LF-00002", "KT-AT-LF-00002"),
                ("KT-CH-DEN-00001", "KT-DEN-DEN-00001"),
                ("KT-AT-CU-00001", "KT-CH-CU-00001"),
            ]
        );
    }

    #[test]
    fn tu_khoa_nhap_gon() {
        assert_eq!(tu_khoa_nhap(" Âm  thanh, loa,LOA ;\nmicro,, ").unwrap(), ["Âm thanh", "loa", "micro"]);
        assert_eq!(tu_khoa_nhap(" , ").unwrap(), Vec::<String>::new());
        assert!(tu_khoa_nhap("loa, ---").unwrap_err().contains("không có chữ"));
    }

    #[test]
    fn dem_cung_nhom_cung_ten_bo_dau() {
        let rows = vec![(u(1), "Loa Full".to_string(), 3), (u(1), "loa  full".to_string(), 2), (u(1), "Loa sub".to_string(), 1), (u(2), "Loa full".to_string(), 7)];
        let dem = gop_dem(rows);
        let tb = |id: u128, ten: &str, nhom: Option<u128>, kieu_a: bool| ThietBi {
            an_id: u(id),
            ten: ten.into(),
            bo_phan: "KT".into(),
            nguon_so: super::super::tinh::NguonSo::TieuChuan,
            co_trong_kho: 9,
            cong_du_phong: false,
            hien: true,
            cach_tinh: None,
            nhom_id: nhom.map(u),
            kieu_a,
            tu_khoa_nhom: vec![],
        };
        let mut ds = vec![tb(10, "LOA FULL", Some(1), false), tb(11, "Loa full", Some(1), true), tb(12, "Loa full", None, false), tb(13, "Đèn", Some(1), false)];
        ap_dem(&mut ds, &dem);
        let kho: Vec<i32> = ds.iter().map(|x| x.co_trong_kho).collect();
        // B có nhóm: đếm (3 + 2); A: nhập tay; chưa có nhóm: nhập tay; không khớp tên: 0
        assert_eq!(kho, [5, 9, 9, 0]);
    }
}
