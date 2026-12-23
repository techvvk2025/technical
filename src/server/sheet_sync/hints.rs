//! TASK-182: fixed "how to fix" sentence for each kind of sheet problem (shown in Chi tiết lỗi).

use crate::server::import::report::IssueCode;

pub fn hint(code: IssueCode) -> &'static str {
    match code {
        IssueCode::MissingId => "Điền ID thiết bị vào ô này (đúng mã trong Danh sách thiết bị), rồi đồng bộ lại.",
        IssueCode::UnknownId => "ID này chưa có trong Danh sách thiết bị. Thêm thiết bị đó vào Danh sách thiết bị hoặc sửa lại ID cho đúng, rồi đồng bộ lại.",
        IssueCode::BadDate => "Nhập lại ngày theo dạng ngày/tháng/năm, ví dụ 05/01/2026, và kiểm tra ngày có thật trong lịch.",
        IssueCode::FutureDate => "Ngày này nằm ở tương lai. Kiểm tra lại năm hoặc tháng đã gõ, rồi đồng bộ lại.",
        IssueCode::CodeFormat => "Mã chỉ gồm chữ không dấu, số, dấu gạch ngang hoặc gạch dưới, không có khoảng trắng; nên viết hoa. Sửa lại mã trong ô này.",
        IssueCode::Duplicate => "ID này đã xuất hiện ở dòng phía trên. Xoá dòng thừa hoặc đổi ID nếu đây là thiết bị khác; còn trùng thì ứng dụng không nhận dòng nào của ID này.",
        IssueCode::BadFrequency => "Ghi tần suất dạng \"6 tháng\", \"1 năm\", hoặc \"Không áp dụng\"; hoặc để trống.",
        IssueCode::MissingColumn => "Đổi tiêu đề cột trong sheet cho đúng tên cột bắt buộc (giữ nguyên chữ), hoặc thêm cột còn thiếu, rồi bấm Kiểm tra lại.",
        IssueCode::WrongSheet => "Sheet đang trỏ tới không đúng loại. Kiểm tra lại Sheet ID và tên tab của nguồn này trong Sửa nguồn.",
        IssueCode::Unreadable => "Kiểm tra Sheet ID, tên tab và việc đã chia sẻ sheet cho tài khoản dịch vụ chưa, rồi bấm Kiểm tra lại.",
        IssueCode::KeyError => "Khóa Google của ứng dụng đang lỗi hoặc chưa có, nên chưa đọc được sheet. Vào tab Cài đặt, mục Khóa Google: thêm hoặc thay khóa, rồi bấm Kiểm tra lại.",
        IssueCode::MissingValue => "Điền giá trị còn thiếu vào ô này rồi đồng bộ lại.",
        IssueCode::HiddenEquipment => "Thiết bị này đang ẩn trong ứng dụng nên bị bỏ qua. Đổi ID trong sheet hoặc nhờ quản trị khôi phục thiết bị.",
        IssueCode::Other => "Xem lại ô này trong sheet rồi đồng bộ lại.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_has_a_hint() {
        for c in IssueCode::ALL {
            assert!(!hint(c).trim().is_empty(), "{c:?}");
            assert_eq!(IssueCode::from_str(c.as_str()), c);
        }
        assert_eq!(IssueCode::from_str("whatever"), IssueCode::Other);
    }
}
