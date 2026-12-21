//! LOGIC (hàm thuần): đọc chữ ô 14 Thực đơn, ô 16 Thức uống, ô 18 Sắp xếp, ô 20 Hình thức phục vụ của phiếu BEO cho
//! cách tính theo bàn / theo món / theo thức uống (task-ccdc-cai-dat.md, "Ghi nhận từ 2 phiếu BEO mẫu", 21/12/2026).
//! Ô O13 Cụ thể: số khách set Mặn / set Chay, dùng thay dòng đầu set của ô 14 (docs/giao-dien/beo-o.md, O13).
//! Mọi so sánh chữ dùng `fold` (bỏ dấu, viết hoa, dấu câu thành khoảng trắng).

use super::super::matching::fold;

/// Số trong một từ đã `fold` ("03" → 3, "X473" → 473 khi bỏ tiền tố).
fn so(w: &str) -> Option<i32> {
    if !w.is_empty() && w.chars().all(|c| c.is_ascii_digit()) {
        w.parse().ok()
    } else {
        None
    }
}

/// Ô 18 Sắp xếp → (số bàn gồm cả bàn dự phòng (6a), số khách mỗi bàn).
/// - "Set up 47 bàn tròn (44 bàn chính thức, 03 bàn dự phòng) - 11 khách/bàn" → (47, 11)
/// - "Set up 50 bàn chính thức, 03 bàn dự phòng (bàn/10 khách)" → (53, 10)
/// Có cả "N bàn chính thức" và "M bàn dự phòng" thì số bàn = N + M; không thì số đầu tiên đứng trước chữ "bàn".
pub fn so_ban(sap_xep: &str) -> (Option<i32>, Option<i32>) {
    let w: Vec<String> = fold(sap_xep).split_whitespace().map(str::to_string).collect();
    let at = |i: usize| w.get(i).map(String::as_str).unwrap_or("");
    let (mut chinh, mut du, mut dau, mut moi_ban) = (None, None, None, None);
    for i in 0..w.len() {
        if at(i) == "BAN" {
            if let Some(n) = i.checked_sub(1).and_then(|j| so(at(j))) {
                if at(i + 1) == "CHINH" && at(i + 2) == "THUC" {
                    chinh = chinh.or(Some(n));
                } else if at(i + 1) == "DU" && at(i + 2) == "PHONG" {
                    du = du.or(Some(n));
                } else if dau.is_none() {
                    dau = Some(n);
                }
            }
            // "bàn/10 khách" (dấu / thành khoảng trắng): BAN 10 KHACH
            if moi_ban.is_none() && at(i + 2) == "KHACH" {
                moi_ban = so(at(i + 1));
            }
        }
        // "11 khách/bàn": 11 KHACH BAN
        if moi_ban.is_none() && at(i) == "KHACH" && at(i + 1) == "BAN" {
            moi_ban = i.checked_sub(1).and_then(|j| so(at(j)));
        }
    }
    let tong = match (chinh, du) {
        (Some(a), Some(b)) => Some(a + b),
        (Some(a), None) => dau.filter(|d| *d > a).or(Some(a)),
        _ => dau,
    };
    (tong, moi_ban)
}

/// Ô 20: "chia món tại bàn" (5a) → món chia tính theo bàn; còn lại (Portion…) tính theo khách.
pub fn chia_mon(hinh_thuc: &str) -> bool {
    format!(" {} ", fold(hinh_thuc)).contains(" CHIA MON ")
}

/// Một set trong ô 14: số khách (dòng đầu, ví dụ "(x473 KHÁCH)", "X 500"), set Chay hay không, các món.
#[derive(Clone, Debug, PartialEq)]
pub struct SetMon {
    pub chay: bool,
    pub khach: Option<i32>,
    /// mỗi món là một khối giữa các dòng `**` (tên tiếng Anh và tiếng Việt), đã `fold`
    pub mon: Vec<String>,
}

