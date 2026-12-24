//! Đổi ID, tên thiết bị một lượt ở mọi nơi trong app, làm tiếp khi bị ngắt, trả lại như cũ, lịch sử.
//!
//! Dữ liệu có thể nằm ở nhiều database nên không gói được trong một transaction. Thứ tự: ghi lại lần đổi (bảng `doi_ma_lan`,
//! `xong` = false) cùng lúc với đổi Danh sách thiết bị, rồi mới tới lịch sử, ảnh, mã QR. Mọi bước chạy lại được; trong lúc còn dở
//! thì đồng bộ và ghi Sheet dừng chờ (`ma_thiet_bi::dang_do`).
//! Google Sheet: chỉ thêm dòng vào "Chờ duyệt ghi Sheet", Admin duyệt mới ghi (2a, 24/12/2026).

use std::collections::HashSet;

use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::kiem::{self, Doi, Tb};
use super::soan::{self, Bo};
use crate::server::auth::users::AuthUser;
use crate::server::databases::lookup::{self, BAO_TRI, SUA_CHUA, THIET_BI};
use crate::server::databases::routing::{self, Writer};
use crate::server::ghi_sheet::{self, logic::MA};
use crate::server::ma_thiet_bi::DANG_DOI;
use crate::server::sheet_sync::parse::fingerprint;
use crate::tool::kieu::KetQua;
use crate::tool::kieu_doi_ma::{DongLan, LanDoi, XemDoi};

/// Các cột của một lần đổi, để gửi cả lô trong một câu lệnh.
struct Lo {
    id: Vec<Uuid>,
    ma_cu: Vec<String>,
    ma_moi: Vec<String>,
    ten_cu: Vec<String>,
    ten_moi: Vec<String>,
}

impl Lo {
    fn moi(ds: &[Doi]) -> Self {
        let lay = |f: fn(&Doi) -> &String| ds.iter().map(|d| f(d).clone()).collect();
        Lo { id: ds.iter().map(|d| d.id).collect(), ma_cu: lay(|d| &d.ma_cu), ma_moi: lay(|d| &d.ma_moi), ten_cu: lay(|d| &d.ten_cu), ten_moi: lay(|d| &d.ten_moi) }
    }

    /// Chạy `$sql` với bảng tạm `t(id, ma_cu, ma_moi, ten_cu, ten_moi)` ở chỗ `{t}`.
    async fn chay(&self, c: &mut PgConnection, sql: &str) -> Result<u64, sqlx::Error> {
        let sql = sql.replace("{t}", "UNNEST($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[]) AS t(id, ma_cu, ma_moi, ten_cu, ten_moi)");
        Ok(sqlx::query(&sql).bind(&self.id).bind(&self.ma_cu).bind(&self.ma_moi).bind(&self.ten_cu).bind(&self.ten_moi).execute(c).await?.rows_affected())
    }
}

const DOI_THIET_BI: &str = "UPDATE equipment e SET code = t.ma_moi, name = t.ten_moi FROM {t} \
    WHERE e.id = t.id AND e.deleted_at IS NULL AND (e.code <> t.ma_moi OR e.name <> t.ten_moi)";

fn dau(ds: &[Doi]) -> String {
    let mut v: Vec<String> = ds.iter().map(|d| format!("{}|{}|{}|{}|{}", d.id, d.ma_cu, d.ma_moi, d.ten_cu, d.ten_moi)).collect();
    v.sort();
    fingerprint(&v.iter().map(String::as_str).collect::<Vec<_>>())
}

fn chan(b: &Bo) -> String {
    if b.doi.is_empty() {
        "Chưa có thiết bị nào thay đổi.".into()
    } else if !b.loi.is_empty() {
        format!("Còn {} dòng lỗi. Sửa hết rồi mới đổi được.", b.loi.len())
    } else {
        String::new()
    }
}

/// Nguồn Google Sheet sẽ có dòng chờ duyệt: (kind, id, tên).
async fn nguon(main: &PgPool) -> Result<Vec<(String, Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT kind, id, label FROM sheet_sources WHERE is_active AND kind = ANY($1) ORDER BY kind, label").bind(vec![ghi_sheet::THIET_BI, ghi_sheet::BAO_TRI]).fetch_all(main).await
}

