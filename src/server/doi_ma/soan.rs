//! Bảng đang soạn: mỗi người một bảng, chưa đụng tới thiết bị nào cho tới khi bấm đổi (`chay`).

use std::collections::{HashMap, HashSet};

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::kiem::{self, Doi, Tb};
use crate::components::ui::text_fold::fold;
use crate::server::chuyen_doi::tinh::Nguon;
use crate::server::databases::lookup::{BAO_TRI, SUA_CHUA, THIET_BI};
use crate::server::databases::routing;
use crate::server::ma_thiet_bi::{self, BangMa};
use crate::tool::kieu::KetQua;
use crate::tool::kieu_doi_ma::{DongDoi, LocDoi, TrangDoi, MOI_TRANG};

/// Mọi thứ cần để kiểm tra một bảng đang soạn.
pub struct Bo {
    pub ds: Vec<Tb>,
    pub nhap: HashMap<Uuid, (String, String)>,
    pub doi: Vec<Doi>,
    pub loi: HashMap<Uuid, String>,
    pub bang: BangMa,
    /// ID đã ẩn hoặc chỉ có trong lịch sử, chữ in hoa
    pub la: HashSet<String>,
}

pub async fn doc(main: &PgPool, nguoi: Uuid) -> Result<Bo, sqlx::Error> {
    let kho = routing::pool_or(THIET_BI, main);
    type Dong = (Uuid, String, String, String, Option<String>);
    let ds = sqlx::query_as::<_, Dong>(
        "SELECT e.id, e.code, e.name, g.name, e.location FROM equipment e JOIN equipment_groups g ON g.id = e.group_id WHERE e.deleted_at IS NULL ORDER BY e.code",
    )
    .fetch_all(&kho);
    let an = sqlx::query_scalar::<_, String>("SELECT DISTINCT upper(code) FROM equipment WHERE deleted_at IS NOT NULL").fetch_all(&kho);
    let (kho_bt, kho_sc) = (routing::pool_or(BAO_TRI, main), routing::pool_or(SUA_CHUA, main));
    let bt = sqlx::query_scalar::<_, String>("SELECT DISTINCT upper(equipment_code) FROM maintenance_log_entries").fetch_all(&kho_bt);
    let sc = sqlx::query_scalar::<_, String>("SELECT DISTINCT upper(equipment_code) FROM repair_log_entries WHERE equipment_code IS NOT NULL").fetch_all(&kho_sc);
    let nhap = sqlx::query_as::<_, (Uuid, String, String)>("SELECT thiet_bi_id, ma_moi, ten_moi FROM doi_ma_nhap WHERE nguoi_id = $1").bind(nguoi).fetch_all(main);
    let (ds, an, bt, sc, nhap, bang) = tokio::try_join!(ds, an, bt, sc, nhap, BangMa::doc(main))?;
    let ds: Vec<Tb> = ds.into_iter().map(|(id, ma, ten, nhom, vi_tri)| Tb { id, ma, ten, nhom, vi_tri: vi_tri.unwrap_or_default() }).collect();
    let dang: HashSet<String> = ds.iter().map(|t| t.ma.to_uppercase()).collect();
    let la: HashSet<String> = an.into_iter().chain(bt).chain(sc).filter(|m| !dang.contains(m)).collect();
    let nhap: HashMap<Uuid, (String, String)> = nhap.into_iter().map(|(id, m, t)| (id, (m, t))).collect();
    let doi: Vec<Doi> = ds.iter().filter_map(|t| nhap.get(&t.id).and_then(|n| kiem::doi_cua(t, &n.0, &n.1))).collect();
    let loi = kiem::loi(&ds, &doi, &bang, &la);
    Ok(Bo { ds, nhap, doi, loi, bang, la })
}

fn hop(t: &Tb, tim: &str, nhom: &str) -> bool {
    (nhom.is_empty() || t.nhom == nhom) && (tim.is_empty() || [&t.ma, &t.ten, &t.vi_tri].iter().any(|s| fold(s).contains(tim)))
}

