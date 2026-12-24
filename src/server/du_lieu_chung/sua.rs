//! Thay đổi mục ngay trong app, chỉ với nguồn "Hai chiều": thêm, sửa, xóa, xử lý mã trùng, khôi phục.
//!
//! Luật chung với Bảo trì (`ghi_sheet`): mục mới tự ghi thành dòng cuối Sheet; sửa, xóa chờ Admin duyệt từng dòng. Sửa hiện
//! ngay trong app; xóa thì mục vẫn dùng được tới khi duyệt. Mục còn việc chờ ghi thì lượt đồng bộ không đụng tới.
//! Mọi thay đổi đều giữ bản cũ ở `dlc_cu`.

use std::collections::{BTreeMap, HashSet};

use serde_json::json;
use sqlx::types::{Json, Uuid};
use sqlx::{PgConnection, PgPool};

use super::danh_sach::{cot_tim, Hang};
use super::doc_sheet::doc_nhap;
use super::dong_bo::{doi_tuong, hien, NOI_DUNG, O};
use super::{lich_su, NHOM};
use crate::api::du_lieu_chung::{Cot, MucInput, TraVe, KIND};
use crate::api::equipment::MutationResult;
use crate::server::databases::routing;
use crate::server::ghi_sheet::{self, hang_cho};
use crate::server::sheet_sources::{self, SheetSourceRow};
use crate::server::sync_lock::{self, SyncTarget};

/// Nội dung một mục: khóa cột → giá trị chuẩn.
pub type Noi = BTreeMap<String, Option<String>>;

/// Số mục tối đa của một lần "Trả về trước lần này": mỗi thay đổi là một dòng chờ duyệt.
pub const TRA_VE_TOI_DA: usize = 500;

const DANG_CHO: &str = "('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')";
const BAN: &str = "Dữ liệu chung đang được đồng bộ. Đợi vài giây rồi thử lại.";

pub async fn hai_chieu(pool: &PgPool, source: Uuid) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query_scalar("SELECT hai_chieu FROM dlc_nguon WHERE source_id = $1").bind(source).fetch_optional(pool).await?.unwrap_or(false))
}

/// Khóa của một việc trong hàng chờ: cột nào, mã nào, ở nguồn nào.
pub fn khoa_viec(source: Uuid, cot: &str, ma: &str) -> String {
    format!("{source}|{cot}|{ma}")
}

/// Khóa cột trong `khoa_viec`.
pub fn cot_cua(khoa: &str) -> &str {
    khoa.split('|').nth(1).unwrap_or_default()
}

/// Các mã còn việc chờ ghi của một nguồn (đổi ID: cả ID cũ lẫn ID mới).
pub async fn ma_cho_ghi(pool: &PgPool, source: Uuid) -> Result<Vec<String>, sqlx::Error> {
    Ok(cho_ghi(pool, &[source]).await?.into_iter().map(|c| c.1).collect())
}

/// (nguồn, mã) còn việc chờ ghi.
pub async fn cho_ghi(pool: &PgPool, source: &[Uuid]) -> Result<HashSet<(Uuid, String)>, sqlx::Error> {
    let v: Vec<(Uuid, String, String, String)> =
        sqlx::query_as(&format!("SELECT source_id, ma, khoa, moi FROM sheet_cho_ghi WHERE kind = $1 AND source_id = ANY($2) AND trang_thai IN {DANG_CHO}"))
            .bind(KIND)
            .bind(source)
            .fetch_all(pool)
            .await?;
    let mut kq = HashSet::new();
    for (s, ma, khoa, moi) in v {
        if cot_cua(&khoa) == "ma" {
            kq.insert((s, moi));
        }
        kq.insert((s, ma));
    }
    Ok(kq)
}

/// Một nguồn Hai chiều đã mở để sửa.
pub struct Nguon {
    pub src: SheetSourceRow,
    pub h: Hang,
    pub ghep: BTreeMap<String, String>,
}

impl Nguon {
    /// Các cột sửa được: cột của danh sách có ghép với Sheet.
    pub fn cot(&self) -> Vec<Cot> {
        self.h.cot().into_iter().filter(|c| self.ghep.contains_key(&c.key)).collect()
    }
}

/// `Err` = câu báo.
pub async fn mo_nguon(pool: &PgPool, source: Uuid) -> Result<Result<Nguon, String>, sqlx::Error> {
    let (Some(src), Some((h, ghep))) = (sheet_sources::get(pool, source).await?, super::dong_bo::khai_bao(pool, source).await?) else {
        return Ok(Err("Nguồn của mục này không còn.".into()));
    };
    if !hai_chieu(pool, source).await? {
        return Ok(Err(format!("Nguồn «{}» đang để Chỉ đọc: sửa trên Google Sheet rồi bấm Đồng bộ lại.", src.label)));
    }
    if !src.is_active {
        return Ok(Err(format!("Nguồn «{}» đang tắt.", src.label)));
    }
    Ok(Ok(Nguon { src, h, ghep }))
}

