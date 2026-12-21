//! LOGIC: sửa L025 (người dùng chọn a, 21/12/2026). Bản cập nhật 0001 của nhóm `kho_cc_dc` tạo sẵn 4 dòng tấm sân
//! khấu / catwalk với mã bộ phận "KT" viết cứng. Bước này đổi "KT" sang mã của bộ phận có tên "Kỹ thuật" (so tên bỏ
//! dấu, không phân biệt hoa thường).
//!
//! Vì sao là code Rust chứ không phải file SQL trong `migrations_nhom/kho_cc_dc/`: bảng bộ phận (`departments`) ở
//! database chính, còn nhóm `kho_cc_dc` có thể nằm ở database riêng, nên một câu SQL không đọc được cả hai (điểm tự
//! chọn khi viết code). Chạy lúc khởi động, ngay sau bản cập nhật theo nhóm (`main.rs`), mỗi lần khởi động đều kiểm
//! lại (không còn dòng "KT" thì không làm gì).
//! - Đúng một bộ phận tên "Kỹ thuật": đổi `bo_phan` của 4 dòng (chỉ dòng còn "KT"), ghi Nhật ký thay đổi.
//! - Không có hoặc có từ 2 bộ phận như vậy: không đổi, mục D (Quản trị › Nguồn dữ liệu › Nhóm dữ liệu) báo ở dòng nhóm.

use sqlx::PgPool;

use super::du_lieu::NHOM;
use super::super::matching::fold;
use crate::server::databases::{checks, routing};

/// Mã viết cứng của bản cập nhật 0001.
pub const MA_CU: &str = "KT";
/// ID của 4 dòng tấm sân khấu / catwalk do bản cập nhật 0001 tạo.
pub const DONG: [&str; 4] = ["KT-CH-SKT-00001", "KT-CH-SKT-00002", "KT-CH-CT-00001", "KT-CH-CT-00002"];

/// Chọn mã bộ phận "Kỹ thuật" trong `(mã, tên)`. Err = câu báo cho mục D.
pub fn chon_ky_thuat(ds: &[(String, String)]) -> Result<String, String> {
    let dich = fold("Kỹ thuật");
    let khop: Vec<&(String, String)> = ds.iter().filter(|(_, ten)| fold(ten) == dich).collect();
    match khop.as_slice() {
        [(ma, _)] => Ok(ma.clone()),
        [] => Err(format!(
            "CHECKS-CC-DC: chưa đổi mã bộ phận \"{MA_CU}\" của 4 dòng tấm sân khấu / catwalk vì không có bộ phận nào tên \"Kỹ thuật\". Thêm hoặc đổi tên bộ phận ở trang Bộ phận rồi khởi động lại app."
        )),
        nhieu => Err(format!(
            "CHECKS-CC-DC: chưa đổi mã bộ phận \"{MA_CU}\" của 4 dòng tấm sân khấu / catwalk vì có {} bộ phận cùng tên \"Kỹ thuật\" ({}). Chỉ để lại một bộ phận tên này rồi khởi động lại app.",
            nhieu.len(),
            nhieu.iter().map(|(ma, _)| ma.as_str()).collect::<Vec<_>>().join(", ")
        )),
    }
}

/// Chạy bước sửa trên database đang giữ nhóm. Ok = số dòng đã đổi.
pub async fn sua(main: &PgPool) -> Result<u64, String> {
    if routing::blocked(NHOM).is_some() {
        return Ok(0); // bản cập nhật nhóm lỗi: mục D đã báo dòng lỗi riêng
    }
    let kho = routing::pool_or(NHOM, main);
    let dong: Vec<String> = DONG.iter().map(|s| s.to_string()).collect();
    let con: i64 = sqlx::query_scalar("SELECT count(*) FROM ccdc_thiet_bi WHERE bo_phan = $1 AND ma = ANY($2)")
        .bind(MA_CU)
        .bind(&dong)
        .fetch_one(&kho)
        .await
        .map_err(|e| format!("đọc danh mục CC-DC: {e}"))?;
    if con == 0 {
        checks::set_note(NHOM, None);
        return Ok(0);
    }
    let ds: Vec<(String, String)> =
        sqlx::query_as("SELECT code, name FROM departments WHERE is_active").fetch_all(main).await.map_err(|e| format!("đọc bộ phận: {e}"))?;
    let ma = match chon_ky_thuat(&ds) {
        Ok(m) => m,
        Err(cau) => {
            checks::set_note(NHOM, Some(cau));
            return Ok(0);
        }
    };
    checks::set_note(NHOM, None);
    if ma == MA_CU {
        return Ok(0);
    }
    let w = routing::writer_with(NHOM, main)?;
    let n = sqlx::query("UPDATE ccdc_thiet_bi SET bo_phan = $1, updated_at = now() WHERE bo_phan = $2 AND ma = ANY($3)")
        .bind(&ma)
        .bind(MA_CU)
        .bind(&dong)
        .execute(&w.pool)
        .await
        .map_err(|e| format!("đổi mã bộ phận: {e}"))?
        .rows_affected();
    drop(w);
    if n > 0 {
        let _ = sqlx::query(
            "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) VALUES (NULL, 'event', NULL, 'UPDATE', $1, $2)",
        )
        .bind(format!("CHECKS-CC-DC: app tự đổi mã bộ phận \"{MA_CU}\" của {n} dòng tấm sân khấu / catwalk sang bộ phận Kỹ thuật (L025)"))
        .bind(serde_json::json!({ "bo_phan": [MA_CU, ma] }))
        .execute(main)
        .await;
    }
    Ok(n)
}

/// Khởi động: chạy `sua`, lỗi chỉ ghi log (không dừng app).
pub async fn chay_khi_khoi_dong(main: &PgPool) {
    match sua(main).await {
        Ok(n) if n > 0 => tracing::info!("CHECKS-CC-DC: đã đổi mã bộ phận KT của {n} dòng sang bộ phận Kỹ thuật (L025)."),
        Ok(_) => {}
        Err(e) => tracing::error!("CHECKS-CC-DC: bước đổi mã bộ phận KT lỗi: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bp(ma: &str, ten: &str) -> (String, String) {
        (ma.to_string(), ten.to_string())
    }

    #[test]
    fn chon_dung_mot_bo_phan_ky_thuat() {
        assert_eq!(chon_ky_thuat(&[bp("FB", "F&B"), bp("TECH", "KỸ THUẬT")]), Ok("TECH".to_string()));
        assert_eq!(chon_ky_thuat(&[bp("kt2", "  kỹ   Thuật ")]), Ok("kt2".to_string()));
        let khong = chon_ky_thuat(&[bp("FB", "F&B"), bp("KTT", "Kỹ thuật điện")]).unwrap_err();
        assert!(khong.contains("không có bộ phận"), "{khong}");
        let hai = chon_ky_thuat(&[bp("A", "Ky thuat"), bp("B", "Kỹ Thuật")]).unwrap_err();
        assert!(hai.contains("2 bộ phận") && hai.contains("A, B"), "{hai}");
    }
}
