//! CHECKS-CC-DC (Lịch tiệc): kiểu dữ liệu trao đổi và hàm server (`/api/events/...`, tính năng `events.ccdc`).
//! Không kiểu nào ở đây chứa ID thiết bị theo quy tắc Dữ liệu chung, kiểu đếm hay nhóm: chỉ code máy chủ dùng.
//! `id` của dòng là cột ẩn `an_id` (khóa nối, chỉ để gửi lại khi lưu; giao diện không hiện, file xuất không có).
//! Quyền (9a) kiểm trong `server::ccdc::quyen` ở MỌI hàm, sau `require_user`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Bộ lọc thẻ 1. `pham_vi`: "ngay" | "tuan" | "thang" (giá trị cũ "tiec", "buoi" đọc như "ngay"). `ngay` = YYYY-MM-DD
/// (trống = hôm nay). `bo_phan` = mã bộ phận, trống = Tất cả bộ phận (chỉ admin). `tiec` = tiệc chọn ở ô "Sự kiện"
/// (chỉ phạm vi Ngày; dùng phần tử đầu; None hoặc rỗng = Tất cả).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CcdcQuery {
    pub pham_vi: String,
    pub ngay: String,
    pub bo_phan: String,
    pub tiec: Option<Vec<i64>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoPhanCcdc {
    pub ma: String,
    pub ten: String,
    pub mau: String,
}

/// Một tiệc trong ô "Sự kiện".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TiecCcdc {
    pub id: i64,
    pub sang: bool,
    pub sanh: String,
    pub ten: String,
    pub chon: bool,
}

/// Một cột số của bảng: `kieu` "tiec" (một tiệc: sảnh, tên, loại sự kiện) hoặc "tong" (Tổng sáng / Tổng chiều / Cả ngày / ngày trong tháng / Cả tháng).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CotCcdc {
    pub kieu: String,
    /// buổi của cột (None = không theo buổi)
    pub sang: Option<bool>,
    pub sanh: String,
    pub ten: String,
    pub phu: String,
}

/// Một dòng thiết bị: số từng cột (None = tiệc không tính vì thiếu tiêu chuẩn), Có trong kho, số thiếu từng cột Kết quả (0 = Đủ).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HangCcdc {
    pub ten: String,
    pub so: Vec<Option<i32>>,
    pub kho: i32,
    pub ket_qua: Vec<i32>,
}

/// Một tiệc chưa có trong tiêu chuẩn (10c-a).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThieuCcdc {
    pub ngay: String,
    pub buoi: String,
    pub ten: String,
    pub loai: String,
    pub bo_phan: Vec<String>,
    pub ly_do: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CcdcView {
    pub pham_vi: String,
    /// YYYY-MM-DD đang xem
    pub ngay: String,
    /// "Thứ 2, 14/12/2026" hoặc "Tháng 12/2026"
    pub nhan_ngay: String,
    pub truoc: String,
    pub sau: String,
    pub hom_nay: String,
    pub bo_phan: String,
    pub bo_phan_chon: Vec<BoPhanCcdc>,
    /// có mục "Tất cả bộ phận" (admin)
    pub tat_ca: bool,
    /// tiệc trong ngày cho ô "Sự kiện" (chỉ phạm vi Ngày)
    pub tiec: Vec<TiecCcdc>,
    /// tiệc đang chọn ở ô "Sự kiện"; None = Tất cả
    pub tiec_chon: Option<i64>,
    /// bảng thu gọn (Tên · Có trong kho · Tổng SL Sáng · Chiều · Ngày, mỗi cột một ô kết quả)
    pub gon: bool,
    pub cot: Vec<CotCcdc>,
    pub ket_qua_cot: Vec<String>,
    pub hang: Vec<HangCcdc>,
    pub thieu: Vec<ThieuCcdc>,
}

/// File xuất: tên file và nội dung base64 (trình duyệt tải bằng đường dẫn data:).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CcdcFile {
    pub ten: String,
    pub base64: String,
}

/// Một dòng Danh mục thiết bị (ô 11).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThietBiCcdc {
    /// cột ẩn; trống = dòng mới chưa lưu
    pub id: String,
    pub ten: String,
    pub bo_phan: String,
    pub co_trong_kho: i32,
    pub cong_du_phong: bool,
    pub hien: bool,
    /// số tấm sân khấu / catwalk app tự tính: không có cột ở Thông số tiêu chuẩn
    pub tu_tinh: bool,
    pub sua_duoc: bool,
}

/// Một dòng Thông số tiêu chuẩn (ô 6). `so_luong` = (id thiết bị, số), theo thứ tự `thiet_bi_cot` của `CcdcSettings`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TieuChuanCcdc {
    pub id: String,
    pub loai_su_kien: String,
    pub bo_phan: String,
    pub so_line: i32,
    pub khach_tu: Option<i32>,
    pub khach_den: Option<i32>,
    pub du_phong: Option<i32>,
    pub so_luong: Vec<(String, Option<i32>)>,
}