#[derive(Debug, Clone)]
pub enum Doi {
    /// Mục mới (mã đang có ở mục đã ngừng thì dùng lại mục đó)
    Them(Noi),
    /// Chỉ các cột trong `Noi`; mục đang ngừng thì dùng lại
    Sua(Uuid, Noi),
    Xoa(Uuid),
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct KetQua {
    pub them: usize,
    pub sua: usize,
    pub xoa: usize,
    /// Mục mới hoặc dùng lại chờ ghi thành dòng mới
    pub ghi_ngay: bool,
    /// Lý do của từng mục không làm được
    pub loi: Vec<String>,
    pub tom_tat: Vec<String>,
}

impl KetQua {
    pub fn so(&self) -> usize {
        self.them + self.sua + self.xoa
    }
}

struct MucDb {
    id: Uuid,
    ma: String,
    ngung: bool,
    o: Noi,
}

async fn doc_muc(tx: &mut PgConnection, source: Uuid, dk: &str, id: Option<Uuid>, ma: &str) -> Result<Option<MucDb>, sqlx::Error> {
    let r: Option<(Uuid, String, bool, O)> =
        sqlx::query_as(&format!("SELECT m.id, m.ma, m.ngung, {} FROM dlc_muc m WHERE m.source_id = $1 AND ($2::uuid IS NULL OR m.id = $2) AND {dk} FOR UPDATE", doi_tuong("m")))
            .bind(source)
            .bind(id)
            .bind(ma)
            .fetch_optional(tx)
            .await?;
    Ok(r.map(|(id, ma, ngung, o)| MucDb { id, ma, ngung, o: o.0 }))
}

/// Giữ bản đang có vào lịch sử rồi ghi nội dung mới.
async fn ghi_muc(tx: &mut PgConnection, h: &Hang, lan: Uuid, id: Uuid, o: &Noi, ngung: bool) -> Result<(), sqlx::Error> {
    sqlx::query(&format!("INSERT INTO dlc_cu (muc_id, lan_id, cu, ngung) SELECT m.id, $2, {}, m.ngung FROM dlc_muc m WHERE m.id = $1", doi_tuong("m")))
        .bind(id)
        .bind(lan)
        .execute(&mut *tx)
        .await?;
    dat_muc(tx, h, id, o, ngung).await
}

async fn dat_muc(tx: &mut PgConnection, h: &Hang, id: Uuid, o: &Noi, ngung: bool) -> Result<(), sqlx::Error> {
    let goc: Vec<&str> = NOI_DUNG.split(", ").filter(|c| *c != "them").collect();
    let them: Noi = o.iter().filter(|(k, v)| v.is_some() && *k != "ma" && !goc.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    // Tên cột lấy từ hằng số `NOI_DUNG`, không phải chữ người dùng nhập
    let dat: Vec<String> = goc.iter().enumerate().map(|(i, c)| format!("{c} = ${}{}", i + 5, if *c == "ngay" { "::text::date" } else { "" })).collect();
    let sql = format!("UPDATE dlc_muc SET ma = COALESCE($2, ma), ngung = $3, them = $4, sua_luc = now(), {} WHERE id = $1", dat.join(", "));
    let mut q = sqlx::query(&sql).bind(id).bind(o.get("ma").cloned().flatten()).bind(ngung).bind(Json(&them));
    for c in &goc {
        q = q.bind(o.get(*c).cloned().flatten());
    }
    q.execute(&mut *tx).await?;
    sqlx::query(&format!("UPDATE dlc_muc m SET tim = {} WHERE m.id = $1", cot_tim(&h.cot(), "m"))).bind(id).execute(&mut *tx).await?;
    Ok(())
}

struct Cho {
    id: Uuid,
    viec: String,
    khoa: String,
    cu: String,
}

/// Các việc đang chờ của mục mà app đang gọi là `ma`. Đổi ID đang chờ: hàng chờ giữ ID cũ (ID trên Sheet), app đã dùng ID mới.
async fn viec_cua(pool: &PgPool, source: Uuid, ma: &str) -> Result<Vec<Cho>, sqlx::Error> {
    let v: Vec<(Uuid, String, String, String)> = sqlx::query_as(&format!(
        "SELECT id, viec, khoa, cu FROM sheet_cho_ghi WHERE kind = $1 AND source_id = $2 AND trang_thai IN {DANG_CHO} AND ma = COALESCE( \
         (SELECT d.ma FROM sheet_cho_ghi d WHERE d.kind = $1 AND d.source_id = $2 AND d.trang_thai IN {DANG_CHO} AND split_part(d.khoa, '|', 2) = 'ma' AND d.moi = $3 LIMIT 1), $3)"
    ))
    .bind(KIND)
    .bind(source)
    .bind(ma)
    .fetch_all(pool)
    .await?;
    Ok(v.into_iter().map(|(id, viec, khoa, cu)| Cho { id, viec, khoa, cu }).collect())
}

/// ID mà app đang gọi mục có ID `ma` trên Sheet (khác nhau khi đang chờ duyệt đổi ID).
pub async fn ma_trong_app(pool: &PgPool, source: Uuid, ma: &str) -> Result<String, sqlx::Error> {
    let moi: Option<String> = sqlx::query_scalar(&format!(
        "SELECT moi FROM sheet_cho_ghi WHERE kind = $1 AND source_id = $2 AND ma = $3 AND split_part(khoa, '|', 2) = 'ma' AND trang_thai IN {DANG_CHO} LIMIT 1"
    ))
    .bind(KIND)
    .bind(source)
    .bind(ma)
    .fetch_optional(pool)
    .await?;
    Ok(moi.unwrap_or_else(|| ma.to_string()))
}

async fn bo_viec(pool: &PgPool, ids: &[Uuid], me: Uuid) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $2, xong_luc = now() WHERE id = ANY($1)").bind(ids).bind(me).execute(pool).await?;
    Ok(())
}

/// Làm một loạt thay đổi của một nguồn trong một lần (một dòng ở Lịch sử). Mục nào không làm được thì ghi lý do và đi tiếp.
pub async fn ap(pool: &PgPool, me: Uuid, n: &Nguon, ghi_chu: &str, viec: Vec<Doi>) -> Result<Result<KetQua, String>, sqlx::Error> {
    let nguoi = lich_su::ten_nguoi(pool, me).await?;
    let w = match routing::writer_with(NHOM, pool) {
        Ok(w) => w,
        Err(m) => return Ok(Err(m)),
    };
    let mut tx = w.pool.begin().await?;
    if !sync_lock::try_xact(&mut tx, SyncTarget::DuLieuChung).await? {
        return Ok(Err(BAN.into()));
    }
    let lan = lich_su::mo_lan(&mut tx, n.h.id, n.src.id, &n.src.label, &nguoi, false, ghi_chu, Default::default()).await?;
    let mut kq = KetQua::default();
    for v in viec {
        mot(pool, &mut tx, me, n, lan, v, &mut kq).await?;
    }
    if kq.them + kq.sua > 0 {
        sqlx::query("UPDATE dlc_lan SET them = $2, sua = $3 WHERE id = $1").bind(lan).bind(kq.them as i32).bind(kq.sua as i32).execute(&mut *tx).await?;
    } else {
        // Không đổi gì trong app (xóa còn chờ duyệt): không để lại dòng trống ở Lịch sử
        sqlx::query("DELETE FROM dlc_lan WHERE id = $1 AND NOT EXISTS (SELECT 1 FROM dlc_cu WHERE lan_id = $1)").bind(lan).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    if kq.so() > 0 {
        let ke = kq.tom_tat.iter().take(5).cloned().collect::<Vec<_>>().join("; ");
        let con = if kq.tom_tat.len() > 5 { format!(" và {} mục khác", kq.tom_tat.len() - 5) } else { String::new() };
        sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) VALUES ($1, 'common_data', $2, 'UPDATE', $3, $4)")
            .bind(me)
            .bind(n.h.id)
            .bind(format!("{ghi_chu} · {} › {}: {ke}{con}", n.h.ten, n.src.label))
            .bind(json!({ "muc": kq.tom_tat }))
            .execute(pool)
            .await?;
    }
    if kq.ghi_ngay {
        ghi_sheet::ghi_nen(pool, KIND);
    }
    Ok(Ok(kq))
}

async fn mot(pool: &PgPool, tx: &mut PgConnection, me: Uuid, n: &Nguon, lan: Uuid, v: Doi, kq: &mut KetQua) -> Result<(), sqlx::Error> {
    let s = n.src.id;
    let cot = n.cot();
    let chi_ghep = |o: Noi| -> Noi { o.into_iter().filter(|(k, _)| cot.iter().any(|c| c.key == *k)).collect() };
    match v {
        Doi::Them(o) => {
            let mut o = chi_ghep(o);
            let ma = o.get("ma").cloned().flatten().unwrap_or_default();
            if !viec_cua(pool, s, &ma).await?.is_empty() {
                return Ok(kq.loi.push(format!("ID {ma} đang có thay đổi chờ ghi lên Sheet")));
            }
            match doc_muc(tx, s, "m.ma = $3", None, &ma).await? {
                Some(m) if !m.ngung => return Ok(kq.loi.push(format!("ID {ma} đã có trong nguồn «{}»", n.src.label))),
                Some(m) => {
                    let cu: Noi = m.o.into_iter().filter(|(k, _)| !cot.iter().any(|c| c.key == *k)).collect();
                    o.extend(cu);
                    ghi_muc(tx, &n.h, lan, m.id, &o, false).await?;
                }
                None => {
                    let id: Uuid = sqlx::query_scalar("INSERT INTO dlc_muc (danh_sach_id, source_id, ma, ten, lan_tao) VALUES ($1, $2, $3, $3, $4) RETURNING id")
                        .bind(n.h.id)
                        .bind(s)
                        .bind(&ma)
                        .bind(lan)
                        .fetch_one(&mut *tx)
                        .await?;
                    dat_muc(tx, &n.h, id, &o, false).await?;
                }
            }
            them_dong(pool, me, n, &ma).await?;
            kq.them += 1;
            kq.ghi_ngay = true;
            kq.tom_tat.push(format!("{ma} thêm"));
        }
        Doi::Sua(id, o) => {
            let Some(m) = doc_muc(tx, s, "$3 = ''", Some(id), "").await? else { return Ok(kq.loi.push("Mục này không còn".into())) };
            let cho = viec_cua(pool, s, &m.ma).await?;
            if cho.iter().any(|c| c.viec == "XOA") {
                return Ok(kq.loi.push(format!("{}: đang chờ duyệt xóa", m.ma)));
            }
            let doi: Vec<(&Cot, Option<String>, Option<String>)> = cot
                .iter()
                .filter_map(|c| {
                    let (cu, moi) = (m.o.get(&c.key).cloned().flatten(), o.get(&c.key)?.clone());
                    (cu != moi).then_some((c, cu, moi))
                })
                .collect();
            if doi.is_empty() && !m.ngung {
                return Ok(());
            }
            let mut sau = m.o.clone();
            sau.extend(doi.iter().map(|(c, _, moi)| (c.key.clone(), moi.clone())));
            let ma_moi = doi.iter().find(|d| d.0.key == "ma").and_then(|d| d.2.clone());
            if let Some(x) = &ma_moi {
                if !cho.is_empty() {
                    return Ok(kq.loi.push(format!("{}: còn thay đổi chưa ghi xong lên Sheet. Duyệt hoặc bỏ thay đổi đó trước khi đổi ID", m.ma)));
                }
                if doc_muc(tx, s, "m.ma = $3", None, x).await?.is_some() || !viec_cua(pool, s, x).await?.is_empty() {
                    return Ok(kq.loi.push(format!("ID {x} đã có trong nguồn «{}» (kể cả mục đã ngừng)", n.src.label)));
                }
            }
            if m.ngung {
                ghi_muc(tx, &n.h, lan, id, &sau, false).await?;
                let ma = ma_moi.as_deref().unwrap_or(&m.ma);
                them_dong(pool, me, n, ma).await?;
                (kq.sua, kq.ghi_ngay) = (kq.sua + 1, true);
                kq.tom_tat.push(format!("{ma} dùng lại"));
                return Ok(());
            }
            ghi_muc(tx, &n.h, lan, id, &sau, false).await?;
            // Dòng mới chưa ghi lên Sheet: lúc ghi lấy nội dung mới nhất, không cần duyệt thêm
            if !cho.iter().any(|c| c.viec == "THEM") {
                // Đang chờ đổi ID thì hàng chờ vẫn gọi mục bằng ID trên Sheet
                let tren_sheet = cho.iter().find(|c| cot_cua(&c.khoa) == "ma").map_or(m.ma.clone(), |c| c.cu.clone());
                for (c, cu, moi) in &doi {
                    let khoa = khoa_viec(s, &c.key, &tren_sheet);
                    let truoc = cho.iter().find(|x| x.khoa == khoa);
                    // Sửa tiếp trên bản đang chờ: giá trị cũ vẫn là giá trị trên Sheet lúc sửa lần đầu
                    let cu = truoc.map_or_else(|| cu.clone().unwrap_or_default(), |x| x.cu.clone());
                    let moi = moi.clone().unwrap_or_default();
                    if cu == moi {
                        bo_viec(pool, &truoc.iter().map(|x| x.id).collect::<Vec<_>>(), me).await?;
                        continue;
                    }
                    let du_lieu = json!({ "ds": n.h.ten, "truong": c.ten, "kieu": c.kieu });
                    hang_cho::them(
                        pool,
                        hang_cho::ViecMoi { source_id: Some(s), kind: KIND, viec: "SUA", ma: &tren_sheet, khoa: &khoa, cu: &cu, moi: &moi, du_lieu: Some(du_lieu), trang_thai: "CHO_DUYET", nguoi: me },
                    )
                    .await?;
                }
            }
            kq.sua += 1;
            let ke: Vec<String> = doi.iter().map(|(c, cu, moi)| format!("{}: \"{}\" → \"{}\"", c.ten, chu(c, cu), chu(c, moi))).collect();
            kq.tom_tat.push(format!("{} {}", m.ma, ke.join(", ")));
        }
        Doi::Xoa(id) => {
            let Some(m) = doc_muc(tx, s, "$3 = ''", Some(id), "").await? else { return Ok(kq.loi.push("Mục này không còn".into())) };
            if m.ngung {
                return Ok(());
            }
            let cho = viec_cua(pool, s, &m.ma).await?;
            if cho.iter().any(|c| c.viec == "XOA") {
                return Ok(kq.loi.push(format!("{}: đã chờ duyệt xóa rồi", m.ma)));
            }
            if !cho.is_empty() {
                return Ok(kq.loi.push(format!("{}: còn thay đổi chưa ghi xong lên Sheet. Duyệt hoặc bỏ thay đổi đó trước khi xóa", m.ma)));
            }
            let ten = m.o.get("ten").cloned().flatten().unwrap_or_default();
            let dong: Noi = m.o.into_iter().filter(|(k, _)| cot.iter().any(|c| c.key == *k)).collect();
            let du_lieu = json!({ "ds": n.h.ten, "dong": dong });
            hang_cho::them(
                pool,
                hang_cho::ViecMoi { source_id: Some(s), kind: KIND, viec: "XOA", ma: &m.ma, khoa: &khoa_viec(s, "", &m.ma), cu: &ten, moi: "", du_lieu: Some(du_lieu), trang_thai: "CHO_DUYET", nguoi: me },
            )
            .await?;
            kq.xoa += 1;
            kq.tom_tat.push(format!("{} chờ duyệt xóa", m.ma));
        }
    }
    Ok(())
}

fn chu(c: &Cot, v: &Option<String>) -> String {
    v.as_deref().map(|v| hien(c.kieu, v)).unwrap_or_default()
}

async fn them_dong(pool: &PgPool, me: Uuid, n: &Nguon, ma: &str) -> Result<(), sqlx::Error> {
    let s = n.src.id;
    let du_lieu = Some(json!({ "ds": n.h.ten }));
    hang_cho::them(pool, hang_cho::ViecMoi { source_id: Some(s), kind: KIND, viec: "THEM", ma, khoa: &khoa_viec(s, "", ma), cu: "", moi: "", du_lieu, trang_thai: "CHO_GHI", nguoi: me }).await
}

/// Nguồn của một mục.
async fn nguon_cua(pool: &PgPool, id: &str) -> Result<Option<(Uuid, Uuid, Uuid, String)>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(None) };
    sqlx::query_as("SELECT id, source_id, danh_sach_id, ma FROM dlc_muc WHERE id = $1").bind(id).fetch_optional(&routing::pool_or(NHOM, pool)).await
}

