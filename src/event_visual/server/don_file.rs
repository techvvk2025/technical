//! LOGIC: xoá file BEO và file layout đã quá thời gian lưu để không đầy dữ liệu (người dùng chốt 23/12/2026: "File thì
//! nên xoá đi. Để thông tin thôi"; "File layout và file mô tả sân khấu cũng xoá luôn").
//!
//! - Chỉ xoá nội dung file (`events.pdf`, `event_layouts.pdf`) của tiệc diễn ra quá `FILE_GIU_NGAY` ngày. Mọi thông tin đọc
//!   từ phiếu và số đo đọc từ layout giữ nguyên. Mô phỏng sân khấu không có file: app vẽ từ các số đo này, nên vẫn mở được.
//! - `event_layouts.pdf` là cột bắt buộc nên file đã xoá được ghi thành rỗng (0 byte), dòng số đo còn nguyên.
//! - Phiếu chưa được đọc lại bằng bản đọc hiện tại (`doc_lai.rs`) thì chưa xoá, để không mất thông tin mới đọc được.

use chrono::{Duration, NaiveDate};
use sqlx::PgPool;

use super::events::today_vn;
use crate::event_visual::api::FILE_GIU_NGAY;
use crate::server::databases::routing;

const NHOM: &str = "tiec";
const MOI: std::time::Duration = std::time::Duration::from_secs(12 * 3600);

/// Tiệc đã quá thời gian lưu file BEO, layout chưa.
pub fn qua_cu(ngay_tiec: NaiveDate, today: NaiveDate) -> bool {
    ngay_tiec < today - Duration::days(FILE_GIU_NGAY)
}

pub async fn phieu_qua_cu(pool: &PgPool, id: i64) -> Result<bool, sqlx::Error> {
    let ngay: Option<NaiveDate> = sqlx::query_scalar("SELECT event_date FROM events WHERE id = $1").bind(id).fetch_optional(pool).await?;
    Ok(ngay.is_some_and(|d| qua_cu(d, today_vn())))
}

/// Xoá file BEO và layout quá cũ, trả số file đã xoá.
async fn don(pool: &PgPool, today: NaiveDate) -> Result<u64, sqlx::Error> {
    let moc = today - Duration::days(FILE_GIU_NGAY);
    let beo = sqlx::query("UPDATE events SET pdf = NULL WHERE pdf IS NOT NULL AND event_date < $1 AND beo_ban_doc >= $2")
        .bind(moc)
        .bind(beo_parser::BAN_DOC)
        .execute(pool)
        .await?;
    let layout = sqlx::query(
        "UPDATE event_layouts l SET pdf = ''::bytea FROM events e WHERE e.id = l.event_id AND e.event_date < $1 AND octet_length(l.pdf) > 0",
    )
    .bind(moc)
    .execute(pool)
    .await?;
    Ok(beo.rows_affected() + layout.rows_affected())
}

async fn mot_lan(main: &PgPool) -> Result<u64, String> {
    // Đang chuyển nhóm Tiệc sang database khác thì bỏ lượt này, lượt sau làm tiếp.
    let w = routing::writer_with(NHOM, main)?;
    don(&w.pool, today_vn()).await.map_err(|e| e.to_string())
}

/// Chạy nền: sau khi khởi động một phút (đợi bước đọc lại phiếu cũ), rồi cứ 12 giờ một lần. Lỗi chỉ ghi log.
pub fn chay_nen(main: PgPool) {
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        loop {
            match mot_lan(&main).await {
                Ok(0) => {}
                Ok(n) => tracing::info!("Đã xoá {n} file BEO, layout quá {FILE_GIU_NGAY} ngày (thông tin phiếu giữ nguyên)."),
                Err(e) => tracing::warn!("Xoá file BEO, layout quá cũ chưa làm được: {e}"),
            }
            tokio::time::sleep(MOI).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_visual::server::events::{db_scratch, mau_beo, store_layout, upsert};

    #[test]
    fn qua_cu_tinh_tu_ngay_tiec() {
        let d = |m, n| NaiveDate::from_ymd_opt(2026, m, n).unwrap();
        assert!(!qua_cu(d(11, 23), d(12, 23)));
        assert!(qua_cu(d(11, 22), d(12, 23)));
        assert!(!qua_cu(d(12, 31), d(12, 23)));
    }

    #[tokio::test]
    async fn chi_xoa_file_qua_cu_giu_thong_tin() {
        let Some(pool) = db_scratch("t_don_file").await else {
            eprintln!("bỏ qua: không có TEST_DATABASE_URL");
            return;
        };
        let today = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        for (hd, lui) in [("CU", 31), ("CHUA_DOC", 31), ("VUA_DU", 30), ("MOI", 0)] {
            let mut b = mau_beo(Some(hd));
            b.event_date = today - Duration::days(lui);
            upsert(&pool, &b, Some(b"%PDF")).await.unwrap();
            assert!(store_layout(&pool, &b, "Layout.pdf", b"%PDF-layout", None).await.unwrap());
        }
        sqlx::query("UPDATE events SET beo_ban_doc = 0 WHERE contract_no = 'CHUA_DOC'").execute(&pool).await.unwrap();
        // Mọi cột trừ `pdf`, để so trước và sau
        let con_lai = "SELECT md5(string_agg((to_jsonb(e) - 'pdf')::text, '|' ORDER BY id)) FROM events e";
        let truoc: String = sqlx::query_scalar(con_lai).fetch_one(&pool).await.unwrap();
        let so_do = "SELECT md5(string_agg((to_jsonb(l) - 'pdf')::text, '|' ORDER BY event_id)) FROM event_layouts l";
        let so_do_truoc: String = sqlx::query_scalar(so_do).fetch_one(&pool).await.unwrap();

        assert_eq!(don(&pool, today).await.unwrap(), 1 + 2);
        let con: Vec<String> = sqlx::query_scalar("SELECT contract_no FROM events WHERE pdf IS NOT NULL ORDER BY contract_no").fetch_all(&pool).await.unwrap();
        assert_eq!(con, ["CHUA_DOC", "MOI", "VUA_DU"]);
        let sau: String = sqlx::query_scalar(con_lai).fetch_one(&pool).await.unwrap();
        assert_eq!(truoc, sau);
        // Layout: dòng số đo còn đủ, chỉ nội dung file của tiệc quá cũ là rỗng
        let so_do_sau: String = sqlx::query_scalar(so_do).fetch_one(&pool).await.unwrap();
        assert_eq!(so_do_truoc, so_do_sau);
        let con_file: Vec<(String, bool)> = sqlx::query_as("SELECT e.contract_no, octet_length(l.pdf) > 0 FROM event_layouts l JOIN events e ON e.id = l.event_id ORDER BY 1").fetch_all(&pool).await.unwrap();
        assert_eq!(con_file.iter().map(|x| (x.0.as_str(), x.1)).collect::<Vec<_>>(), [("CHUA_DOC", false), ("CU", false), ("MOI", true), ("VUA_DU", true)]);
        let id: i64 = sqlx::query_scalar("SELECT id FROM events WHERE contract_no = 'CU'").fetch_one(&pool).await.unwrap();
        assert_eq!(crate::event_visual::server::events::read_layout_pdf(&pool, id).await.unwrap(), None);
        assert_eq!(don(&pool, today).await.unwrap(), 0);
        sqlx::query("DROP SCHEMA t_don_file CASCADE").execute(&pool).await.unwrap();
    }
}