fn la_dau_set(f: &str) -> bool {
    let f = format!(" {f} ");
    f.contains(" SET MENU ") || f.trim_start().starts_with("MENU ")
}

/// Số khách trên dòng đầu set: "X473", "X 08", "X 500".
fn khach_dau_set(f: &str) -> Option<i32> {
    let w: Vec<&str> = f.split_whitespace().collect();
    for (i, t) in w.iter().enumerate() {
        if let Some(n) = t.strip_prefix('X').and_then(so) {
            return Some(n);
        }
        if *t == "X" {
            if let Some(n) = w.get(i + 1).and_then(|x| so(x)) {
                return Some(n);
            }
        }
    }
    None
}

/// Ô 14 Thực đơn → các set. Dòng `**` (hoặc chỉ có dấu *) ngăn các món; không có dòng `**` thì mỗi dòng là một món.
/// Chữ trước dòng đầu set đầu tiên thuộc một set không ghi số khách.
pub fn thuc_don(text: &str) -> Vec<SetMon> {
    let co_sao = text.lines().any(|l| !l.trim().is_empty() && l.trim().chars().all(|c| c == '*'));
    let mut out: Vec<SetMon> = Vec::new();
    let mut khoi = String::new();
    let xong = |out: &mut Vec<SetMon>, khoi: &mut String| {
        let k = khoi.trim().to_string();
        khoi.clear();
        if k.is_empty() {
            return;
        }
        if out.is_empty() {
            out.push(SetMon { chay: false, khach: None, mon: Vec::new() });
        }
        if let Some(s) = out.last_mut() {
            s.mon.push(k);
        }
    };
    for l in text.lines() {
        let t = l.trim();
        if t.is_empty() {
            continue;
        }
        if t.chars().all(|c| c == '*') {
            xong(&mut out, &mut khoi);
            continue;
        }
        let f = fold(t);
        if la_dau_set(&f) {
            xong(&mut out, &mut khoi);
            out.push(SetMon { chay: format!(" {f} ").contains(" CHAY "), khach: khach_dau_set(&f), mon: Vec::new() });
            continue;
        }
        if f.is_empty() {
            continue;
        }
        if !khoi.is_empty() {
            khoi.push(' ');
        }
        khoi.push_str(&f);
        if !co_sao {
            xong(&mut out, &mut khoi);
        }
    }
    xong(&mut out, &mut khoi);
    out.retain(|s| !s.mon.is_empty() || s.khach.is_some());
    out
}

/// Số khách đọc từ ô O13 Cụ thể: set Mặn, set Chay (None = ô không ghi số cho loại đó).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KhachCuThe {
    pub man: Option<i32>,
    pub chay: Option<i32>,
}

/// Ô O13 Cụ thể → số khách set Mặn / set Chay. Đọc lần lượt các từ (đã `fold`: bỏ dấu, không phân biệt hoa thường):
/// chữ "MẶN" / "CHAY" chọn loại; số dạng "xN" / "x N" (ví dụ "(x400)", "(x01)") ngay sau đó là số khách của loại đó.
/// Số không có chữ "mặn" / "chay" đứng trước thì bỏ qua; nhiều dòng cùng loại thì cộng. Không đọc được số nào → None.
/// - "Set menu mặn - share (x400)\nSet menu chay - portion (x01)" → mặn 400, chay 1
pub fn khach_cu_the(text: &str) -> Option<KhachCuThe> {
    let f = fold(text);
    let w: Vec<&str> = f.split_whitespace().collect();
    let mut out = KhachCuThe::default();
    let mut loai: Option<bool> = None; // Some(true) = chay
    let mut i = 0;
    while i < w.len() {
        let (n, buoc) = match w[i] {
            "CHAY" => {
                loai = Some(true);
                (None, 1)
            }
            "MAN" => {
                loai = Some(false);
                (None, 1)
            }
            "X" => match w.get(i + 1).and_then(|x| so(x)) {
                Some(n) => (Some(n), 2),
                None => (None, 1),
            },
            t => (t.strip_prefix('X').and_then(so), 1),
        };
        if let (Some(n), Some(chay)) = (n, loai) {
            let o = if chay { &mut out.chay } else { &mut out.man };
            *o = Some(o.unwrap_or(0) + n);
            loai = None;
        }
        i += buoc;
    }
    (out.man.is_some() || out.chay.is_some()).then_some(out)
}

