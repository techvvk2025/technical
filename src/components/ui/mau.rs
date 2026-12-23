//! Màu theo NỘI DUNG của ô và khối ở Trang chủ, trang Tổng quan (`docs/giao-dien/tieu-chuan-thiet-ke.md` mục 1).
//! Một bảng duy nhất, tra theo tên mục: cùng một nội dung thì cùng một màu ở mọi ứng dụng. Mã màu: `.sac-*` trong `style/tailwind.css`.

/// (chữ đầu của tên mục, viết thường; lớp màu). Dòng cụ thể hơn đặt trước.
const BANG_MAU: &[(&str, &str)] = &[
    // Đỏ: đã trễ, đã hết hạn
    ("trễ hạn", "sac-do"),
    ("hết hạn", "sac-do"),
    // Vàng: sắp tới hạn, đang chờ người làm
    ("sắp đến hạn", "sac-vang"),
    ("sắp hết hạn", "sac-vang"),
    ("cần gia hạn", "sac-vang"),
    ("cần kiểm tra", "sac-vang"),
    ("chờ xử lý", "sac-vang"),
    ("mới báo", "sac-vang"),
    // Xanh lá: xong, còn tốt
    ("đã hoàn thành", "sac-xanh-la"),
    ("còn hiệu lực", "sac-xanh-la"),
    ("đã đóng", "sac-xanh-la"),
    // Xanh dương: kế hoạch, đang làm, sắp tới
    ("kế hoạch", "sac-xanh-duong"),
    ("đang sửa", "sac-xanh-duong"),
    ("sắp tới", "sac-xanh-duong"),
    ("7 ngày tới", "sac-xanh-duong"),
    // Tím: chờ duyệt
    ("đang chờ duyệt", "sac-tim"),
    // Chuyển đổi dữ liệu
    ("giống", "sac-xanh-la"),
    ("dòng của bảng mới", "sac-xanh-la"),
    ("gần giống", "sac-vang"),
    ("chỉ có ở bảng dữ liệu", "sac-do"),
    ("chỉ có ở bảng cần điền", "sac-xanh-duong"),
    ("thêm dòng", "sac-xanh-la"),
    ("sửa ô", "sac-xanh-duong"),
    ("chưa duyệt", "sac-vang"),
    // Cam: hôm nay
    ("hôm nay", "sac-cam"),
    // Xám: đã qua
    ("đã diễn ra", "sac-xam"),
    // Năng Lượng: theo nguồn
    ("điện w cafe", "sac-nau"),
    ("w cafe", "sac-nau"),
    ("điện", "sac-vang"),
    ("nước thải", "sac-xam"),
    ("nước", "sac-xanh-duong"),
];

/// Lớp màu của một mục; chuỗi rỗng = nội dung chung (tổng số…), giữ màu của ứng dụng.
pub fn mau_theo_ten(ten: &str) -> &'static str {
    let ten = ten.trim().to_lowercase();
    BANG_MAU.iter().find(|(dau, _)| ten.starts_with(dau)).map(|(_, lop)| *lop).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mau_theo_noi_dung() {
        for (ten, lop) in [
            ("Trễ hạn", "sac-do"),
            ("Sắp hết hạn", "sac-vang"),
            ("Đã đóng trong tháng 12", "sac-xanh-la"),
            ("Đang chờ duyệt", "sac-tim"),
            ("Điện · Tổng Kw", "sac-vang"),
            ("Điện W Cafe · Tổng W-Cafe (Kw)", "sac-nau"),
            ("Nước thải · Tổng/m3", "sac-xam"),
            ("Nước thủy cục · Tổng/m3", "sac-xanh-duong"),
            ("Tổng số hồ sơ", ""),
            ("Cần xử lý hôm nay", ""),
        ] {
            assert_eq!(mau_theo_ten(ten), lop, "{ten}");
        }
    }

    #[test]
    fn lop_mau_nao_cung_co_trong_css() {
        let css = include_str!("../../../style/tailwind.css");
        for (ten, lop) in BANG_MAU {
            assert!(css.contains(&format!("\n.{lop} {{")), "style/tailwind.css thiếu .{lop} ({ten})");
        }
    }
}
