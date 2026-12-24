//! Tạo mã QR và đọc lại để kiểm.
//!
//! Thư viện: `qrcode` tạo mã, `rqrr` đọc mã. Hai thư viện khác nhau, nên lỗi khi tạo mã lộ ra ở bước đọc lại.

use qrcode::{Color, EcLevel, QrCode};

use crate::api::export::urlencode;

/// Mã dài hơn thì ô vuông quá nhỏ, khó quét.
pub const MA_DAI_NHAT: usize = 100;
/// Viền trắng quanh mã theo chuẩn QR, tính bằng ô.
pub const VIEN: usize = 4;
/// Số điểm ảnh mỗi cạnh khi chụp lại một điểm in.
const CHUP: usize = 3;
/// Máy in tem nhiệt thường 203 dpi: kiểm đọc lại ở đúng độ nét đó.
const DPI: f64 = 203.0;

/// Nội dung của mã: địa chỉ app + mẫu + mã.
pub fn noi_dung(dia_chi: &str, mau: &str, ma: &str) -> String {
    format!("{dia_chi}/q/{mau}?m={}", urlencode(ma))
}

/// Lưới ô của một mã, chưa có viền trắng.
pub struct Ma {
    pub canh: usize,
    den: Vec<bool>,
    pub noi_dung: String,
}

impl Ma {
    /// Mức sửa lỗi Q (khôi phục được khoảng 25% theo chuẩn QR).
    pub fn tao(noi_dung: String) -> Result<Ma, String> {
        let q = QrCode::with_error_correction_level(noi_dung.as_bytes(), EcLevel::Q).map_err(|_| "Mã quá dài, không tạo được QR.".to_string())?;
        Ok(Ma { canh: q.width(), den: q.to_colors().into_iter().map(|c| c == Color::Dark).collect(), noi_dung })
    }

    fn o_den(&self, x: usize, y: usize) -> bool {
        self.den[y * self.canh + x]
    }

    /// Cạnh tính cả viền trắng, theo ô.
    pub fn canh_vien(&self) -> usize {
        self.canh + 2 * VIEN
    }

    /// Các đoạn đen liền nhau trên từng hàng: (x, y, dài), đã cộng viền.
    pub fn doan(&self) -> Vec<(usize, usize, usize)> {
        let mut ra = Vec::new();
        for y in 0..self.canh {
            let mut x = 0;
            while x < self.canh {
                let dau = x;
                while x < self.canh && self.o_den(x, y) {
                    x += 1;
                }
                if x > dau {
                    ra.push((dau + VIEN, y + VIEN, x - dau));
                }
                x += 1;
            }
        }
        ra
    }

    /// Thuộc tính `d` của SVG, đơn vị là ô.
    pub fn net(&self) -> String {
        use std::fmt::Write;
        self.doan().into_iter().fold(String::new(), |mut s, (x, y, n)| {
            let _ = write!(s, "M{x} {y}h{n}v1h-{n}z");
            s
        })
    }