/// Ghi số khách ô O13 vào các set của ô 14: loại (Mặn / Chay) có số ở O13 và có đúng một set cùng loại ở ô 14 thì
/// set đó lấy số của O13. Loại không có số ở O13, hoặc ô 14 không có / có nhiều set cùng loại: giữ số dòng đầu set.
pub fn ap_khach_cu_the(sets: &mut [SetMon], k: KhachCuThe) {
    for (chay, n) in [(false, k.man), (true, k.chay)] {
        let Some(n) = n else { continue };
        let mut cung_loai = sets.iter_mut().filter(|s| s.chay == chay);
        if let (Some(s), None) = (cung_loai.next(), cung_loai.next()) {
            s.khach = Some(n);
        }
    }
}

/// Từ khóa (đã `fold`) có nằm trong chữ (đã `fold`) như một cụm từ trọn vẹn không.
pub fn co_tu_khoa(chu: &str, tu_khoa: &str) -> bool {
    let k = fold(tu_khoa);
    !k.is_empty() && format!(" {chu} ").contains(&format!(" {k} "))
}

/// Chia `tong_ban` cho các set theo số khách, làm tròn lên (7a: phần Chay tính riêng).
pub fn ban_moi_set(khach: &[i32], tong_ban: i32) -> Vec<i32> {
    let tong: i64 = khach.iter().map(|k| *k as i64).sum();
    if tong <= 0 {
        return khach.iter().map(|_| 0).collect();
    }
    khach.iter().map(|k| ((tong_ban as i64 * *k as i64 + tong - 1) / tong) as i32).collect()
}