fn loi(m: impl Into<String>) -> Result<MutationResult, sqlx::Error> {
    Ok(MutationResult::failure(m.into()))
}

fn xong(message: String) -> Result<MutationResult, sqlx::Error> {
    Ok(MutationResult { ok: true, message, code: String::new() })
}

pub async fn luu(pool: &PgPool, me: Uuid, i: &MucInput) -> Result<MutationResult, sqlx::Error> {
    let (muc, source) = if i.id.is_empty() {
        (None, Uuid::parse_str(&i.nguon).ok())
    } else {
        let m = nguon_cua(pool, &i.id).await?;
        (m.as_ref().map(|m| m.0), m.map(|m| m.1))
    };
    let Some(source) = source else { return loi("Mục hoặc nguồn này không còn. Tải lại trang.") };
    let n = match mo_nguon(pool, source).await? {
        Ok(n) => n,
        Err(m) => return loi(m),
    };
    let mut o = Noi::new();
    for c in n.cot() {
        // Sửa: cột không gửi lên thì giữ nguyên
        if muc.is_some() && !i.o.contains_key(&c.key) {
            continue;
        }
        match doc_nhap(&c, i.o.get(&c.key).map_or("", String::as_str)) {
            Ok(v) => o.insert(c.key.clone(), v),
            Err(m) => return loi(m),
        };
    }
    if o.get("ma").cloned().flatten().is_some_and(|m| m.contains('|')) {
        return loi("ID Hạng mục không được có dấu |");
    }
    let (viec, ghi_chu) = match muc {
        Some(id) => (Doi::Sua(id, o), "Sửa trong app"),
        None => (Doi::Them(o), "Thêm trong app"),
    };
    let kq = match ap(pool, me, &n, ghi_chu, vec![viec]).await? {
        Ok(k) => k,
        Err(m) => return loi(m),
    };
    match (kq.loi.first(), kq.so()) {
        (Some(m), _) => loi(m.clone()),
        (None, 0) => loi("Chưa có gì thay đổi."),
        _ if kq.ghi_ngay => xong("Đã lưu. App đang ghi dòng mới lên Google Sheet.".into()),
        _ => xong("Đã lưu trong app. Chờ duyệt ghi lên Google Sheet.".into()),
    }
}