pub async fn xem(main: &PgPool, nguoi: Uuid) -> Result<XemDoi, sqlx::Error> {
    let b = soan::doc(main, nguoi).await?;
    let ma: Vec<String> = b.doi.iter().filter(|d| d.ma_cu != d.ma_moi).map(|d| d.ma_cu.to_uppercase()).collect();
    let dem = |sql: &'static str, p: PgPool| {
        let ma = ma.clone();
        async move { sqlx::query_scalar::<_, i64>(sql).bind(ma).fetch_one(&p).await }
    };
    let (bao_tri, sua_chua, anh, qr, nguon) = tokio::try_join!(
        dem("SELECT count(*) FROM maintenance_log_entries WHERE upper(equipment_code) = ANY($1)", routing::pool_or(BAO_TRI, main)),
        dem("SELECT count(*) FROM repair_log_entries WHERE upper(equipment_code) = ANY($1)", routing::pool_or(SUA_CHUA, main)),
        dem("SELECT count(*) FROM anh_thiet_bi WHERE bo_luc IS NULL AND upper(ma) = ANY($1)", main.clone()),
        dem("SELECT count(*) FROM qr_ma m JOIN qr_mau q ON q.id = m.mau_id AND NOT q.da_xoa WHERE upper(m.ma) = ANY($1)", main.clone()),
        nguon(main),
    )?;
    let so_ma = ma.len();
    Ok(XemDoi {
        dau: dau(&b.doi),
        so_ma,
        so_ten: b.doi.iter().filter(|d| d.ten_cu != d.ten_moi).count(),
        bao_tri,
        sua_chua,
        anh,
        qr,
        sheet: nguon.into_iter().filter(|n| so_ma > 0 || n.0 == ghi_sheet::THIET_BI).map(|n| n.2).collect(),
        chan: chan(&b),
    })
}

/// Quyền ghi ở ba nhóm dữ liệu, giữ tới khi đổi xong.
fn cac_kho(main: &PgPool) -> Result<[Writer; 3], String> {
    Ok([routing::writer_with(THIET_BI, main)?, routing::writer_with(BAO_TRI, main)?, routing::writer_with(SUA_CHUA, main)?])
}

/// Đổi đúng bảng đang soạn mà Admin đã xem (`dau_da_xem`).
pub async fn chay(main: &PgPool, me: &AuthUser, dau_da_xem: &str) -> Result<KetQua, sqlx::Error> {
    let _khoa = ghi_sheet::khoa().await;
    let b = soan::doc(main, me.id).await?;
    let c = chan(&b);
    if !c.is_empty() {
        return Ok(KetQua::loi(c));
    }
    if dau(&b.doi) != dau_da_xem {
        return Ok(KetQua::loi("Bảng hoặc danh sách thiết bị vừa thay đổi. Xem lại rồi bấm đồng ý."));
    }
    doi(main, me, &b.doi, None).await
}

