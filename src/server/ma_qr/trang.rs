//! Xếp tem lên trang rồi ra SVG (xem trước, in) và PDF. Cùng một cách xếp nên xem trước giống bản in.
//! Đơn vị là mm, gốc ở góc trên trái.

use std::collections::BTreeSet;
use std::fmt::Write;

use super::chu;
use super::ve::Ma;
use crate::tool::kieu_qr::CaiTem;

pub struct Tem {
    pub ma: String,
    pub ten: String,
    pub qr: Ma,
}

struct Dong {
    chu: String,
    x: f64,
    /// Chân chữ
    y: f64,
    co: f64,
}

struct BoCuc {
    qr: (f64, f64, f64),
    dong: Vec<Dong>,
}

/// Cách dòng so với cỡ chữ.
const DONG: f64 = 1.25;

fn bo_cuc(t: &Tem, w: f64, h: f64) -> Result<BoCuc, String> {
    // Chữ to nhỏ theo cỡ tem; mốc là tem 60 × 50
    let k = (w.min(h) / 50.0).clamp(0.5, 1.6);
    let (le, co_ten) = (2.0 * k, 3.0 * k);
    let ngang = w >= 1.5 * h;
    let canh_ngang = (h - 2.0 * le).min(w * 0.55);
    let wc = if ngang { w - canh_ngang - 2.0 * le } else { w - 2.0 * le };
    // Mã phải in đủ: chữ nhỏ dần rồi mới xuống dòng. Tên dài quá 2 dòng (tem ngang: 3) thì cắt bớt
    let mut co_ma = 4.2 * k;
    while chu::rong(&t.ma, co_ma) > wc && co_ma > 2.6 * k {
        co_ma -= 0.2 * k;
    }
    let d_ma = chu::chia_dong(&t.ma, co_ma, wc);
    if d_ma.len() > 3 {
        return Err("Tem không đủ chỗ in hết mã.".into());
    }
    let toi_da = if ngang { 3 } else { 2 };
    let mut d_ten = if t.ten == t.ma { Vec::new() } else { chu::chia_dong(&t.ten, co_ten, wc) };
    if d_ten.len() > toi_da {
        let con = d_ten[toi_da - 1..].join(" ");
        d_ten.truncate(toi_da - 1);
        d_ten.push(chu::cat_bot(&con, co_ten, wc));
    }
    let cao = |ma: usize, ten: usize| ma as f64 * co_ma * DONG + ten as f64 * co_ten * DONG;
    let (qr, x0, mut y) = if ngang {
        ((le, (h - canh_ngang) / 2.0, canh_ngang), le + canh_ngang, (h - cao(d_ma.len(), d_ten.len())) / 2.0)
    } else {
        // Chừa đủ 2 dòng tên ở mọi tem để các mã trên một trang bằng nhau
        let c = (w - 2.0 * le).min(h - 2.0 * le - d_ma.len() as f64 * 4.2 * k * DONG - 2.0 * co_ten * DONG);
        (((w - c) / 2.0, le, c), le, le + c)
    };
    if qr.2 < 8.0 {
        return Err("Tem quá nhỏ, không đủ chỗ cho mã QR.".into());
    }
    let mut dong = Vec::new();
    for (chu, co) in d_ma.into_iter().map(|d| (d, co_ma)).chain(d_ten.into_iter().map(|d| (d, co_ten))) {
        let x = x0 + (wc - chu::rong(&chu, co)) / 2.0;
        dong.push(Dong { chu, x, y: y + co, co });
        y += co * DONG;
    }
    Ok(BoCuc { qr, dong })
}

/// Kiểm một tem: xếp được và đọc lại đúng ở cỡ sẽ in. Trả cạnh một ô của mã (mm), để báo khi quá nhỏ.
pub fn kiem(t: &Tem, c: &CaiTem) -> Result<f64, String> {
    let canh = bo_cuc(t, c.rong, c.cao)?.qr.2;
    t.qr.doc_lai(canh)?;
    Ok(canh / t.qr.canh_vien() as f64)
}

/// Góc trên trái của từng ô tem trên trang; cả khối nằm giữa giấy.
fn cac_o(c: &CaiTem, giay: (f64, f64)) -> impl Iterator<Item = (f64, f64)> + '_ {
    let (x0, y0) = ((giay.0 - c.rong * c.cot as f64) / 2.0, (giay.1 - c.cao * c.hang as f64) / 2.0);
    (0..c.hang).flat_map(move |h| (0..c.cot).map(move |k| (x0 + c.rong * k as f64, y0 + c.cao * h as f64)))
}

