//! Đọc file LAYOUT PDF (bản vẽ mặt bằng sảnh, xuất từ CorelDRAW...): số đo sân khấu, lối đi và khoảng cách từ cạnh sân
//! khấu tới tường ở phía lệch.
//!
//! Bộ đọc chữ của phiếu BEO (`layout.rs`) chỉ gom chữ nằm ngang và không thấy đường vẽ. Bản vẽ cần hai thứ nữa:
//! (1) chữ xoay dọc (nhãn lối đi "1.2m x 4.8m" nằm dọc), (2) đường thẳng và hình chữ nhật. Vì vậy có bộ gom riêng ở đây
//! và không đụng vào bộ gom của phiếu.
//!
//! Cách đọc (tọa độ PDF: x sang phải, y đi lên):
//! 1. Nhãn kích thước dạng "A m x B m" (ngang hoặc dọc). Mỗi nhãn phải nằm trong một hình chữ nhật vẽ ra có tỉ lệ cạnh
//!    khớp A:B; từ đó có tỉ lệ vẽ (điểm trên mét). Hình lớn nhất là sân khấu, hình còn lại là lối đi.
//! 2. Khoảng cách tới tường: đoạn thẳng ngang bắt đầu từ cạnh phải (hoặc cạnh trái) của hình sân khấu, nằm trong bề
//!    cao của nó. Nhãn "N m" nằm ngay trên đoạn đó và N phải khớp độ dài đoạn ÷ tỉ lệ thì mới nhận.

use crate::arrange::Skew;
use crate::stage::Dims;
use pdf_extract::{Document, MediaBox, OutputDev, OutputError, Path, PathOp, Transform};
use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    /// Phía có khoảng cách được ghi (phía sân khấu lệch tới).
    pub side: Skew,
    /// Khoảng cách từ cạnh sân khấu tới tường, mét (đúng như nhãn trong bản vẽ).
    pub meters: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutRead {
    pub stage: Option<Dims>,
    pub catwalk: Option<Dims>,
    pub gap: Option<Gap>,
}

#[derive(Debug, Clone)]
struct Ch {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    size: f64,
    adv: f64,
    text: String,
}