    pub fn svg(&self) -> String {
        let c = self.canh_vien();
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {c} {c}\" width=\"{0}\" height=\"{0}\" shape-rendering=\"crispEdges\"><path fill=\"#fff\" d=\"M0 0h{c}v{c}h-{c}z\"/><path fill=\"#000\" d=\"{1}\"/></svg>",
            c * 10,
            self.net()
        )
    }

    /// Ảnh xám (0 đen, 255 trắng), `canh_anh` điểm mỗi cạnh, tính cả viền.
    fn diem(&self, canh_anh: usize) -> Vec<u8> {
        let c = self.canh_vien();
        // Ô của QR ứng với từng điểm ảnh (lấy ở giữa điểm)
        let o: Vec<Option<usize>> = (0..canh_anh).map(|i| ((2 * i + 1) * c / (2 * canh_anh)).checked_sub(VIEN).filter(|v| *v < self.canh)).collect();
        let mut ra = Vec::with_capacity(canh_anh * canh_anh);
        for y in &o {
            ra.extend(o.iter().map(|x| match (x, y) {
                (Some(x), Some(y)) if self.o_den(*x, *y) => 0,
                _ => 255,
            }));
        }
        ra
    }

    /// PNG 12 điểm mỗi ô.
    pub fn png(&self) -> Result<Vec<u8>, String> {
        let n = self.canh_vien() * 12;
        let loi = |e: png::EncodingError| {
            tracing::error!("tạo PNG: {e}");
            "Không tạo được ảnh.".to_string()
        };
        let mut ra = Vec::new();
        let mut b = png::Encoder::new(&mut ra, n as u32, n as u32);
        b.set_color(png::ColorType::Grayscale);
        b.set_depth(png::BitDepth::Eight);
        let mut w = b.write_header().map_err(loi)?;
        w.write_image_data(&self.diem(n)).map_err(loi)?;
        w.finish().map_err(loi)?;
        Ok(ra)
    }

    /// Đọc lại mã khi in ra cạnh `mm` (tính cả viền); phải ra đúng nội dung ban đầu.
    pub fn doc_lai(&self, mm: f64) -> Result<(), String> {
        self.doc_lai_diem((mm / 25.4 * DPI) as usize, CHUP)
    }

    /// Đọc lại đúng ảnh PNG sẽ tải về.
    pub fn doc_lai_anh(&self) -> Result<(), String> {
        self.doc_lai_diem(self.canh_vien() * 12, 1)
    }

    fn doc_lai_diem(&self, n: usize, chup: usize) -> Result<(), String> {
        if n < self.canh_vien() * 2 {
            return Err("Tem quá nhỏ so với độ dài của mã.".into());
        }
        let d = self.diem(n);
        // Camera chụp mịn hơn điểm in: mỗi điểm in thành chup × chup điểm ảnh. Đọc thẳng ở 203 dpi thì tem 30 mm bị báo hỏng oan
        let mut anh = rqrr::PreparedImage::prepare_from_greyscale(n * chup, n * chup, |x, y| d[y / chup * n + x / chup]);
        match &anh.detect_grids()[..] {
            [mot] => match mot.decode() {
                Ok((_, chu)) if chu == self.noi_dung => Ok(()),
                Ok(_) => Err("Đọc lại ra nội dung khác.".into()),
                Err(_) => Err("Đọc lại không được.".into()),
            },
            _ => Err("Không nhận ra mã khi đọc lại.".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOC: &str = "https://ky-thuat.example.com";

    #[test]
    fn ma_nao_cung_doc_lai_dung() {
        for ma in ["A0001", "Máy bơm/ tầng 2 & sân", "0", &"X".repeat(MA_DAI_NHAT)] {
            let m = Ma::tao(noi_dung(GOC, "K7M2QX", ma)).unwrap();
            m.doc_lai(30.0).unwrap_or_else(|e| panic!("{ma}: {e}"));
            m.doc_lai_anh().unwrap_or_else(|e| panic!("{ma}: {e}"));
            assert!(m.svg().starts_with("<svg") && m.png().unwrap().starts_with(b"\x89PNG"));
        }
        for i in 0..200 {
            Ma::tao(noi_dung(GOC, "K7M2QX", &format!("DUP-{i:04}"))).unwrap().doc_lai(25.0).unwrap();
        }
    }

    #[test]
    fn tem_qua_nho_hoac_ma_hong_thi_bao_loi() {
        let mut m = Ma::tao(noi_dung(GOC, "K7M2QX", "A0001")).unwrap();
        assert!(m.doc_lai(5.0).unwrap_err().contains("quá nhỏ"));
        // Đổi nội dung mong đợi: đọc lại phải phát hiện
        let dung = std::mem::replace(&mut m.noi_dung, "khác".into());
        assert!(m.doc_lai(30.0).unwrap_err().contains("khác"));
        m.noi_dung = dung;
        let n = m.canh;
        // Che một mảng lớn ở giữa: không được báo đạt
        for y in 4..n - 4 {
            for x in 9..n - 4 {
                m.den[y * n + x] = false;
            }
        }
        assert!(m.doc_lai(30.0).is_err());
    }

    #[test]
    fn con_doc_duoc_khi_bi_ban_mot_phan() {
        let mut m = Ma::tao(noi_dung(GOC, "K7M2QX", "A0001")).unwrap();
        let n = m.canh;
        // Vết bẩn khoảng 5% diện tích
        let c = n / 5;
        for y in n - c - 2..n - 2 {
            for x in n / 2..n / 2 + c {
                m.den[y * n + x] = true;
            }
        }
        m.doc_lai(30.0).unwrap();
    }

    #[test]
    fn noi_dung_chi_co_dia_chi_va_ma() {
        assert_eq!(noi_dung(GOC, "K7M2QX", "Bơm 1/2"), "https://ky-thuat.example.com/q/K7M2QX?m=B%C6%A1m%201%2F2");
    }
}