async fn doi(main: &PgPool, me: &AuthUser, ds: &[Doi], tra_lai_cua: Option<Uuid>) -> Result<KetQua, sqlx::Error> {
    if crate::server::ma_thiet_bi::dang_do(main).await? {
        return Ok(KetQua::loi(DANG_DOI));
    }
    let kho = match cac_kho(main) {
        Ok(k) => k,
        Err(m) => return Ok(KetQua::loi(m)),
    };
    let lo = Lo::moi(ds);
    // Đổi thử Danh sách thiết bị trước: không được thì chưa ghi gì ở đâu cả
    let mut tb = kho[0].pool.begin().await?;
    match lo.chay(&mut tb, DOI_THIET_BI).await {
        Ok(n) if n as usize == ds.len() => {}
        Ok(_) => return Ok(KetQua::loi("Danh sách thiết bị vừa thay đổi. Mở lại trang rồi thử lại.")),
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => return Ok(KetQua::loi("Có ID mới vừa được dùng cho thiết bị khác. Mở lại trang rồi thử lại.")),
        Err(e) => return Err(e),
    }
    let mut tx = main.begin().await?;
    let lan: Uuid = sqlx::query_scalar("INSERT INTO doi_ma_lan (nguoi_id, nguoi, tra_lai_cua) VALUES ($1, $2, $3) RETURNING id").bind(me.id).bind(&me.username).bind(tra_lai_cua).fetch_one(&mut *tx).await?;
    sqlx::query("INSERT INTO doi_ma_dong (lan_id, stt, thiet_bi_id, ma_cu, ma_moi, ten_cu, ten_moi) SELECT $6, stt, id, ma_cu, ma_moi, ten_cu, ten_moi FROM UNNEST($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[]) WITH ORDINALITY AS t(id, ma_cu, ma_moi, ten_cu, ten_moi, stt)")
        .bind(&lo.id).bind(&lo.ma_cu).bind(&lo.ma_moi).bind(&lo.ten_cu).bind(&lo.ten_moi).bind(lan)
        .execute(&mut *tx).await?;
    // Nhớ ID cũ: ID gốc giữ nguyên qua mọi lần đổi
    lo.chay(&mut tx, "INSERT INTO ma_thiet_bi (ma, thiet_bi_id, nay, goc) SELECT upper(ma_cu), id, ma_moi, ma_cu FROM {t} WHERE ma_cu <> ma_moi ON CONFLICT (ma) DO NOTHING").await?;
    lo.chay(&mut tx, "INSERT INTO ma_thiet_bi (ma, thiet_bi_id, nay, goc) SELECT upper(t.ma_moi), t.id, t.ma_moi, m.goc FROM {t} JOIN ma_thiet_bi m ON m.ma = upper(t.ma_cu) WHERE t.ma_cu <> t.ma_moi ON CONFLICT (ma) DO NOTHING").await?;
    lo.chay(&mut tx, "UPDATE ma_thiet_bi m SET nay = t.ma_moi FROM {t} WHERE m.thiet_bi_id = t.id").await?;
    if tra_lai_cua.is_none() {
        sqlx::query("DELETE FROM doi_ma_nhap WHERE thiet_bi_id = ANY($1)").bind(&lo.id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    tb.commit().await?;
    hoan_tat(main, &kho, lan, me.id, ds).await?;
    Ok(KetQua { ok: true, ma: lan.to_string(), message: format!("Đã đổi {} thiết bị.", ds.len()), ..Default::default() })
}

/// Các bước sau khi đã ghi lại lần đổi. Chạy lại bao nhiêu lần cũng ra một kết quả.
async fn hoan_tat(main: &PgPool, kho: &[Writer; 3], lan: Uuid, nguoi: Uuid, ds: &[Doi]) -> Result<(), sqlx::Error> {
    let lo = Lo::moi(ds);
    lo.chay(&mut *kho[0].pool.acquire().await?, DOI_THIET_BI).await?;
    for (k, bang) in [(&kho[1], "maintenance_log_entries"), (&kho[2], "repair_log_entries")] {
        let sql = format!("UPDATE {bang} l SET equipment_code = t.ma_moi FROM {{t}} WHERE t.ma_cu <> t.ma_moi AND upper(l.equipment_code) = upper(t.ma_cu)");
        lo.chay(&mut *k.pool.acquire().await?, &sql).await?;
    }
    lookup::after_equipment_write(main).await;

    let nguon = nguon(main).await?;
    let mut tx = main.begin().await?;
    lo.chay(&mut tx, "UPDATE anh_thiet_bi a SET ma = t.ma_moi FROM {t} WHERE t.ma_cu <> t.ma_moi AND upper(a.ma) = upper(t.ma_cu)").await?;
    lo.chay(
        &mut tx,
        "UPDATE qr_ma q SET ma = t.ma_moi, ten = CASE WHEN q.ten = t.ten_cu THEN t.ten_moi ELSE q.ten END FROM {t} WHERE upper(q.ma) = upper(t.ma_cu) \
         AND (t.ma_cu = t.ma_moi OR NOT EXISTS (SELECT 1 FROM qr_ma x WHERE x.mau_id = q.mau_id AND x.ma = t.ma_moi))",
    )
    .await?;
    lo.chay(
        &mut tx,
        "UPDATE sheet_cho_ghi c SET ma = t.ma_moi, du_lieu = CASE WHEN c.du_lieu ? 'equipment_code' THEN jsonb_set(c.du_lieu, '{equipment_code}', to_jsonb(t.ma_moi)) ELSE c.du_lieu END \
         FROM {t} WHERE t.ma_cu <> t.ma_moi AND c.kind IN ('equipment', 'maintenance_log') AND upper(c.ma) = upper(t.ma_cu) AND c.trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')",
    )
    .await?;
    for (kind, id, _) in &nguon {
        cho_duyet(&mut tx, &lo, nguoi, kind, Some(*id), &format!("{MA}{id}"), "ma").await?;
    }
    let cua_tb: Vec<Uuid> = nguon.iter().filter(|n| n.0 == ghi_sheet::THIET_BI).map(|n| n.1).collect();
    if !cua_tb.is_empty() {
        cho_duyet(&mut tx, &lo, nguoi, ghi_sheet::THIET_BI, (cua_tb.len() == 1).then(|| cua_tb[0]), "name", "ten").await?;
    }
    // Đổi rồi đổi về như cũ khi chưa ghi lên Sheet: không còn gì để duyệt
    sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $2, xong_luc = now() WHERE viec = 'SUA' AND cu = moi AND (khoa = 'name' OR khoa LIKE 'code|%') AND trang_thai = 'CHO_DUYET' AND ma = ANY($1)")
        .bind(&lo.ma_moi)
        .bind(nguoi)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         SELECT $6, 'equipment', id, 'UPDATE', 'Đổi ID thiết bị ' || ma_cu || CASE WHEN ma_cu <> ma_moi THEN ' → ' || ma_moi ELSE '' END || CASE WHEN ten_cu <> ten_moi THEN ', tên: ' || ten_cu || ' → ' || ten_moi ELSE '' END, \
                jsonb_build_object('code', ma_cu, 'name', ten_cu), jsonb_build_object('code', ma_moi, 'name', ten_moi) \
         FROM UNNEST($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[]) AS t(id, ma_cu, ma_moi, ten_cu, ten_moi)",
    )
    .bind(&lo.id).bind(&lo.ma_cu).bind(&lo.ma_moi).bind(&lo.ten_cu).bind(&lo.ten_moi).bind(nguoi)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE doi_ma_lan SET xong = true WHERE id = $1").bind(lan).execute(&mut *tx).await?;
    tx.commit().await
}

/// Thêm dòng chờ Admin duyệt ghi Sheet cho mỗi thiết bị đổi cột `cot` ("ma" / "ten").
/// Thiết bị chưa ghi lên Sheet lần nào thì thôi: lúc ghi đã lấy ID, tên mới nhất.
async fn cho_duyet(c: &mut PgConnection, lo: &Lo, nguoi: Uuid, kind: &str, nguon: Option<Uuid>, khoa: &str, cot: &str) -> Result<(), sqlx::Error> {
    let sql = format!(
        "INSERT INTO sheet_cho_ghi AS c (source_id, kind, viec, ma, khoa, cu, moi, trang_thai, nguoi) \
         SELECT $6, $7, 'SUA', t.ma_moi, $8, t.{cot}_cu, t.{cot}_moi, 'CHO_DUYET', $9 FROM UNNEST($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[]) AS t(id, ma_cu, ma_moi, ten_cu, ten_moi) \
         WHERE t.{cot}_cu <> t.{cot}_moi AND NOT ($7 = 'equipment' AND EXISTS (SELECT 1 FROM sheet_cho_ghi x WHERE x.kind = $7 AND x.viec = 'THEM' AND upper(x.ma) = upper(t.ma_moi) AND x.trang_thai IN ('CHO_GHI', 'XUNG_DOT'))) \
         ON CONFLICT (kind, viec, upper(ma), khoa) WHERE trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT') \
         DO UPDATE SET source_id = EXCLUDED.source_id, cu = CASE WHEN c.moi = EXCLUDED.cu THEN c.cu ELSE EXCLUDED.cu END, moi = EXCLUDED.moi, \
             trang_thai = 'CHO_DUYET', nguoi = EXCLUDED.nguoi, luc = now(), so_ban = NULL, loi = '', tren_sheet = ''"
    );
    sqlx::query(&sql).bind(&lo.id).bind(&lo.ma_cu).bind(&lo.ma_moi).bind(&lo.ten_cu).bind(&lo.ten_moi).bind(nguon).bind(kind).bind(khoa).bind(nguoi).execute(c).await.map(|_| ())
}

async fn dong_cua(main: &PgPool, lan: Uuid) -> Result<Vec<Doi>, sqlx::Error> {
    let r: Vec<(Uuid, String, String, String, String)> = sqlx::query_as("SELECT thiet_bi_id, ma_cu, ma_moi, ten_cu, ten_moi FROM doi_ma_dong WHERE lan_id = $1 ORDER BY stt").bind(lan).fetch_all(main).await?;
    Ok(r.into_iter().map(|(id, ma_cu, ma_moi, ten_cu, ten_moi)| Doi { id, ma_cu, ma_moi, ten_cu, ten_moi }).collect())
}

/// Làm nốt lần đổi bị ngắt giữa chừng.
pub async fn lam_tiep(main: &PgPool, me: &AuthUser) -> Result<KetQua, sqlx::Error> {
    let _khoa = ghi_sheet::khoa().await;
    let r: Option<(Uuid, Option<Uuid>)> = sqlx::query_as("SELECT id, nguoi_id FROM doi_ma_lan WHERE NOT xong").fetch_optional(main).await?;
    let Some((lan, nguoi)) = r else { return Ok(KetQua { ok: true, message: "Không có lần đổi nào dở dang.".into(), ..Default::default() }) };
    let kho = match cac_kho(main) {
        Ok(k) => k,
        Err(m) => return Ok(KetQua::loi(m)),
    };
    hoan_tat(main, &kho, lan, nguoi.unwrap_or(me.id), &dong_cua(main, lan).await?).await?;
    Ok(KetQua { ok: true, message: "Đã đổi xong phần còn lại.".into(), ..Default::default() })
}

/// "Trả lại như cũ": thiết bị nào đã đổi tiếp hoặc đã ẩn sau lần đó thì giữ nguyên và báo ra.
pub async fn tra_lai(main: &PgPool, me: &AuthUser, id: &str) -> Result<KetQua, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(KetQua::loi("Không tìm thấy lần đổi này.")) };
    let _khoa = ghi_sheet::khoa().await;
    let r: Option<(bool, bool)> = sqlx::query_as("SELECT tra_lai_cua IS NOT NULL, EXISTS (SELECT 1 FROM doi_ma_lan t WHERE t.tra_lai_cua = l.id) FROM doi_ma_lan l WHERE id = $1").bind(id).fetch_optional(main).await?;
    match r {
        None => return Ok(KetQua::loi("Không tìm thấy lần đổi này.")),
        Some((true, _)) => return Ok(KetQua::loi("Đây đã là lần trả lại.")),
        Some((_, true)) => return Ok(KetQua::loi("Lần này đã trả lại rồi.")),
        _ => {}
    }
    let b = soan::doc(main, me.id).await?;
    let mut bo = Vec::new();
    let mut ds = Vec::new();
    for d in dong_cua(main, id).await? {
        match b.ds.iter().find(|t: &&Tb| t.id == d.id) {
            Some(t) if t.ma == d.ma_moi => {
                // Tên đã sửa sau đó thì giữ tên đang có
                let ten = if t.ten == d.ten_moi { &d.ten_cu } else { &t.ten };
                ds.extend(kiem::doi_cua(t, &d.ma_cu, ten));
            }
            _ => bo.push(d.ma_moi),
        }
    }
    let loi = kiem::loi(&b.ds, &ds, &b.bang, &b.la);
    bo.extend(ds.iter().filter(|d| loi.contains_key(&d.id)).map(|d| d.ma_cu.clone()));
    let hong: HashSet<Uuid> = loi.into_keys().collect();
    ds.retain(|d| !hong.contains(&d.id));
    if ds.is_empty() {
        return Ok(KetQua::loi("Các thiết bị này đã đổi tiếp hoặc đã ẩn, không còn gì để trả lại."));
    }
    let mut k = doi(main, me, &ds, Some(id)).await?;
    if k.ok {
        k.message = format!("Đã trả lại {} thiết bị.", ds.len());
        if !bo.is_empty() {
            k.canh_bao = true;
            k.message += &format!(" Giữ nguyên {} thiết bị đã đổi tiếp hoặc đã ẩn: {}.", bo.len(), bo.iter().take(5).cloned().collect::<Vec<_>>().join(", "));
        }
    }
    Ok(k)
}