/// Các dòng theo bộ lọc, cả bảng (để xuất file) hoặc một trang.
fn cac_dong(b: &Bo, l: &LocDoi) -> (Vec<DongDoi>, HashMap<Uuid, String>) {
    let nhac = kiem::nhac(&b.ds, &b.doi);
    let doi: HashSet<Uuid> = b.doi.iter().map(|d| d.id).collect();
    let tim = fold(l.tim.trim());
    let dong = b
        .ds
        .iter()
        .filter(|t| hop(t, &tim, &l.nhom))
        .filter(|t| match l.xem.as_str() {
            "doi" => doi.contains(&t.id),
            "loi" => b.loi.contains_key(&t.id),
            "nhac" => nhac.contains_key(&t.id),
            _ => true,
        })
        .map(|t| {
            let (ma_moi, ten_moi) = b.nhap.get(&t.id).cloned().unwrap_or_default();
            let lay = |m: &HashMap<Uuid, String>| m.get(&t.id).cloned().unwrap_or_default();
            DongDoi { id: t.id.to_string(), ma: t.ma.clone(), ten: t.ten.clone(), nhom: t.nhom.clone(), vi_tri: t.vi_tri.clone(), ma_moi, ten_moi, loi: lay(&b.loi), nhac: lay(&nhac) }
        })
        .collect();
    (dong, nhac)
}

pub async fn trang(main: &PgPool, nguoi: Uuid, l: &LocDoi) -> Result<TrangDoi, sqlx::Error> {
    let (b, do_dang) = tokio::try_join!(doc(main, nguoi), ma_thiet_bi::dang_do(main))?;
    let (dong, nhac) = cac_dong(&b, l);
    let mut nhom: Vec<String> = b.ds.iter().map(|t| t.nhom.clone()).collect();
    nhom.sort();
    nhom.dedup();
    Ok(TrangDoi {
        tong: dong.len(),
        dong: dong.into_iter().skip(l.trang.max(1).saturating_sub(1).saturating_mul(MOI_TRANG)).take(MOI_TRANG).collect(),
        tat_ca: b.ds.len(),
        so_doi: b.doi.len(),
        so_loi: b.loi.len(),
        so_nhac: nhac.len(),
        nhom,
        do_dang,
    })
}

/// Bảng để tải về, sửa bằng Excel rồi đưa lại.
pub async fn het_dong(main: &PgPool, nguoi: Uuid) -> Result<Vec<DongDoi>, sqlx::Error> {
    Ok(cac_dong(&doc(main, nguoi).await?, &LocDoi::default()).0)
}

async fn ghi(main: &PgPool, nguoi: Uuid, ds: &[(Uuid, String, String)]) -> Result<(), sqlx::Error> {
    let id: Vec<Uuid> = ds.iter().map(|d| d.0).collect();
    let ma: Vec<&str> = ds.iter().map(|d| d.1.as_str()).collect();
    let ten: Vec<&str> = ds.iter().map(|d| d.2.as_str()).collect();
    let mut tx = main.begin().await?;
    sqlx::query(
        "INSERT INTO doi_ma_nhap (nguoi_id, thiet_bi_id, ma_moi, ten_moi) SELECT $1, * FROM UNNEST($2::uuid[], $3::text[], $4::text[]) \
         ON CONFLICT (nguoi_id, thiet_bi_id) DO UPDATE SET ma_moi = EXCLUDED.ma_moi, ten_moi = EXCLUDED.ten_moi",
    )
    .bind(nguoi)
    .bind(&id)
    .bind(&ma)
    .bind(&ten)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM doi_ma_nhap WHERE nguoi_id = $1 AND ma_moi = '' AND ten_moi = ''").bind(nguoi).execute(&mut *tx).await?;
    tx.commit().await
}

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect()
}

/// Sửa một dòng. Ô rỗng = giữ nguyên.
pub async fn sua(main: &PgPool, nguoi: Uuid, id: &str, ma_moi: &str, ten_moi: &str) -> Result<KetQua, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(KetQua::loi("Không tìm thấy thiết bị này.")) };
    ghi(main, nguoi, &[(id, gon(ma_moi).to_uppercase(), gon(ten_moi))]).await?;
    Ok(KetQua { ok: true, ..Default::default() })
}

pub async fn bo_het(main: &PgPool, nguoi: Uuid) -> Result<KetQua, sqlx::Error> {
    sqlx::query("DELETE FROM doi_ma_nhap WHERE nguoi_id = $1").bind(nguoi).execute(main).await?;
    Ok(KetQua { ok: true, message: "Đã bỏ bảng đang soạn.".into(), ..Default::default() })
}