pub async fn xoa(pool: &PgPool, me: Uuid, id: &str) -> Result<MutationResult, sqlx::Error> {
    let Some((id, source, ..)) = nguon_cua(pool, id).await? else { return loi("Mục này không còn. Tải lại trang.") };
    let n = match mo_nguon(pool, source).await? {
        Ok(n) => n,
        Err(m) => return loi(m),
    };
    match ap(pool, me, &n, "Xóa mục", vec![Doi::Xoa(id)]).await? {
        Err(m) => loi(m),
        Ok(k) if !k.loi.is_empty() => loi(k.loi[0].clone()),
        Ok(k) if k.xoa == 0 => loi("Mục này đã ngừng."),
        Ok(_) => xong("Đã đưa vào Chờ duyệt ghi Sheet. Duyệt xong thì dòng trên Google Sheet được xóa.".into()),
    }
}

/// "Đồng bộ theo bản này": chép các cột mà cả hai nguồn đều có ghép sang mục cùng mã ở nguồn khác.
pub async fn theo_ban_nay(pool: &PgPool, me: Uuid, id: &str) -> Result<MutationResult, sqlx::Error> {
    let Some((id, source, ds, ma)) = nguon_cua(pool, id).await? else { return loi("Mục này không còn. Tải lại trang.") };
    let data = routing::pool_or(NHOM, pool);
    let goc: O = sqlx::query_scalar(&format!("SELECT {} FROM dlc_muc m WHERE m.id = $1", doi_tuong("m"))).bind(id).fetch_one(&data).await?;
    let co: Vec<String> = super::dong_bo::khai_bao(pool, source).await?.map(|k| k.1.into_keys().collect()).unwrap_or_default();
    let khac: Vec<(Uuid, Uuid)> =
        sqlx::query_as("SELECT id, source_id FROM dlc_muc WHERE danh_sach_id = $1 AND ma = $2 AND NOT ngung AND id <> $3").bind(ds).bind(&ma).bind(id).fetch_all(&data).await?;
    let noi: Noi = goc.0.into_iter().filter(|(k, _)| k != "ma" && co.contains(k)).collect();
    let (mut sua, mut bao) = (0, Vec::new());
    for (muc, s) in khac {
        match mo_nguon(pool, s).await? {
            Err(m) => bao.push(m),
            Ok(n) => match ap(pool, me, &n, "Đồng bộ theo bản khác", vec![Doi::Sua(muc, noi.clone())]).await? {
                Err(m) => bao.push(m),
                Ok(k) => {
                    sua += k.sua;
                    bao.extend(k.loi);
                }
            },
        }
    }
    let dau = if sua > 0 { format!("Đã chép sang {sua} nguồn, chờ duyệt ghi lên Google Sheet.") } else { String::new() };
    let cau = [vec![dau], bao.clone()].concat().into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    if sua == 0 {
        return loi(if cau.is_empty() { "Các nguồn khác đã giống bản này.".into() } else { cau });
    }
    xong(cau)
}

