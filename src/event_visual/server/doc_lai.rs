//! LOGIC: đọc lại các ô của phiếu BEO từ PDF đã lưu trong `events.pdf` (người dùng đồng ý 22/12/2026).
//!
//! Phiếu quét trước khi app biết đọc một ô (số khách, thực đơn, thức uống, sắp xếp, phục vụ, cụ thể) thì ô đó trống, và
//! lần quét mail sau bỏ qua mail đã xử lý. Bước này chạy nền lúc khởi động, chỉ với phiếu có `beo_ban_doc` nhỏ hơn
//! `beo_parser::BAN_DOC`; đọc xong ghi số bản nên lần khởi động sau không đọc lại.
//! - Không quét mail, không đổi các ô khác (ngày, tên, vị trí, kỹ thuật…).
//! - Đọc lại không ra giá trị thì giữ giá trị đang có.
//! - Từng phiếu một (PDF nằm trong bộ nhớ một file mỗi lúc); tiệc ngày xa nhất trước để tiệc sắp tới có số sớm.

use beo_parser::{Beo, BAN_DOC};
use sqlx::PgPool;

use crate::server::databases::routing;

const NHOM: &str = "tiec";

/// Đọc lại một phiếu kế tiếp có `(event_date, id)` đứng sau `moc`. Ok(None) = hết phiếu;
/// Ok(Some((mốc mới, đọc được))).
async fn mot_phieu(
    pool: &PgPool,
    moc: Option<(chrono::NaiveDate, i64)>,
    doc: fn(&[u8]) -> Result<Beo, String>,
) -> Result<Option<((chrono::NaiveDate, i64), bool)>, sqlx::Error> {
    let (ngay, truoc_id) = moc.unzip();
    let row: Option<(i64, chrono::NaiveDate, i32, Vec<u8>)> = sqlx::query_as(
        "SELECT id, event_date, revision, pdf FROM events WHERE beo_ban_doc < $1 AND pdf IS NOT NULL \
         AND ($2::date IS NULL OR (event_date, id) < ($2, $3)) ORDER BY event_date DESC, id DESC LIMIT 1",
    )
    .bind(BAN_DOC)
    .bind(ngay)
    .bind(truoc_id)
    .fetch_optional(pool)
    .await?;
    let Some((id, ngay, lan, pdf)) = row else { return Ok(None) };
    let kq = tokio::task::spawn_blocking(move || doc(&pdf)).await.unwrap_or_else(|e| Err(e.to_string()));
    let b = match kq {
        Ok(b) => Some(b),
        Err(e) => {
            tracing::warn!("Đọc lại BEO: phiếu số {id} không đọc được: {e}");
            None
        }
    };
    let b_ref = b.as_ref();
    let mut doc_duoc = b.is_some();
    // `revision` và `beo_ban_doc`: phiếu vừa được quét mail ghi đè trong lúc đọc thì thôi, dữ liệu mới hơn thắng.
    sqlx::query(
        "UPDATE events SET beo_ban_doc = $1, \
            guests_guaranteed = COALESCE($2, guests_guaranteed), guests_reserve = COALESCE($3, guests_reserve), \
            menu_text = COALESCE(NULLIF($4, ''), menu_text), drinks_text = COALESCE(NULLIF($5, ''), drinks_text), \
            arrangement_text = COALESCE(NULLIF($6, ''), arrangement_text), \
            service_text = COALESCE(NULLIF($7, ''), service_text), \
            specifics_text = COALESCE(NULLIF($8, ''), specifics_text) \
         WHERE id = $9 AND revision = $10 AND beo_ban_doc < $1",
    )
    .bind(BAN_DOC)
    .bind(b_ref.and_then(|b| b.guests_guaranteed))
    .bind(b_ref.and_then(|b| b.guests_reserve))
    .bind(b_ref.map(|b| b.menu.clone()))
    .bind(b_ref.map(|b| b.drinks.clone()))
    .bind(b_ref.map(|b| b.arrangement.clone()))
    .bind(b_ref.map(|b| b.service_style.clone()))
    .bind(b_ref.map(|b| b.specifics.clone()))
    .bind(id)
    .bind(lan)
    .execute(pool)
    .await
    .map(|_| ())
    .or_else(|e| match e {
        // Database từ chối riêng phiếu này: ghi log rồi làm phiếu kế tiếp (lần khởi động sau thử lại).
        sqlx::Error::Database(d) => {
            tracing::error!("Đọc lại BEO: phiếu số {id} không lưu được: {d}");
            doc_duoc = false;
            Ok(())
        }
        e => Err(e),
    })?;
    Ok(Some(((ngay, id), doc_duoc)))
}

