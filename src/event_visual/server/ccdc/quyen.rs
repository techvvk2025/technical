//! BẢO MẬT: quyền xem / sửa CHECKS-CC-DC (lựa chọn 9a, 19/12/2026).
//! - Admin xem và sửa mọi bộ phận.
//! - Người không thuộc bộ phận nào (không phải admin) không xem được.
//! - Người trong bộ phận chỉ xem phần bộ phận mình; sửa được khi là trưởng bộ phận hoặc được chọn ở "Người được sửa".
//! - Trưởng bộ phận chọn người được sửa trong bộ phận mình; admin chọn cho mọi bộ phận.
//! Quyền đọc lại từ database chính ở mỗi lần gọi (không dựa vào bộ nhớ đệm phiên), giống `server::auth::departments`.

use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::server::auth::users::AuthUser;

/// Câu trả cho người chưa thuộc bộ phận nào.
pub const KHONG_BO_PHAN: &str = "Bạn chưa thuộc bộ phận nào nên chưa xem được CHECKS-CC-DC. Báo quản trị viên xếp bộ phận.";
pub const KHONG_SUA: &str = "Bạn không được sửa phần này của CHECKS-CC-DC.";

/// Một bộ phận (bảng departments ở database chính).
#[derive(Clone, Debug, PartialEq)]
pub struct BoPhan {
    pub id: Uuid,
    pub ma: String,
    pub ten: String,
    pub mau: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Quyen {
    pub user_id: Uuid,
    pub admin: bool,
    pub bo_phan: Option<BoPhan>,
    pub truong: bool,
    /// được chọn ở "Người được sửa" của bộ phận mình
    pub duoc_sua: bool,
}

impl Quyen {
    /// Mã các bộ phận được xem (trong `tat_ca` = mọi bộ phận đang dùng).
    pub fn xem(&self, tat_ca: &[BoPhan]) -> Vec<BoPhan> {
        if self.admin {
            tat_ca.to_vec()
        } else {
            self.bo_phan.iter().cloned().collect()
        }
    }

    pub fn xem_ma(&self, ma: &str) -> bool {
        self.admin || self.bo_phan.as_ref().is_some_and(|b| b.ma == ma)
    }

    /// Sửa Danh mục / Thông số tiêu chuẩn của bộ phận mã `ma`.
    pub fn sua(&self, ma: &str) -> bool {
        self.admin || (self.xem_ma(ma) && (self.truong || self.duoc_sua))
    }

    /// Sửa bảng Sảnh – số line (dùng chung mọi bộ phận): admin hoặc người sửa được bộ phận mình.
    pub fn sua_sanh(&self) -> bool {
        self.admin || (self.bo_phan.is_some() && (self.truong || self.duoc_sua))
    }

    /// Bỏ mọi quyền sửa (Admin giữ nguyên).
    pub fn chi_xem(&mut self) {
        self.truong = false;
        self.duoc_sua = false;
    }

    /// Chọn / bỏ người được sửa của bộ phận `id`.
    pub fn chon_nguoi(&self, id: Uuid) -> bool {
        self.admin || (self.truong && self.bo_phan.as_ref().is_some_and(|b| b.id == id))
    }
}

/// Đọc quyền của người đang đăng nhập. Err = không được xem (câu cho người dùng).
pub async fn doc(main: &PgPool, user: &AuthUser) -> Result<Quyen, String> {
    let row: Option<(bool, Option<Uuid>, Option<String>, Option<String>, Option<String>, Option<bool>)> = sqlx::query_as(
        "SELECT u.is_department_head, d.id, d.code, d.name, d.color, d.is_active \
         FROM users u LEFT JOIN departments d ON d.id = u.department_id WHERE u.id = $1",
    )
    .bind(user.id)
    .fetch_optional(main)
    .await
    .map_err(|e| e.to_string())?;
    let (truong, did, ma, ten, mau, active) = row.unwrap_or((false, None, None, None, None, None));
    let bo_phan = match (did, ma, ten, mau, active) {
        (Some(id), Some(ma), Some(ten), Some(mau), Some(true)) => Some(BoPhan { id, ma, ten, mau }),
        _ => None,
    };
    let admin = user.role.is_admin();
    if !admin && bo_phan.is_none() {
        return Err(KHONG_BO_PHAN.to_string());
    }
    let duoc_sua = match &bo_phan {
        Some(b) => sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM ccdc_nguoi_sua WHERE user_id = $1 AND department_id = $2)")
            .bind(user.id)
            .bind(b.id)
            .fetch_one(main)
            .await
            .map_err(|e| e.to_string())?,
        None => false,
    };
    Ok(Quyen { user_id: user.id, admin, truong: truong && bo_phan.is_some(), bo_phan, duoc_sua })
}

/// Các bộ phận đang dùng, theo thứ tự của trang Bộ phận.
pub async fn bo_phan_tat_ca(main: &PgPool) -> Result<Vec<BoPhan>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String, String)> =
        sqlx::query_as("SELECT id, code, name, color FROM departments WHERE is_active ORDER BY sort_order, lower(name)").fetch_all(main).await?;
    Ok(rows.into_iter().map(|(id, ma, ten, mau)| BoPhan { id, ma, ten, mau }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bp(ma: &str) -> BoPhan {
        BoPhan { id: Uuid::from_u128(ma.len() as u128), ma: ma.into(), ten: ma.into(), mau: "#000000".into() }
    }

    #[test]
    fn quyen_theo_9a() {
        let all = vec![bp("KT"), bp("FB"), bp("KIT")];
        let admin = Quyen { user_id: Uuid::nil(), admin: true, bo_phan: None, truong: false, duoc_sua: false };
        assert_eq!(admin.xem(&all).len(), 3);
        assert!(admin.sua("FB") && admin.sua_sanh() && admin.chon_nguoi(all[1].id));

        let thanh_vien = Quyen { user_id: Uuid::nil(), admin: false, bo_phan: Some(bp("KT")), truong: false, duoc_sua: false };
        assert_eq!(thanh_vien.xem(&all), vec![bp("KT")]);
        assert!(thanh_vien.xem_ma("KT") && !thanh_vien.xem_ma("FB"));
        assert!(!thanh_vien.sua("KT") && !thanh_vien.sua_sanh());

        let nguoi_sua = Quyen { duoc_sua: true, ..thanh_vien.clone() };
        assert!(nguoi_sua.sua("KT") && !nguoi_sua.sua("FB") && nguoi_sua.sua_sanh());
        assert!(!nguoi_sua.chon_nguoi(bp("KT").id));

        let mut truong = Quyen { truong: true, ..thanh_vien };
        assert!(truong.sua("KT") && !truong.sua("FB"));
        assert!(truong.chon_nguoi(bp("KT").id) && !truong.chon_nguoi(bp("KIT").id));
        truong.chi_xem();
        assert!(truong.xem_ma("KT") && !truong.sua("KT") && !truong.sua_sanh() && !truong.chon_nguoi(bp("KT").id));
    }
}