/// "Khôi phục bản này". `khoa` = `<mục>|<lúc thay đổi>`; không có lúc = nội dung lúc tạo mục.
pub async fn khoi_phuc(pool: &PgPool, me: Uuid, khoa: &str) -> Result<MutationResult, sqlx::Error> {
    let (id, luc) = khoa.split_once('|').unwrap_or((khoa, ""));
    let Some((id, source, ..)) = nguon_cua(pool, id).await? else { return loi("Mục này không còn. Tải lại trang.") };
    let Some((o, ngung)) = lich_su::ban(pool, id, luc).await? else { return loi("Không tìm thấy bản này. Tải lại trang.") };
    if ngung {
        return loi("Ở bản này mục đã ngừng. Muốn ngừng mục thì dùng Xóa ở Xem mục.");
    }
    let n = match mo_nguon(pool, source).await? {
        Ok(n) => n,
        Err(m) => return loi(m),
    };
    let o: Noi = o.0.into_iter().filter(|(k, _)| k != "ma").collect();
    match ap(pool, me, &n, "Khôi phục", vec![Doi::Sua(id, day_du(&n, o))]).await? {
        Err(m) => loi(m),
        Ok(k) if !k.loi.is_empty() => loi(k.loi[0].clone()),
        Ok(k) if k.so() == 0 => loi("Nội dung đang dùng đã giống bản này."),
        Ok(k) if k.ghi_ngay => xong("Đã dùng lại mục này. App đang ghi dòng mới lên Google Sheet.".into()),
        Ok(_) => xong("Đã khôi phục trong app. Chờ duyệt ghi lên Google Sheet.".into()),
    }
}