/// Điền ID gợi ý cho các dòng theo bộ lọc mà ô ID mới còn trống.
pub async fn goi_y(main: &PgPool, nguoi: Uuid, l: &LocDoi) -> Result<KetQua, sqlx::Error> {
    let b = doc(main, nguoi).await?;
    let co: HashSet<String> = cac_dong(&b, l).0.into_iter().filter(|d| d.ma_moi.is_empty()).map(|d| d.id).collect();
    let chon: Vec<&Tb> = b.ds.iter().filter(|t| co.contains(&t.id.to_string())).collect();
    let mut da_co: Vec<String> = b.ds.iter().flat_map(|t| b.bang.moi_ma(&t.ma)).collect();
    da_co.extend(b.nhap.values().map(|n| n.0.clone()));
    da_co.extend(b.la.iter().cloned());
    let moi: Vec<(Uuid, String, String)> =
        kiem::goi_y(&chon, da_co, &b.bang).into_iter().map(|(id, ma)| (id, ma, b.nhap.get(&id).map(|n| n.1.clone()).unwrap_or_default())).collect();
    ghi(main, nguoi, &moi).await?;
    Ok(KetQua { ok: true, message: if moi.is_empty() { "Không còn dòng nào cần gợi ý.".into() } else { format!("Đã gợi ý ID cho {} thiết bị.", moi.len()) }, ..Default::default() })
}

/// Bảng 3 cột ID cũ, ID mới, Tên mới đưa vào từ Excel hoặc Google Sheet. Dòng có trong bảng thì thay dòng đang soạn.
pub async fn nhan(main: &PgPool, nguoi: Uuid, n: &Nguon) -> Result<KetQua, sqlx::Error> {
    let tim = |r: &[String], ten: &[&str]| r.iter().position(|c| ten.contains(&fold(c.trim()).as_str()));
    let dau = n.luoi.iter().take(20).enumerate().find_map(|(i, r)| Some((i, tim(r, &["id cu", "ma cu"])?, tim(r, &["id moi", "ma moi"]), tim(r, &["ten moi"]))));
    let Some((i, cu, moi, ten)) = dau.filter(|d| d.2.is_some() || d.3.is_some()) else {
        return Ok(KetQua::loi("Bảng phải có cột “ID cũ” và ít nhất một cột “ID mới” hoặc “Tên mới”."));
    };
    let (b, mut ra) = (doc(main, nguoi).await?, HashMap::<Uuid, (usize, String, String)>::new());
    let theo: HashMap<String, Uuid> = b.ds.iter().map(|t| (t.ma.to_uppercase(), t.id)).collect();
    let mut sai = Vec::new();
    for (k, r) in n.luoi.iter().enumerate().skip(i + 1) {
        let o = |c: Option<usize>| c.and_then(|c| r.get(c)).map(|s| gon(s)).unwrap_or_default();
        let (ma, ma_moi, ten_moi) = (o(Some(cu)), o(moi).to_uppercase(), o(ten));
        if ma_moi.is_empty() && ten_moi.is_empty() {
            continue;
        }
        let Some(id) = theo.get(&b.bang.nay(&ma).to_uppercase()) else {
            sai.push(if ma.is_empty() { format!("dòng {}: thiếu ID cũ", k + 1) } else { format!("dòng {}: không có thiết bị {ma}", k + 1) });
            continue;
        };
        if let Some(t) = ra.get(id) {
            sai.push(format!("dòng {}: {ma} đã có ở dòng {}", k + 1, t.0));
            continue;
        }
        ra.insert(*id, (k + 1, ma_moi, ten_moi));
    }
    if ra.is_empty() && sai.is_empty() {
        return Ok(KetQua::loi("Bảng này chưa có dòng nào có ID mới hoặc tên mới."));
    }
    let ds: Vec<(Uuid, String, String)> = ra.into_iter().map(|(id, (_, m, t))| (id, m, t)).collect();
    ghi(main, nguoi, &ds).await?;
    let nhan = format!("Đã nhận {} thiết bị.", ds.len());
    if sai.is_empty() {
        return Ok(KetQua { ok: true, message: nhan, ..Default::default() });
    }
    let them = if sai.len() > 5 { format!("; và {} dòng khác", sai.len() - 5) } else { String::new() };
    Ok(KetQua { ok: true, message: format!("{nhan} Bỏ qua {} dòng: {}{them}.", sai.len(), sai[..sai.len().min(5)].join("; ")), ..Default::default() })
}