pub async fn cac_lan(main: &PgPool, trang: i64) -> Result<(i64, Vec<LanDoi>), sqlx::Error> {
    type Hang = (Uuid, String, String, i64, i64, bool, bool, bool);
    let tong: i64 = sqlx::query_scalar("SELECT count(*) FROM doi_ma_lan").fetch_one(main).await?;
    let r: Vec<Hang> = sqlx::query_as(
        "SELECT l.id, to_char(l.luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), l.nguoi, \
                (SELECT count(*) FROM doi_ma_dong d WHERE d.lan_id = l.id AND ma_cu <> ma_moi), (SELECT count(*) FROM doi_ma_dong d WHERE d.lan_id = l.id AND ten_cu <> ten_moi), \
                l.tra_lai_cua IS NOT NULL, EXISTS (SELECT 1 FROM doi_ma_lan t WHERE t.tra_lai_cua = l.id), l.xong \
         FROM doi_ma_lan l ORDER BY l.luc DESC, l.id LIMIT 20 OFFSET $1",
    )
    .bind((trang.max(1) - 1).saturating_mul(20))
    .fetch_all(main)
    .await?;
    Ok((tong, r.into_iter().map(|(id, luc, nguoi, so_ma, so_ten, tra_lai, da_tra_lai, xong)| LanDoi { id: id.to_string(), luc, nguoi, so_ma, so_ten, tra_lai, da_tra_lai, xong }).collect()))
}

pub async fn mot_lan(main: &PgPool, id: &str) -> Result<Vec<DongLan>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(vec![]) };
    Ok(dong_cua(main, id).await?.into_iter().map(|d| DongLan { ma_cu: d.ma_cu, ma_moi: d.ma_moi, ten_cu: d.ten_cu, ten_moi: d.ten_moi }).collect())
}