/// Bản cũ không có cột nào thì cột đó lúc ấy trống.
fn day_du(n: &Nguon, mut o: Noi) -> Noi {
    for c in n.cot().into_iter().filter(|c| c.key != "ma") {
        o.entry(c.key).or_insert(None);
    }
    o
}

/// "Trả về trước lần này": mọi mục đổi ở lần đó trở về nội dung ngay trước lần đó. `luu` = false chỉ đếm.
pub async fn tra_ve(pool: &PgPool, me: Uuid, lan: &str, luu: bool) -> Result<TraVe, sqlx::Error> {
    let hong = |message: String| Ok(TraVe { message, ..Default::default() });
    let Ok(lan) = Uuid::parse_str(lan) else { return hong("Không tìm thấy lần này.".into()) };
    let data = routing::pool_or(NHOM, pool);
    let Some((source, luc)) = sqlx::query_as::<_, (Uuid, String)>("SELECT source_id, to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI') FROM dlc_lan WHERE id = $1").bind(lan).fetch_optional(&data).await? else {
        return hong("Không tìm thấy lần này.".into());
    };
    // Lần đầu: "trước đó" là trống, trả về nghĩa là xóa cả Sheet
    let co_truoc: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM dlc_lan a JOIN dlc_lan b ON b.source_id = a.source_id AND b.luc < a.luc WHERE a.id = $1)").bind(lan).fetch_one(&data).await?;
    if !co_truoc {
        return hong("Đây là lần đầu đọc nguồn này, không có nội dung cũ hơn để trả về.".into());
    }
    let n = match mo_nguon(pool, source).await? {
        Ok(n) => n,
        Err(m) => return hong(m),
    };
    let doi: Vec<(Uuid, O, bool, O, bool)> = sqlx::query_as(&format!(
        "SELECT m.id, c.cu, c.ngung, {}, m.ngung FROM dlc_cu c JOIN dlc_muc m ON m.id = c.muc_id WHERE c.lan_id = $1 ORDER BY m.ma",
        doi_tuong("m")
    ))
    .bind(lan)
    .fetch_all(&data)
    .await?;
    let tao: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM dlc_muc WHERE lan_tao = $1 AND NOT ngung ORDER BY ma").bind(lan).fetch_all(&data).await?;
    let cot = n.cot();
    let mut kq = TraVe { ok: true, xoa: tao.len(), ..Default::default() };
    let mut viec: Vec<Doi> = Vec::new();
    for (id, cu, cu_ngung, nay, ngung) in doi {
        // Đổi ID không trả về hàng loạt: ID trên Sheet là khóa để tìm dòng
        let o = day_du(&n, cu.0.into_iter().filter(|(k, _)| k != "ma").collect());
        let khac = cot.iter().filter(|c| c.key != "ma").any(|c| o.get(&c.key).cloned().flatten() != nay.0.get(&c.key).cloned().flatten());
        match (cu_ngung, ngung) {
            (true, true) => {}
            (true, false) => {
                kq.xoa += 1;
                viec.push(Doi::Xoa(id));
            }
            (false, true) => {
                kq.them_lai += 1;
                viec.push(Doi::Sua(id, o));
            }
            (false, false) if khac => {
                kq.sua += 1;
                viec.push(Doi::Sua(id, o));
            }
            _ => {}
        }
    }
    viec.extend(tao.into_iter().map(Doi::Xoa));
    if viec.is_empty() {
        return hong("Nội dung đang dùng đã giống trước lần này.".into());
    }
    if viec.len() > TRA_VE_TOI_DA {
        return hong(format!("Lần này đổi {} mục, vượt mức {TRA_VE_TOI_DA} mục mỗi lần trả về. Hãy khôi phục file bằng Lịch sử phiên bản của Google Sheet rồi bấm Đồng bộ lại.", viec.len()));
    }
    if !luu {
        return Ok(kq);
    }
    match ap(pool, me, &n, &format!("Trả về trước lần {luc}"), viec).await? {
        Err(m) => hong(m),
        Ok(k) => {
            let bo = if k.loi.is_empty() { String::new() } else { format!(" Bỏ qua {} mục: {}.", k.loi.len(), k.loi.iter().take(3).cloned().collect::<Vec<_>>().join("; ")) };
            kq.ok = k.so() > 0;
            kq.message = format!("Đã trả về {} mục; sửa và xóa chờ duyệt ghi lên Google Sheet.{bo}", k.so());
            Ok(kq)
        }
    }
}

