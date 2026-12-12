// Cấu hình trang chủ (/). Sửa file này để đổi tên, ẩn hoặc đổi thứ tự thẻ số.
//
// - Đổi chữ: sửa các hằng số APP_NAME, SUBTITLE, FOOTER_RIGHT bên dưới.
// - Ẩn một thẻ số: xoá dòng của thẻ đó trong KPIS. Đổi thứ tự: đổi thứ tự các dòng.
// - Các khối còn lại (biểu đồ tuần, sắp đến hạn, theo nhóm, lịch tiệc, sự kiện tuần, hoạt động) nằm ở src/home/blocks.rs;
//   mỗi khối gắn với một tính năng và tự ẩn khi tính năng đó bị tắt.
// - Nhãn của thẻ số có kèm tháng/năm nên nằm trong src/home/kpi.rs (hàm kpi_view).

pub const APP_NAME: &str = "TECH // VẬN HÀNH";
pub const SUBTITLE: &str = "// BẢO TRÌ & SỰ KIỆN";
pub const FOOTER_RIGHT: &str = "TECH-GOP-NEW // TRANG CHỦ";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum KpiKind {
    Equipment,
    MonthDue,
    Overdue,
    CompletionRate,
}

/// Các thẻ số hiện trên trang chủ, theo thứ tự từ trái sang phải.
pub const KPIS: &[KpiKind] = &[
    KpiKind::Equipment,
    KpiKind::MonthDue,
    KpiKind::Overdue,
    KpiKind::CompletionRate,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_shows_four_kpis() {
        assert_eq!(KPIS.len(), 4);
    }
}
