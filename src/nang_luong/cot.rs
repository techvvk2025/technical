//! Bốn file Google Sheet của Năng Lượng và cột của từng file. Đây là chỗ DUY NHẤT khai cột: đọc Sheet, bảng trên trang,
//! thẻ điện thoại, file xuất và hướng dẫn cài đặt đều lấy từ đây. Tên cột theo Sheet người dùng gửi 15/12/2026.
//! Cột "CHỈ SỐ CỦ" / "CHỈ SỐ CŨ" không dùng (người dùng: "sau này bỏ cột này").

/// Tiền tố của `sheet_sources.kind` thuộc Năng Lượng.
const KIND_PREFIX: &str = "energy_";

/// Cách hiện một cột số.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum So {
    /// Chỉ số đồng hồ, lượng tiêu thụ, số line: giữ tối đa 2 số lẻ
    Luong,
    /// Tiền: làm tròn đồng
    Tien,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cot {
    /// Tên cột trong Sheet (so khớp không phân biệt hoa thường, khoảng trắng, xuống dòng)
    pub sheet: &'static str,
    /// Tên hiện trên trang
    pub ten: &'static str,
    pub so: So,
}

const fn luong(sheet: &'static str, ten: &'static str) -> Cot {
    Cot { sheet, ten, so: So::Luong }
}
const fn tien(sheet: &'static str, ten: &'static str) -> Cot {
    Cot { sheet, ten, so: So::Tien }
}

pub const COT_NGAY: &str = "NGÀY";
pub const COT_SU_KIEN: &str = "SỰ KIỆN";
pub const COT_NGUOI_NHAP: &str = "USER NHẬP";

#[derive(Debug, PartialEq, Eq)]
pub struct FileNangLuong {
    /// Loại nguồn (`sheet_sources.kind`, `nang_luong_ngay.loai`)
    pub kind: &'static str,
    /// Khóa trên đường dẫn và ở nút Xuất
    pub slug: &'static str,
    pub ten: &'static str,
    /// Khóa tính năng xem trang
    pub feature: &'static str,
    pub co_su_kien: bool,
    /// Các cột số, đúng thứ tự lưu trong `nang_luong_ngay.so` (KHÔNG đổi thứ tự, chỉ thêm vào cuối)
    pub so: &'static [Cot],
    /// Các cột chỉ số đồng hồ người dùng tự gõ: còn trống hết = dòng chưa nhập (bỏ qua, không báo lỗi)
    pub nhap: &'static [usize],
    /// Cột số gõ tay thêm, không bắt buộc (form Thêm ngày / Sửa)
    pub nhap_them: &'static [usize],
    /// Cột tiêu thụ chính (ô số, biểu đồ, thẻ Trang chủ)
    pub tong: usize,
    /// Cột tiền chính, nếu có
    pub tien: Option<usize>,
    pub don_vi: &'static str,
}

/// Thứ tự người dùng chốt 16/12/2026: menu, Nguồn dữ liệu, Cài đặt ứng dụng, Xuất.
pub const FILES: [FileNangLuong; 4] = [
    FileNangLuong {
        kind: "energy_dien",
        slug: "dien",
        ten: "Điện",
        feature: "nangluong.dien",
        co_su_kien: true,
        so: &[
            luong("CHỈ SỐ THẤP ĐIỂM", "Chỉ số thấp điểm"),
            luong("CHỈ SỐ BÌNH THƯỜNG", "Chỉ số bình thường"),
            luong("CHỈ SỐ CAO ĐIỂM", "Chỉ số cao điểm"),
            luong("CHỈ SỐ TIÊU THỤ THẤP ĐIỂM", "Chỉ số tiêu thụ thấp điểm"),
            luong("CHỈ SỐ TIÊU THỤ BÌNH THƯỜNG", "Chỉ số tiêu thụ bình thường"),
            luong("CHỈ SỐ TIÊU THỤ CAO ĐIỂM", "Chỉ số tiêu thụ cao điểm"),
            luong("TỔNG KW", "Tổng Kw"),
            tien("TỔNG TIỀN THẤP ĐIỂM", "Tổng tiền thấp điểm"),
            tien("TỔNG TIỀN BÌNH THƯỜNG", "Tổng tiền bình thường"),
            tien("TỔNG TIỀN CAO ĐIỂM", "Tổng tiền cao điểm"),
            tien("TỔNG TIỀN", "Tổng tiền"),
            luong("SỐ LINE SẢNH", "Số line sảnh"),
        ],
        nhap: &[0, 1, 2],
        nhap_them: &[11],
        tong: 6,
        tien: Some(10),
        don_vi: "Kw",
    },
    FileNangLuong {
        kind: "energy_nuoc_cap",
        slug: "nuoc-thuy-cuc",
        ten: "Nước thủy cục",
        feature: "nangluong.nuoc_cap",
        co_su_kien: false,
        so: &[
            luong("CHỈ SỐ MỚI", "Chỉ số mới"),
            luong("TỔNG/M3", "Tổng/m3"),
            tien("ĐƠN GIÁ", "Đơn giá"),
            tien("THÀNH TIỀN", "Thành tiền"),
        ],
        nhap: &[0],
        nhap_them: &[],
        tong: 1,
        tien: Some(3),
        don_vi: "m³",
    },
    FileNangLuong {
        kind: "energy_w_cafe",
        slug: "dien-w-cafe",
        ten: "Điện W Cafe",
        feature: "nangluong.w_cafe",
        co_su_kien: false,
        so: &[
            luong("CHỈ SỐ ĐIỆN CHIẾU SÁNG", "Chỉ số điện chiếu sáng"),
            luong("TỔNG CHIẾU SÁNG (Kw)", "Tổng chiếu sáng (Kw)"),
            luong("CHỈ SỐ ĐIỆN ODU 3F1", "Chỉ số điện ODU 3F1"),
            luong("TỔNG ODU 3F1 (Kw)", "Tổng ODU 3F1 (Kw)"),
            luong("CHỈ SỐ ĐIỆN ODU 3F2", "Chỉ số điện ODU 3F2"),
            luong("TỔNG ODU 3F2 (Kw)", "Tổng ODU 3F2 (Kw)"),
            luong("TỔNG W-CAFE (Kw)", "Tổng W-Cafe (Kw)"),
        ],
        nhap: &[0, 2, 4],
        nhap_them: &[],
        tong: 6,
        tien: None,
        don_vi: "Kw",
    },
    FileNangLuong {
        kind: "energy_nuoc_thai",
        slug: "nuoc-thai",
        ten: "Nước thải",
        feature: "nangluong.nuoc_thai",
        co_su_kien: false,
        so: &[luong("CHỈ SỐ MỚI", "Chỉ số mới"), luong("TỔNG/M3", "Tổng/m3")],
        nhap: &[0],
        nhap_them: &[],
        tong: 1,
        tien: None,
        don_vi: "m³",
    },
];