/// Số khách của từng set: set có ghi số dùng số đó; set không ghi lấy phần còn lại của `khach_tiec` (chia đều, ít
/// nhất 0). `khach_tiec` = None và có set không ghi số → None.
pub fn khach_moi_set(sets: &[SetMon], khach_tiec: Option<i32>) -> Option<Vec<i32>> {
    let co: i32 = sets.iter().filter_map(|s| s.khach).sum();
    let thieu = sets.iter().filter(|s| s.khach.is_none()).count() as i32;
    if thieu == 0 {
        return Some(sets.iter().map(|s| s.khach.unwrap_or(0)).collect());
    }
    let con = (khach_tiec? - co).max(0);
    Some(sets.iter().map(|s| s.khach.unwrap_or(con / thieu)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_o_18_so_ban() {
        assert_eq!(so_ban("Set up 47 bàn tròn (44 bàn chính thức, 03 bàn dự phòng) - 11 khách/bàn"), (Some(47), Some(11)));
        assert_eq!(so_ban("Set up 50 bàn chính thức, 03 bàn dự phòng (bàn/10 khách)"), (Some(53), Some(10)));
        assert_eq!(so_ban("Set up 30 bàn tròn"), (Some(30), None));
        assert_eq!(so_ban("Layout 6665 5665"), (None, None));
    }

    #[test]
    fn doc_o_20_hinh_thuc() {
        assert!(!chia_mon("Dinner - Portion"));
        assert!(chia_mon("Phục vụ chia món tại bàn"));
    }

    #[test]
    fn doc_o_14_thuc_don() {
        let t = "Set Menu Mặn - Portion (x473 KHÁCH)\nCream Soup\nSúp Kem Bí Đỏ\n**\nBeef Stew - Bread\nBò Hầm Xốt Tiêu - Bánh Mì\n**\nChè Hạt Sen\nSet Menu Chay - Portion (x08 khách)\nSúp Nấm\n**\nKem Dừa";
        let s = thuc_don(t);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].chay, s[0].khach, s[0].mon.len()), (false, Some(473), 3));
        assert_eq!((s[1].chay, s[1].khach, s[1].mon.len()), (true, Some(8), 2));
        assert!(co_tu_khoa(&s[0].mon[0], "Súp"));
        assert!(co_tu_khoa(&s[0].mon[1], "bánh mì") && !co_tu_khoa(&s[0].mon[1], "Mì Ý") && !co_tu_khoa(&s[0].mon[1], "Bò Né"));
        assert!(co_tu_khoa(&s[1].mon[1], "KEM"));
        let s = thuc_don("SET MENU MẶN X 500\nSúp cua\nGà quay");
        assert_eq!((s[0].khach, s[0].mon.len()), (Some(500), 2));
        // không có dòng đầu set: một set không ghi số khách
        let s = thuc_don("Súp cua\nGà quay");
        assert_eq!((s.len(), s[0].khach), (1, None));
        assert!(thuc_don("").is_empty());
    }

    #[test]
    fn doc_o_13_cu_the() {
        let k = khach_cu_the("Set menu mặn - share (x400)\nSet menu chay - portion (x01)");
        assert_eq!(k, Some(KhachCuThe { man: Some(400), chay: Some(1) }));
        // không dấu, hoa thường, "x 25", số bị ngắt sang dòng sau
        assert_eq!(khach_cu_the("SET MENU MAN X 25\nset menu Chay -\n(x3)"), Some(KhachCuThe { man: Some(25), chay: Some(3) }));
        // chỉ có set mặn; số không có loại đứng trước thì bỏ qua
        assert_eq!(khach_cu_the("Phụ thu (x2)\nSet menu mặn (x120)"), Some(KhachCuThe { man: Some(120), chay: None }));
        assert_eq!(khach_cu_the(""), None);
        assert_eq!(khach_cu_the("Set menu mặn - share"), None);
    }

    #[test]
    fn o_13_thay_dong_dau_set_o_14() {
        let mut s = thuc_don("Set Menu Mặn - Portion (x473 KHÁCH)\nSúp\nSet Menu Chay - Portion (x08 khách)\nSúp Nấm");
        ap_khach_cu_the(&mut s, KhachCuThe { man: Some(400), chay: Some(1) });
        assert_eq!(s.iter().map(|x| x.khach).collect::<Vec<_>>(), [Some(400), Some(1)]);
        // O13 chỉ có số chay: set mặn giữ số dòng đầu
        let mut s = thuc_don("Set Menu Mặn (x473)\nSúp\nSet Menu Chay (x08)\nSúp Nấm");
        ap_khach_cu_the(&mut s, KhachCuThe { man: None, chay: Some(5) });
        assert_eq!(s.iter().map(|x| x.khach).collect::<Vec<_>>(), [Some(473), Some(5)]);
        // hai set mặn ở ô 14: không biết chia, giữ như cũ
        let mut s = thuc_don("Set Menu Mặn A (x10)\nSúp\nSet Menu Mặn B (x20)\nGà");
        ap_khach_cu_the(&mut s, KhachCuThe { man: Some(400), chay: None });
        assert_eq!(s.iter().map(|x| x.khach).collect::<Vec<_>>(), [Some(10), Some(20)]);
    }

    #[test]
    fn chia_ban_va_khach_theo_set() {
        assert_eq!(ban_moi_set(&[473, 8], 47), vec![47, 1]);
        assert_eq!(ban_moi_set(&[0], 10), vec![0]);
        let sets = vec![SetMon { chay: false, khach: None, mon: vec![] }, SetMon { chay: true, khach: Some(8), mon: vec![] }];
        assert_eq!(khach_moi_set(&sets, Some(481)), Some(vec![473, 8]));
        assert_eq!(khach_moi_set(&sets, None), None);
    }
}