#[derive(Debug, Clone)]
struct Seg {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

#[derive(Debug, Clone, Copy)]
struct Rc {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

#[derive(Default)]
struct Collector {
    page: u32,
    chars: Vec<Ch>,
    segs: Vec<Seg>,
    rects: Vec<Rc>,
}

fn apply(m: &Transform, x: f64, y: f64) -> (f64, f64) {
    (x * m.m11 + y * m.m21 + m.m31, x * m.m12 + y * m.m22 + m.m32)
}

impl Collector {
    fn add_path(&mut self, ctm: &Transform, path: &Path) {
        // Tách thành các đường con; mỗi đường con là danh sách điểm đã đổi sang tọa độ trang.
        let mut subs: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut cur: Vec<(f64, f64)> = Vec::new();
        let flush = |cur: &mut Vec<(f64, f64)>, subs: &mut Vec<Vec<(f64, f64)>>| {
            if cur.len() >= 2 {
                subs.push(std::mem::take(cur));
            } else {
                cur.clear();
            }
        };
        for op in &path.ops {
            match *op {
                PathOp::MoveTo(x, y) => {
                    flush(&mut cur, &mut subs);
                    cur.push(apply(ctm, x, y));
                }
                PathOp::LineTo(x, y) => cur.push(apply(ctm, x, y)),
                PathOp::CurveTo(_, _, _, _, x, y) => cur.push(apply(ctm, x, y)),
                PathOp::Close => {
                    if let Some(&first) = cur.first() {
                        cur.push(first);
                    }
                    flush(&mut cur, &mut subs);
                }
                PathOp::Rect(x, y, w, h) => {
                    flush(&mut cur, &mut subs);
                    let p = [
                        apply(ctm, x, y),
                        apply(ctm, x + w, y),
                        apply(ctm, x + w, y + h),
                        apply(ctm, x, y + h),
                        apply(ctm, x, y),
                    ];
                    subs.push(p.to_vec());
                }
            }
        }
        flush(&mut cur, &mut subs);
        for pts in subs {
            for w in pts.windows(2) {
                self.segs.push(Seg { x0: w[0].0, y0: w[0].1, x1: w[1].0, y1: w[1].1 });
            }
            // Hình chữ nhật: 4 góc (điểm đầu lặp lại ở cuối), các cạnh song song trục.
            let mut corners = pts.clone();
            if corners.len() == 5 && dist(corners[0], corners[4]) < 0.01 {
                corners.pop();
            }
            if corners.len() == 4 {
                let axis = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 0.05 || (a.1 - b.1).abs() < 0.05;
                if (0..4).all(|i| axis(corners[i], corners[(i + 1) % 4])) {
                    let xs: Vec<f64> = corners.iter().map(|c| c.0).collect();
                    let ys: Vec<f64> = corners.iter().map(|c| c.1).collect();
                    let r = Rc {
                        x0: xs.iter().cloned().fold(f64::MAX, f64::min),
                        x1: xs.iter().cloned().fold(f64::MIN, f64::max),
                        y0: ys.iter().cloned().fold(f64::MAX, f64::min),
                        y1: ys.iter().cloned().fold(f64::MIN, f64::max),
                    };
                    if r.x1 - r.x0 > 1.0 && r.y1 - r.y0 > 1.0 {
                        self.rects.push(r);
                    }
                }
            }
        }
    }
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

impl OutputDev for Collector {
    fn begin_page(&mut self, page_num: u32, _m: &MediaBox, _a: Option<(f64, f64, f64, f64)>) -> Result<(), OutputError> {
        self.page = page_num;
        Ok(())
    }
    fn end_page(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
    fn output_character(&mut self, trm: &Transform, width: f64, _spacing: f64, font_size: f64, char: &str) -> Result<(), OutputError> {
        // Hướng chữ = cột đầu của ma trận (m11, m12); độ lớn chữ = độ dài hướng đó nhân cỡ chữ.
        let len = (trm.m11 * trm.m11 + trm.m12 * trm.m12).sqrt();
        if len <= 0.0 {
            return Ok(());
        }
        let size = len * font_size;
        self.chars.push(Ch {
            x: trm.m31,
            y: trm.m32,
            dx: trm.m11 / len,
            dy: trm.m12 / len,
            size,
            adv: width * size,
            text: char.to_string(),
        });
        Ok(())
    }
    fn begin_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
    fn end_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
    fn end_line(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
    fn stroke(&mut self, ctm: &Transform, _cs: &pdf_extract::ColorSpace, _c: &[f64], path: &Path) -> Result<(), OutputError> {
        self.add_path(ctm, path);
        Ok(())
    }
    fn fill(&mut self, ctm: &Transform, _cs: &pdf_extract::ColorSpace, _c: &[f64], path: &Path) -> Result<(), OutputError> {
        self.add_path(ctm, path);
        Ok(())
    }
}

/// Một đoạn chữ liên tục (ngang hoặc dọc) cùng khung bao của nó.
#[derive(Debug, Clone)]
pub struct TextBox {
    pub text: String,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub vertical: bool,
}

impl TextBox {
    fn cx(&self) -> f64 {
        (self.x0 + self.x1) / 2.0
    }
    fn cy(&self) -> f64 {
        (self.y0 + self.y1) / 2.0
    }
}

/// Gom ký tự thành đoạn chữ: chữ ngang theo dòng (cùng y), chữ dọc theo cột (cùng x). Ký tự xiên bị bỏ qua.
fn text_boxes(chars: Vec<Ch>) -> Vec<TextBox> {
    let mut out = Vec::new();
    for vertical in [false, true] {
        let mut sel: Vec<Ch> = chars
            .iter()
            .filter(|c| if vertical { c.dx.abs() < 0.2 && c.dy.abs() > 0.9 } else { c.dy.abs() < 0.2 && c.dx > 0.9 })
            .cloned()
            .collect();
        // Khóa dòng/cột: ngang theo y, dọc theo x. Trục chạy: ngang theo x, dọc theo y.
        let key = |c: &Ch| if vertical { c.x } else { c.y };
        let run = |c: &Ch| if vertical { c.y * c.dy.signum() } else { c.x };
        sel.sort_by(|a, b| key(a).total_cmp(&key(b)).then(run(a).partial_cmp(&run(b)).unwrap()));
        let mut lines: Vec<Vec<Ch>> = Vec::new();
        for c in sel {
            match lines.last_mut() {
                Some(l) if (key(&l[0]) - key(&c)).abs() < l[0].size.max(c.size) * 0.4 => l.push(c),
                _ => lines.push(vec![c]),
            }
        }
        for mut l in lines {
            l.sort_by(|a, b| run(a).total_cmp(&run(b)));
            let mut cur: Option<(String, f64, f64, f64, f64)> = None; // chữ, run0, run1, key, size
            let flush = |cur: &mut Option<(String, f64, f64, f64, f64)>, out: &mut Vec<TextBox>, l0: &Ch| {
                if let Some((text, r0, r1, k, size)) = cur.take() {
                    let t = text.trim().to_string();
                    if t.is_empty() {
                        return;
                    }
                    let b = if vertical {
                        // chữ quay lên: thân chữ nằm bên trái đường cơ sở x = k; run là y nhân dấu hướng
                        let (ya, yb) = if l0.dy > 0.0 { (r0, r1) } else { (-r1, -r0) };
                        TextBox { text: t, x0: k - size, y0: ya, x1: k, y1: yb, vertical }
                    } else {
                        TextBox { text: t, x0: r0, y0: k, x1: r1, y1: k + size, vertical }
                    };
                    out.push(b);
                }
            };
            let l0 = l[0].clone();
            let mut last_end = f64::MIN;
            for c in &l {
                let r = run(c);
                let end = r + c.adv;
                match &mut cur {
                    Some((text, _r0, r1, _k, _s)) if r - last_end <= c.size * 1.6 => {
                        if r - last_end > c.size * 0.15 && !text.ends_with(' ') && c.text != " " {
                            text.push(' ');
                        }
                        text.push_str(&c.text);
                        *r1 = r1.max(end);
                    }
                    _ => {
                        flush(&mut cur, &mut out, &l0);
                        cur = Some((c.text.clone(), r, end, key(c), c.size));
                    }
                }
                last_end = last_end.max(end);
            }
            flush(&mut cur, &mut out, &l0);
        }
    }
    out
}

fn num(s: &str) -> Option<f64> {
    s.replace(',', ".").parse().ok()
}

/// Đọc bản vẽ. Trang đầu tiên của file là bản vẽ; các trang sau (nếu có) bỏ qua.
pub fn read_layout(bytes: &[u8]) -> Result<LayoutRead, String> {
    let doc = Document::load_mem(bytes).map_err(|e| format!("không đọc được PDF layout: {e}"))?;
    let mut c = Collector::default();
    pdf_extract::output_doc(&doc, &mut c).map_err(|e| format!("không đọc được nội dung PDF layout: {e}"))?;
    Ok(analyse(c))
}

fn analyse(c: Collector) -> LayoutRead {
    let boxes = text_boxes(c.chars);
    let dims_re = Regex::new(r"(?i)^~?\s*(\d+(?:[.,]\d+)?)\s*m?\s*[x×]\s*(\d+(?:[.,]\d+)?)\s*m?$").unwrap();
    let one_re = Regex::new(r"(?i)^~?\s*(\d+(?:[.,]\d+)?)\s*m$").unwrap();

    // 1) nhãn "A m x B m" nằm trong hình chữ nhật có cùng tỉ lệ cạnh -> (nhãn, hình, tỉ lệ điểm/mét)
    struct Found {
        a: f64,
        b: f64,
        rc: Rc,
        scale: f64,
    }
    let mut found: Vec<Found> = Vec::new();
    for t in &boxes {
        let Some(m) = dims_re.captures(&t.text) else { continue };
        let (Some(a), Some(b)) = (num(&m[1]), num(&m[2])) else { continue };
        if a <= 0.0 || b <= 0.0 {
            continue;
        }
        let (cx, cy) = (t.cx(), t.cy());
        let best = c
            .rects
            .iter()
            .filter(|r| cx >= r.x0 && cx <= r.x1 && cy >= r.y0 && cy <= r.y1)
            .filter(|r| {
                let (rw, rh) = (r.x1 - r.x0, r.y1 - r.y0);
                let want = a.max(b) / a.min(b);
                let got = rw.max(rh) / rw.min(rh);
                (got / want - 1.0).abs() <= 0.08
            })
            .min_by(|p, q| ((p.x1 - p.x0) * (p.y1 - p.y0)).total_cmp(&((q.x1 - q.x0) * (q.y1 - q.y0))));
        if let Some(rc) = best {
            let long = (rc.x1 - rc.x0).max(rc.y1 - rc.y0);
            found.push(Found { a, b, rc: *rc, scale: long / a.max(b) });
        }
    }
    found.sort_by(|p, q| (q.a * q.b).total_cmp(&(p.a * p.b)));
    let mut out = LayoutRead::default();
    let Some(st) = found.first() else { return out };
    out.stage = Some(Dims { width: st.a.max(st.b), length: st.a.min(st.b), height: None });
    if let Some(cw) = found.get(1) {
        // cùng một bản vẽ nên cùng tỉ lệ; lệch quá 8% là nhận nhầm hình
        if (cw.scale / st.scale - 1.0).abs() <= 0.08 {
            out.catwalk = Some(Dims { width: cw.a.min(cw.b), length: cw.a.max(cw.b), height: None });
        }
    }

    // 2) khoảng cách từ cạnh sân khấu tới tường
    let r = st.rc;
    let mut best: Option<(f64, Gap)> = None;
    for s in &c.segs {
        if (s.y0 - s.y1).abs() > 0.6 {
            continue; // không nằm ngang
        }
        let (xl, xr) = (s.x0.min(s.x1), s.x0.max(s.x1));
        let y = (s.y0 + s.y1) / 2.0;
        if y < r.y0 - 0.5 || y > r.y1 + 0.5 || xr - xl < 5.0 {
            continue;
        }
        let side = if (xl - r.x1).abs() <= 2.0 {
            Skew::Right
        } else if (xr - r.x0).abs() <= 2.0 {
            Skew::Left
        } else {
            continue;
        };
        let meters = (xr - xl) / st.scale;
        for t in &boxes {
            let Some(m) = one_re.captures(&t.text) else { continue };
            let Some(v) = num(&m[1]) else { continue };
            let (cx, cy) = (t.cx(), t.cy());
            if cx < xl || cx > xr || (cy - y).abs() > 14.0 {
                continue;
            }
            let diff = (v - meters).abs();
            if diff > (0.15f64).max(meters * 0.03) {
                continue;
            }
            if best.as_ref().map_or(true, |(d, _)| diff < *d) {
                best = Some((diff, Gap { side, meters: v }));
            }
        }
    }
    out.gap = best.map(|(_, g)| g);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // PDF giả do tests/fixtures/make_fixtures.py tạo (không có dữ liệu khách).
    const RIGHT: &[u8] = include_bytes!("../tests/fixtures/layout-right.pdf");
    const LEFT: &[u8] = include_bytes!("../tests/fixtures/layout-left.pdf");

    fn dims(w: f64, l: f64) -> Option<Dims> {
        Some(Dims { width: w, length: l, height: None })
    }

    #[test]
    fn reads_stage_catwalk_and_gap_on_the_right() {
        let r = read_layout(RIGHT).unwrap();
        assert_eq!(r.stage, dims(6.0, 3.6));
        // nhãn lối đi nằm DỌC nên phải được ghép lại đúng
        assert_eq!(r.catwalk, dims(1.2, 4.8));
        assert_eq!(r.gap, Some(Gap { side: Skew::Right, meters: 7.6 }));
    }

    #[test]
    fn reads_gap_on_the_left() {
        let r = read_layout(LEFT).unwrap();
        assert_eq!(r.stage, dims(6.0, 3.6));
        assert_eq!(r.gap, Some(Gap { side: Skew::Left, meters: 5.0 }));
    }

    #[test]
    fn garbage_is_an_error_not_a_panic() {
        assert!(read_layout(b"khong phai pdf").is_err());
    }
}