fn tem_svg(s: &mut String, net: &mut BTreeSet<u16>, t: &Tem, (x, y): (f64, f64), (w, h): (f64, f64)) -> Result<(), String> {
    let b = bo_cuc(t, w, h)?;
    let _ = write!(s, "<g transform=\"translate({x:.3} {y:.3})\"><path fill=\"none\" stroke=\"#bbb\" stroke-width=\".1\" d=\"M0 0h{w}v{h}h-{w}z\"/>");
    let (qx, qy, qc) = b.qr;
    let _ = write!(s, "<path shape-rendering=\"crispEdges\" transform=\"translate({qx:.3} {qy:.3}) scale({:.5})\" d=\"{}\"/>", qc / t.qr.canh_vien() as f64, t.qr.net());
    for d in &b.dong {
        for (g, gx, k) in chu::xep(&d.chu, d.co) {
            net.insert(g);
            let _ = write!(s, "<use href=\"#n{g}\" transform=\"translate({:.3} {:.3}) scale({k:.5} -{k:.5})\"/>", d.x + gx, d.y);
        }
    }
    s.push_str("</g>");
    Ok(())
}

fn cac_net(net: &BTreeSet<u16>) -> String {
    net.iter().map(|g| format!("<path id=\"n{g}\" d=\"{}\"/>", chu::net_svg(*g))).collect()
}

/// Một tem đứng riêng, để xem mẫu.
pub fn mot_tem(t: &Tem, c: &CaiTem) -> Result<String, String> {
    let (mut s, mut net) = (String::new(), BTreeSet::new());
    tem_svg(&mut s, &mut net, t, (0.0, 0.0), (c.rong, c.cao))?;
    Ok(format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-.2 -.2 {} {}\" role=\"img\"><defs>{}</defs><path fill=\"#fff\" d=\"M-1-1h999v999h-999z\"/>{s}</svg>", c.rong + 0.4, c.cao + 0.4, cac_net(&net)))
}

fn trang_svg(tem: &[Tem], c: &CaiTem, net: &mut BTreeSet<u16>) -> Result<String, String> {
    let g = c.giay().ok_or("Chọn khổ giấy.")?;
    let mut s = String::new();
    for (t, o) in tem.iter().zip(cac_o(c, g)) {
        tem_svg(&mut s, net, t, o, (c.rong, c.cao))?;
    }
    Ok(s)
}

/// Trang đầu, để xem trước.
pub fn xem_truoc(tem: &[Tem], c: &CaiTem) -> Result<String, String> {
    let mut net = BTreeSet::new();
    let s = trang_svg(tem, c, &mut net)?;
    let (w, h) = c.giay().unwrap_or_default();
    Ok(format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" role=\"img\"><defs>{}</defs><path fill=\"#fff\" d=\"M0 0h{w}v{h}h-{w}z\"/>{s}</svg>", cac_net(&net)))
}