pub const DIEN: usize = 0;
pub const NUOC_CAP: usize = 1;
pub const W_CAFE: usize = 2;
pub const NUOC_THAI: usize = 3;

/// Các loại nguồn, đúng thứ tự `FILES`.
pub const KINDS: [&str; 4] = [FILES[0].kind, FILES[1].kind, FILES[2].kind, FILES[3].kind];

pub fn la_nang_luong(kind: &str) -> bool {
    kind.starts_with(KIND_PREFIX)
}

pub fn theo_kind(kind: &str) -> Option<&'static FileNangLuong> {
    FILES.iter().find(|f| f.kind == kind)
}

pub fn theo_slug(slug: &str) -> Option<&'static FileNangLuong> {
    FILES.iter().find(|f| f.slug == slug)
}

impl FileNangLuong {
    /// Cột Sheet phải có (mọi cột đều bắt buộc): Điện 15 · Nước thủy cục 6 · Điện W Cafe 9 · Nước thải 4.
    pub fn cot_sheet(&self) -> Vec<(&'static str, bool)> {
        let mut v = vec![(COT_NGAY, true)];
        if self.co_su_kien {
            v.push((COT_SU_KIEN, true));
        }
        v.extend(self.so.iter().map(|c| (c.sheet, true)));
        v.push((COT_NGUOI_NHAP, true));
        v
    }

    /// Các ô người dùng nhập trong app, đúng thứ tự trên form.
    pub fn o_nhap(&self) -> Vec<ONhap> {
        let so = |k: &usize, bat_buoc| ONhap { khoa: format!("so{k}"), so: Some(*k), sheet: self.so[*k].sheet, ten: self.so[*k].ten, bat_buoc };
        let mut v: Vec<ONhap> = self.nhap.iter().map(|k| so(k, true)).collect();
        if self.co_su_kien {
            v.push(ONhap { khoa: "su_kien".into(), so: None, sheet: COT_SU_KIEN, ten: "Sự kiện", bat_buoc: false });
        }
        v.extend(self.nhap_them.iter().map(|k| so(k, false)));
        v
    }
}

/// Một ô nhập tay. `khoa` = `so<vị trí cột>` hoặc `su_kien`, cũng là khóa trong hàng chờ ghi Sheet (KHÔNG đổi).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ONhap {
    pub khoa: String,
    pub so: Option<usize>,
    pub sheet: &'static str,
    pub ten: &'static str,
    pub bat_buoc: bool,
}

/// Tên hiện của một ô trong hàng chờ ghi Sheet.
pub fn ten_o(kind: &str, khoa: &str) -> &'static str {
    theo_kind(kind).and_then(|f| f.o_nhap().into_iter().find(|o| o.khoa == khoa)).map_or("Nội dung", |o| o.ten)
}

/// Cột Sheet phải có của một loại nguồn (rỗng nếu không phải Năng Lượng).
pub fn cot_cua(kind: &str) -> Vec<(&'static str, bool)> {
    theo_kind(kind).map(|f| f.cot_sheet()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_cot_dung_nhu_ban_ve() {
        let n: Vec<_> = FILES.iter().map(|f| (f.ten, f.cot_sheet().len())).collect();
        assert_eq!(n, [("Điện", 15), ("Nước thủy cục", 6), ("Điện W Cafe", 9), ("Nước thải", 4)]);
        for f in &FILES {
            assert!(la_nang_luong(f.kind));
            assert!(!f.cot_sheet().iter().any(|(c, _)| *c == "CHỈ SỐ CŨ" || *c == "CHỈ SỐ CỦ"));
        }
    }

    #[test]
    fn cot_tong_va_cot_tien_dung_cho() {
        assert_eq!(FILES[DIEN].so[FILES[DIEN].tong].sheet, "TỔNG KW");
        assert_eq!(FILES[DIEN].so[FILES[DIEN].tien.unwrap()].sheet, "TỔNG TIỀN");
        assert_eq!(FILES[NUOC_CAP].so[FILES[NUOC_CAP].tong].sheet, "TỔNG/M3");
        assert_eq!(FILES[NUOC_CAP].so[FILES[NUOC_CAP].tien.unwrap()].sheet, "THÀNH TIỀN");
        assert_eq!(FILES[W_CAFE].so[FILES[W_CAFE].tong].sheet, "TỔNG W-CAFE (Kw)");
        assert_eq!(FILES[NUOC_THAI].so[FILES[NUOC_THAI].tong].sheet, "TỔNG/M3");
    }
}