/// Đặt lại một cột của mục khi Admin bỏ thay đổi, chỉ khi app còn giữ đúng giá trị `chi_khi`.
pub async fn dat_lai(pool: &PgPool, me: Uuid, n: &Nguon, ma: &str, cot: &str, gia_tri: Option<String>, chi_khi: Option<String>) -> Result<Result<(), String>, sqlx::Error> {
    let nguoi = lich_su::ten_nguoi(pool, me).await?;
    let w = match routing::writer_with(NHOM, pool) {
        Ok(w) => w,
        Err(m) => return Ok(Err(m)),
    };
    let mut tx = w.pool.begin().await?;
    if !sync_lock::try_xact(&mut tx, SyncTarget::DuLieuChung).await? {
        return Ok(Err(BAN.into()));
    }
    let Some(m) = doc_muc(&mut tx, n.src.id, "m.ma = $3", None, ma).await? else { return Ok(Ok(())) };
    let nay = m.o.get(cot).cloned().flatten();
    if nay == gia_tri || nay != chi_khi {
        return Ok(Ok(()));
    }
    let lan = lich_su::mo_lan(&mut tx, n.h.id, n.src.id, &n.src.label, &nguoi, false, "Bỏ thay đổi", lich_su::So { sua: 1, ..Default::default() }).await?;
    let mut o = m.o;
    o.insert(cot.to_string(), gia_tri);
    ghi_muc(&mut tx, &n.h, lan, m.id, &o, m.ngung).await?;
    tx.commit().await?;
    Ok(Ok(()))
}