/// Trang web chỉ có các trang tem, mở ra là hiện hộp in của trình duyệt.
pub fn trang_in(tem: &[Tem], c: &CaiTem) -> Result<String, String> {
    let (w, h) = c.giay().ok_or("Chọn khổ giấy.")?;
    let (mut net, mut than) = (BTreeSet::new(), String::new());
    for t in tem.chunks(c.moi_trang()) {
        let _ = write!(than, "<svg class=\"t\" xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">{}</svg>", trang_svg(t, c, &mut net)?);
    }
    Ok(format!(
        "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\"><title>In tem QR</title><style>@page{{size:{w}mm {h}mm;margin:0}}html,body{{margin:0;padding:0}}.t{{display:block;width:{w}mm;height:{h}mm;break-after:page;background:#fff}}.t:last-of-type{{break-after:auto}}@media screen{{body{{background:#ddd;padding:1rem}}.t{{margin:0 auto 1rem;box-shadow:0 0 .5rem #0004}}}}</style></head><body><svg width=\"0\" height=\"0\" style=\"position:absolute\"><defs>{}</defs></svg>{than}<script>addEventListener('load',function(){{print()}})</script></body></html>",
        cac_net(&net)
    ))
}

/// File PDF: ô QR và chữ đều là nét vẽ, phóng to không vỡ.
pub fn pdf(tem: &[Tem], c: &CaiTem) -> Result<Vec<u8>, String> {
    const PT: f64 = 72.0 / 25.4;
    let giay = c.giay().ok_or("Chọn khổ giấy.")?;
    let (mut net, mut trang) = (BTreeSet::new(), Vec::new());
    for nhom in tem.chunks(c.moi_trang()) {
        // Đổi gốc về góc trên trái, đơn vị mm; trục y hướng lên nên mọi y đều âm
        let mut s = format!("{PT:.6} 0 0 {PT:.6} 0 {:.3} cm\n", giay.1 * PT);
        for (t, (x, y)) in nhom.iter().zip(cac_o(c, giay)) {
            let b = bo_cuc(t, c.rong, c.cao)?;
            let _ = write!(s, "0.73 G 0.1 w {x:.3} {:.3} {} {} re S\n", -(y + c.cao), c.rong, c.cao);
            let (qx, qy, qc) = b.qr;
            let k = qc / t.qr.canh_vien() as f64;
            let _ = write!(s, "q {k:.5} 0 0 {k:.5} {:.3} {:.3} cm\n", x + qx, -(y + qy));
            for (ox, oy, n) in t.qr.doan() {
                // Cao hơn một chút để không hở khe trắng giữa hai hàng khi xem trên màn hình
                let _ = write!(s, "{ox} -{}.02 {n} 1.02 re\n", oy + 1);
            }
            s.push_str("f Q\n");
            for d in &b.dong {
                for (g, gx, k) in chu::xep(&d.chu, d.co) {
                    net.insert(g);
                    let _ = write!(s, "q {k:.6} 0 0 {k:.6} {:.3} {:.3} cm /N{g} Do Q\n", x + d.x + gx, -(y + d.y));
                }
            }
        }
        trang.push(s);
    }
    // 1 danh mục, 2 cây trang, 3 tài nguyên, rồi các nét chữ, rồi từng cặp trang + nội dung
    let dau_trang = 4 + net.len();
    let mut f = File::default();
    f.vat(b"<< /Type /Catalog /Pages 2 0 R >>");
    let con: String = (0..trang.len()).map(|i| format!("{} 0 R ", dau_trang + 2 * i)).collect();
    f.vat(format!("<< /Type /Pages /Count {} /Kids [ {con}] /Resources 3 0 R /MediaBox [0 0 {:.3} {:.3}] >>", trang.len(), giay.0 * PT, giay.1 * PT).as_bytes());
    let ten: String = net.iter().enumerate().map(|(i, g)| format!("/N{g} {} 0 R ", 4 + i)).collect();
    f.vat(format!("<< /XObject << {ten}>> >>").as_bytes());
    for g in &net {
        let (s, k) = chu::net_pdf(*g);
        f.luong(&format!("/Type /XObject /Subtype /Form /BBox [{} {} {} {}]", k[0], k[1], k[2], k[3]), &s)?;
    }
    for (i, s) in trang.iter().enumerate() {
        f.vat(format!("<< /Type /Page /Parent 2 0 R /Contents {} 0 R >>", dau_trang + 2 * i + 1).as_bytes());
        f.luong("", s)?;
    }
    Ok(f.xong())
}

struct File {
    b: Vec<u8>,
    cho: Vec<usize>,
}

impl Default for File {
    fn default() -> Self {
        File { b: b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n".to_vec(), cho: Vec::new() }
    }
}

impl File {
    fn vat(&mut self, than: &[u8]) {
        self.cho.push(self.b.len());
        self.b.extend(format!("{} 0 obj\n", self.cho.len()).bytes());
        self.b.extend(than);
        self.b.extend(b"\nendobj\n");
    }
    fn luong(&mut self, dau: &str, s: &str) -> Result<(), String> {
        use std::io::Write;
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        let nen = z.write_all(s.as_bytes()).and_then(|_| z.finish()).map_err(|_| "Không tạo được PDF.".to_string())?;
        let mut than = format!("<< {dau} /Filter /FlateDecode /Length {} >>\nstream\n", nen.len()).into_bytes();
        than.extend(nen);
        than.extend(b"\nendstream");
        self.vat(&than);
        Ok(())
    }
    fn xong(mut self) -> Vec<u8> {
        let xref = self.b.len();
        let n = self.cho.len() + 1;
        let mut s = format!("xref\n0 {n}\n0000000000 65535 f \n");
        for c in &self.cho {
            let _ = write!(s, "{c:010} 00000 n \n");
        }
        let _ = write!(s, "trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n");
        self.b.extend(s.bytes());
        self.b
    }
}

#[cfg(test)]
mod tests {
    use super::super::ve::noi_dung;
    use super::*;

    fn tem(ma: &str, ten: &str) -> Tem {
        Tem { ma: ma.into(), ten: ten.into(), qr: Ma::tao(noi_dung("https://ky-thuat.example.com", "K7M2QX", ma)).unwrap() }
    }

    #[test]
    fn xep_tem_khong_de_len_nhau_va_nam_trong_khung() {
        for (w, h) in [(60.0, 50.0), (99.0, 40.0), (40.0, 40.0), (38.0, 57.0)] {
            for (ma, ten) in [("DUP-A3-0001", "Tủ điện phân phối khu bếp tầng 2, sảnh tiệc và hành lang phía sau nhà kho"), ("A1", "Quạt"), ("MA-RAT-DAI-0123456789-0123456789-ABCDEF", "")] {
                let t = tem(ma, ten);
                let b = bo_cuc(&t, w, h).unwrap_or_else(|e| panic!("{w}×{h} {ma}: {e}"));
                let (qx, qy, qc) = b.qr;
                assert!(qx >= 0.0 && qy >= 0.0 && qx + qc <= w && qy + qc <= h);
                for d in &b.dong {
                    let r = chu::rong(&d.chu, d.co);
                    assert!(d.x >= -0.01 && d.x + r <= w + 0.01 && d.y <= h, "{w}×{h} {}", d.chu);
                    assert!(d.x >= qx + qc - 0.01 || d.y - d.co >= qy + qc - 0.01, "chữ đè lên mã: {w}×{h} {}", d.chu);
                }
                let in_ma: String = b.dong.iter().map(|d| d.chu.as_str()).collect();
                assert!(in_ma.starts_with(ma), "mã phải in đủ: {in_ma}");
            }
        }
    }

    #[test]
    fn kiem_tem_nho_va_ma_dai() {
        let c = |w, h| CaiTem { rong: w, cao: h, ..Default::default() };
        assert!(kiem(&tem("DUP-0001", "Quạt"), &c(60.0, 50.0)).unwrap() > 0.5);
        assert!(kiem(&tem("DUP-0001", "Quạt"), &c(20.0, 20.0)).unwrap() < 0.3);
        assert!(kiem(&tem(&"X".repeat(100), ""), &c(20.0, 60.0)).is_err());
    }

    #[test]
    fn svg_va_pdf_du_trang() {
        let c = CaiTem::default();
        let ds: Vec<Tem> = (0..31).map(|i| tem(&format!("A{i:04}"), "Bơm <nước> & \"quạt\"")).collect();
        let s = trang_in(&ds, &c).unwrap();
        assert_eq!(s.matches("class=\"t\"").count(), 3);
        assert!(!s.contains("<nước>"), "chữ vẽ bằng nét, không chèn nội dung vào trang");
        assert_eq!(xem_truoc(&ds, &c).unwrap().matches("<g ").count(), 15);
        let p = pdf(&ds, &c).unwrap();
        assert!(p.starts_with(b"%PDF-1.5") && p.ends_with(b"%%EOF\n"));
        let chu = String::from_utf8_lossy(&p);
        assert!(chu.contains("/Count 3 "));
        // Bảng vị trí trỏ đúng từng vật
        let xref: usize = chu.rsplit("startxref\n").next().unwrap().lines().next().unwrap().parse().unwrap();
        assert!(p[xref..].starts_with(b"xref"));
        for (i, l) in String::from_utf8_lossy(&p[xref..]).lines().skip(3).take_while(|l| l.ends_with("n ")).enumerate() {
            let v: usize = l[..10].parse().unwrap();
            assert!(p[v..].starts_with(format!("{} 0 obj", i + 1).as_bytes()));
        }
        if let Ok(thu_muc) = std::env::var("QR_THU") {
            std::fs::write(format!("{thu_muc}/thu.pdf"), &p).unwrap();
            std::fs::write(format!("{thu_muc}/thu.html"), &s).unwrap();
        }
    }
}