/// Sảnh nhập tay (ô 14).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SanhCcdc {
    pub id: String,
    pub ten: String,
    pub so_line: Option<i32>,
}

/// Người được sửa (ô 12): `nhan` = "Trưởng bộ phận …" hoặc họ tên; `bo_duoc` = có nút bỏ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NguoiSuaCcdc {
    pub user_id: String,
    pub bo_phan_id: String,
    pub nhan: String,
    pub bo_duoc: bool,
}

/// Người có thể chọn thêm (cùng bộ phận).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UngVienCcdc {
    pub user_id: String,
    pub bo_phan_id: String,
    pub nhan: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CcdcSettings {
    /// tên nhóm dữ liệu (đổi tên được ở mục D) và "Database riêng" / "Database chính"
    pub nguon: String,
    pub nguon_noi: String,
    pub nguoi_sua: Vec<NguoiSuaCcdc>,
    pub ung_vien: Vec<UngVienCcdc>,
    pub bo_phan_chon: Vec<BoPhanCcdc>,
    pub tat_ca: bool,
    /// mã các bộ phận người này sửa được (thêm thiết bị, Thông số tiêu chuẩn)
    pub sua_bo_phan: Vec<String>,
    pub thiet_bi: Vec<ThietBiCcdc>,
    /// sảnh cố định (tên, số line)
    pub sanh_co_dinh: Vec<(String, i32)>,
    pub sanh: Vec<SanhCcdc>,
    pub sua_sanh: bool,
    /// bộ phận đang lọc ở Thông số tiêu chuẩn
    pub bo_phan_tc: String,
    pub sua_tc: bool,
    /// (id, tên) thiết bị làm cột của Thông số tiêu chuẩn
    pub thiet_bi_cot: Vec<(String, String)>,
    pub tieu_chuan: Vec<TieuChuanCcdc>,
}

/// Thẻ 1 "Số lượng thiết bị dùng cho tiệc".
#[server(prefix = "/api/events")]
pub async fn ccdc_so_luong(q: CcdcQuery) -> Result<CcdcView, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::event_visual::server::ccdc::so_luong(&user, q).await
}

/// Xuất Excel bảng của thẻ 1 (không có ID, không có cột ẩn).
#[server(prefix = "/api/events")]
pub async fn ccdc_xuat_excel(q: CcdcQuery) -> Result<CcdcFile, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::event_visual::server::ccdc::xuat_excel(&user, q).await
}

/// Thẻ 2 "Cài đặt". `bo_phan_tc` = bộ phận lọc ở Thông số tiêu chuẩn (trống = bộ phận đầu tiên được xem).
#[server(prefix = "/api/events")]
pub async fn ccdc_cai_dat(bo_phan_tc: String) -> Result<CcdcSettings, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::event_visual::server::ccdc::cai_dat(&user, bo_phan_tc).await
}

/// Lưu Danh mục thiết bị (dòng có `id` trống là thiết bị mới; app tạo ID sau khi kiểm trùng).
#[server(prefix = "/api/events")]
pub async fn ccdc_luu_danh_muc(dong: Vec<ThietBiCcdc>) -> Result<String, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::event_visual::server::ccdc::luu_danh_muc(&user, dong).await
}

/// Bỏ một thiết bị khỏi danh mục CC-DC (không đụng Danh sách thiết bị tổng). Còn số lượng trong Thông số tiêu chuẩn thì từ chối.
#[server(prefix = "/api/events")]
pub async fn ccdc_xoa_thiet_bi(id: String) -> Result<String, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::event_visual::server::ccdc::xoa_thiet_bi(&user, id).await
}

/// Lưu Thông số tiêu chuẩn của một bộ phận. Dòng đã có mà xóa trống Loại sự kiện thì bỏ dòng đó.
#[server(prefix = "/api/events")]
pub async fn ccdc_luu_tieu_chuan(bo_phan: String, dong: Vec<TieuChuanCcdc>) -> Result<String, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::event_visual::server::ccdc::luu_tieu_chuan(&user, bo_phan, dong).await
}

/// Lưu bảng Sảnh – số line (danh sách đầy đủ: sảnh không còn trong danh sách bị xóa).
#[server(prefix = "/api/events")]
pub async fn ccdc_luu_sanh(dong: Vec<SanhCcdc>) -> Result<String, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::event_visual::server::ccdc::luu_sanh(&user, dong).await
}

/// Thêm (`them` = true) hoặc bỏ một người được sửa của bộ phận (admin, hoặc trưởng của bộ phận đó).
#[server(prefix = "/api/events")]
pub async fn ccdc_nguoi_sua(bo_phan_id: String, user_id: String, them: bool) -> Result<String, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::event_visual::server::ccdc::nguoi_sua(&user, bo_phan_id, user_id, them).await
}