/// Đọc lại mọi phiếu cũ: (số phiếu đọc được, số phiếu không đọc được).
async fn tat_ca(main: &PgPool) -> Result<(u32, u32), String> {
    let (mut duoc, mut hong) = (0, 0);
    let mut moc = None;
    loop {
        // Xin quyền ghi theo từng phiếu để không giữ chỗ lâu khi admin chuyển nhóm sang database khác.
        let w = routing::writer_with(NHOM, main)?;
        match mot_phieu(&w.pool, moc, beo_parser::parse_beo_pdf).await.map_err(|e| e.to_string())? {
            None => return Ok((duoc, hong)),
            Some((m, ok)) => {
                moc = Some(m);
                if ok {
                    duoc += 1
                } else {
                    hong += 1
                }
            }
        }
    }
}

/// Khởi động: chạy nền, lỗi chỉ ghi log (không dừng app); lần khởi động sau làm tiếp phần còn lại.
pub fn chay_nen(main: PgPool) {
    tokio::spawn(async move {
        match tat_ca(&main).await {
            Ok((0, 0)) => {}
            Ok((duoc, hong)) => tracing::info!("Đọc lại BEO đã lưu: {duoc} phiếu xong, {hong} phiếu không đọc được."),
            Err(e) => tracing::error!("Đọc lại BEO đã lưu bị dừng: {e}"),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_visual::server::events::{db_scratch, mau_beo, upsert};

    fn doc_gia(pdf: &[u8]) -> Result<Beo, String> {
        match pdf {
            b"hong" => Err("không đọc được".into()),
            b"trong" => Ok(Beo { guests_guaranteed: None, guests_reserve: None, ..mau_beo(None) }),
            _ => Ok(Beo { guests_guaranteed: Some(260), guests_reserve: Some(10), event_name: "KHÔNG ĐƯỢC GHI".into(), ..mau_beo(None) }),
        }
    }

    #[tokio::test]
    async fn doc_lai_phieu_cu_mot_lan() {
        let Some(pool) = db_scratch("t_doc_lai").await else {
            eprintln!("bỏ qua: không có TEST_DATABASE_URL");
            return;
        };
        for (hd, pdf) in [("A", &b"moi"[..]), ("B", b"hong"), ("C", b"trong"), ("D", b"moi")] {
            upsert(&pool, &mau_beo(Some(hd)), Some(pdf)).await.unwrap();
        }
        // A, B: phiếu cũ chưa có số khách; C: phiếu cũ đã có số khách; D: vừa quét bằng bản đọc hiện tại.
        sqlx::query("UPDATE events SET beo_ban_doc = 0 WHERE contract_no <> 'D'").execute(&pool).await.unwrap();
        sqlx::query("UPDATE events SET guests_guaranteed = NULL, guests_reserve = NULL WHERE contract_no IN ('A','B')").execute(&pool).await.unwrap();

        let (mut moc, mut kq) = (None, Vec::new());
        while let Some((m, ok)) = mot_phieu(&pool, moc, doc_gia).await.unwrap() {
            moc = Some(m);
            kq.push(ok);
        }
        kq.sort();
        assert_eq!(kq, [false, true, true]);
        let r: Vec<(String, Option<i32>, Option<i32>, i32, String)> =
            sqlx::query_as("SELECT contract_no, guests_guaranteed, guests_reserve, beo_ban_doc, event_name FROM events ORDER BY contract_no")
                .fetch_all(&pool)
                .await
                .unwrap();
        let so: Vec<_> = r.iter().map(|x| (x.0.as_str(), x.1, x.2)).collect();
        assert_eq!(so, [("A", Some(260), Some(10)), ("B", None, None), ("C", Some(300), Some(20)), ("D", Some(300), Some(20))]);
        assert!(r.iter().all(|x| x.3 == BAN_DOC && x.4 == mau_beo(None).event_name));
        // Lần khởi động sau: không còn phiếu nào.
        assert!(mot_phieu(&pool, None, doc_gia).await.unwrap().is_none());
        sqlx::query("DROP SCHEMA t_doc_lai CASCADE").execute(&pool).await.unwrap();
    }
}
