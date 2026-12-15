// Cấu hình trang chủ (/). Sửa file này để đổi tên ứng dụng và chữ chân trang.
//
// - Đổi chữ: sửa các hằng số APP_NAME, FOOTER_RIGHT bên dưới.
// - Các khối của trang chủ (sáu thẻ chi tiết, biểu đồ tuần, sắp đến hạn, quá hạn, theo nhóm, lịch tiệc, lịch tháng,
//   hoạt động) nằm ở src/home/blocks.rs; mỗi khối gắn với một tính năng và tự ẩn khi tính năng đó bị tắt.

pub const APP_NAME: &str = "TECH // VẬN HÀNH";
pub const FOOTER_RIGHT: &str = "Bộ phận Kỹ Thuật";
