//! Chữ trên tem: vẽ bằng nét của phông Be Vietnam Pro có sẵn trong app (giấy phép OFL, `OFL-BeVietnamPro.txt`),
//! nên tem in ra giống nhau ở mọi máy, không cần máy nào cài phông.

use std::fmt::Write;
use std::sync::LazyLock;

use ttf_parser::{Face, GlyphId, OutlineBuilder};

static PHONG: LazyLock<Face<'static>> = LazyLock::new(|| Face::parse(include_bytes!("BeVietnamPro-SemiBold.ttf"), 0).expect("phông chữ trong app"));

fn don_vi() -> f64 {
    PHONG.units_per_em() as f64
}

/// Nét và bước chữ; ký tự phông không có thì vẽ "?".
fn net_chu(c: char) -> GlyphId {
    PHONG.glyph_index(c).or_else(|| PHONG.glyph_index('?')).unwrap_or(GlyphId(0))
}

fn buoc(g: GlyphId) -> f64 {
    PHONG.glyph_hor_advance(g).unwrap_or(0) as f64
}

/// Bề rộng khi chữ cao `co`.
pub fn rong(s: &str, co: f64) -> f64 {
    s.chars().map(|c| buoc(net_chu(c))).sum::<f64>() * co / don_vi()
}

/// Các nét của một dòng: (số nét, x, tỷ lệ), bắt đầu ở x = 0.
pub fn xep(s: &str, co: f64) -> Vec<(u16, f64, f64)> {
    let k = co / don_vi();
    let mut x = 0.0;
    s.chars()
        .filter_map(|c| {
            let g = net_chu(c);
            let o = (g.0, x, k);
            x += buoc(g) * k;
            (!c.is_whitespace()).then_some(o)
        })
        .collect()
}

/// Chia thành nhiều dòng vừa bề rộng `w`. Từ dài hơn một dòng thì ngắt giữa từ.
pub fn chia_dong(s: &str, co: f64, w: f64) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    let mut nay = String::new();
    for tu in s.split_whitespace() {
        let thu = if nay.is_empty() { tu.to_string() } else { format!("{nay} {tu}") };
        if rong(&thu, co) <= w {
            nay = thu;
            continue;
        }
        if !nay.is_empty() {
            ra.push(std::mem::take(&mut nay));
        }
        for c in tu.chars() {
            nay.push(c);
            if rong(&nay, co) > w && nay.chars().count() > 1 {
                nay.pop();
                ra.push(std::mem::replace(&mut nay, c.to_string()));
            }
        }
    }
    if !nay.is_empty() {
        ra.push(nay);
    }
    ra
}

/// Bỏ bớt cuối dòng và thêm "…" cho vừa.
pub fn cat_bot(s: &str, co: f64, w: f64) -> String {
    let mut t: String = s.trim_end().to_string();
    while !t.is_empty() && rong(&format!("{t}…"), co) > w {
        t.pop();
    }
    format!("{}…", t.trim_end())
}

struct Svg(String);
impl OutlineBuilder for Svg {
    fn move_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "M{x} {y}");
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "L{x} {y}");
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let _ = write!(self.0, "Q{a} {b} {x} {y}");
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let _ = write!(self.0, "C{a} {b} {c} {d} {x} {y}");
    }
    fn close(&mut self) {
        self.0.push('Z');
    }
}

/// PDF chỉ có đường cong bậc ba.
struct Pdf(String, (f32, f32));
impl OutlineBuilder for Pdf {
    fn move_to(&mut self, x: f32, y: f32) {
        let _ = writeln!(self.0, "{x} {y} m");
        self.1 = (x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let _ = writeln!(self.0, "{x} {y} l");
        self.1 = (x, y);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let (x0, y0) = self.1;
        let t = |p: f32, c: f32| p + (c - p) * 2.0 / 3.0;
        self.curve_to(t(x0, a), t(y0, b), t(x, a), t(y, b), x, y);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let _ = writeln!(self.0, "{a:.1} {b:.1} {c:.1} {d:.1} {x} {y} c");
        self.1 = (x, y);
    }
    fn close(&mut self) {
        self.0.push_str("h\n");
    }
}

pub fn net_svg(g: u16) -> String {
    let mut b = Svg(String::new());
    PHONG.outline_glyph(GlyphId(g), &mut b);
    b.0
}

/// Lệnh vẽ và khung bao của một nét, đơn vị của phông.
pub fn net_pdf(g: u16) -> (String, [i16; 4]) {
    let mut b = Pdf(String::new(), (0.0, 0.0));
    let k = PHONG.outline_glyph(GlyphId(g), &mut b);
    b.0.push_str("f\n");
    (b.0, k.map_or([0, 0, 1, 1], |k| [k.x_min, k.y_min, k.x_max, k.y_max]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phong_co_du_chu_viet() {
        let het = "aàáảãạăằắẳẵặâầấẩẫậeèéẻẽẹêềếểễệiìíỉĩịoòóỏõọôồốổỗộơờớởỡợuùúủũụưừứửữựyỳýỷỹỵđ0123456789-–/().,×…";
        for c in het.chars().chain(het.to_uppercase().chars()) {
            assert!(PHONG.glyph_index(c).is_some(), "thiếu chữ {c}");
        }
    }

    #[test]
    fn chia_dong_vua_be_rong() {
        let s = "Tủ điện phân phối khu bếp tầng hai SIÊUDÀIKHÔNGCÓKHOẢNGTRẮNG";
        let d = chia_dong(s, 3.0, 25.0);
        assert!(d.len() > 2 && d.iter().all(|x| rong(x, 3.0) <= 25.0), "{d:?}");
        assert_eq!(d.concat().replace(' ', ""), s.replace(' ', ""));
        let c = cat_bot(s, 3.0, 25.0);
        assert!(c.ends_with('…') && rong(&c, 3.0) <= 25.0);
    }
}