/// Dòng đã xóa trên Sheet: mục chuyển sang Ngừng.
pub async fn ngung(pool: &PgPool, nguoi: &str, n: &Nguon, ma: &str) -> Result<Result<(), String>, sqlx::Error> {
    let w = match routing::writer_with(NHOM, pool) {
        Ok(w) => w,
        Err(m) => return Ok(Err(m)),
    };
    let mut tx = w.pool.begin().await?;
    let Some(m) = doc_muc(&mut tx, n.src.id, "m.ma = $3 AND NOT m.ngung", None, ma).await? else { return Ok(Ok(())) };
    let lan = lich_su::mo_lan(&mut tx, n.h.id, n.src.id, &n.src.label, nguoi, nguoi.is_empty(), "Xóa mục", lich_su::So { ngung: 1, ..Default::default() }).await?;
    ghi_muc(&mut tx, &n.h, lan, m.id, &m.o, true).await?;
    tx.commit().await?;
    Ok(Ok(()))
}

/// Nội dung đang có của một mục đang dùng.
pub async fn noi_dung(pool: &PgPool, source: Uuid, ma: &str) -> Result<Option<Noi>, sqlx::Error> {
    let r: Option<O> = sqlx::query_scalar(&format!("SELECT {} FROM dlc_muc m WHERE m.source_id = $1 AND m.ma = $2 AND NOT m.ngung", doi_tuong("m")))
        .bind(source)
        .bind(ma)
        .fetch_optional(&routing::pool_or(NHOM, pool))
        .await?;
    Ok(r.map(|o| o.0))
}

/// Số thay đổi còn chờ của một nguồn (chưa xong thì không đổi về Chỉ đọc).
pub async fn con_cho(pool: &PgPool, source: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(&format!("SELECT count(*) FROM sheet_cho_ghi WHERE kind = $1 AND source_id = $2 AND trang_thai IN {DANG_CHO}")).bind(KIND).bind(source).fetch_one(pool).await
}
