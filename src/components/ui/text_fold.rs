//! Search folding shared by the search boxes: lower case, no accents (Vietnamese đ/Đ become d), same result for
//! precomposed (NFC) and decomposed (NFD) text. No dependency, so it runs in the browser too.

/// Base letter -> its accented forms (lower case; upper case is lowered first).
const GROUPS: [(char, &str); 12] = [
    ('a', "àáảãạăằắẳẵặâầấẩẫậäåāąà"),
    ('e', "èéẻẽẹêềếểễệëēęě"),
    ('i', "ìíỉĩịïīîį"),
    ('o', "òóỏõọôồốổỗộơờớởỡợöøōő"),
    ('u', "ùúủũụưừứửữựüūůűų"),
    ('y', "ỳýỷỹỵÿ"),
    ('d', "đð"),
    ('c', "çćč"),
    ('n', "ñńň"),
    ('s', "śšş"),
    ('z', "źżž"),
    ('l', "łľ"),
];

fn fold_char(c: char) -> Option<char> {
    // Combining marks (NFD text): dropped.
    if ('\u{0300}'..='\u{036f}').contains(&c) {
        return None;
    }
    let lower = c.to_lowercase().next().unwrap_or(c);
    for (base, forms) in GROUPS {
        if forms.contains(lower) {
            return Some(base);
        }
    }
    Some(lower)
}

/// Lower-cased text without accents. "ÂM THANH", "am thanh" and "âm thanh" (NFC or NFD) fold to the same string.
pub fn fold(s: &str) -> String {
    s.chars().filter_map(fold_char).collect()
}

/// Character lists for SQL `translate(lower(text), FROM, TO)`: every accented form (lower and upper case) maps to its
/// base letter, so the database folds like `fold` without depending on its locale.
pub fn sql_translate_pairs() -> (String, String) {
    let mut from = String::new();
    let mut to = String::new();
    for (base, forms) in GROUPS {
        for c in forms.chars() {
            for variant in std::iter::once(c).chain(c.to_uppercase()) {
                if !from.contains(variant) {
                    from.push(variant);
                    to.push(base);
                }
            }
        }
    }
    (from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_and_case_are_ignored() {
        assert_eq!(fold("ÂM THANH"), "am thanh");
        assert_eq!(fold("am thanh"), "am thanh");
        assert_eq!(fold("Đèn LED"), "den led");
        assert_eq!(fold("đen"), "den");
        assert_eq!(fold("ĐÈN"), "den");
        assert_eq!(fold("Nguyễn Văn Ưng Ơi"), "nguyen van ung oi");
    }

    #[test]
    fn nfd_equals_nfc() {
        let nfd = "A\u{0302}M THANH \u{0110}e\u{0300}n"; // Â (A + combining circumflex), Đ + è as e + grave
        assert_eq!(fold(nfd), "am thanh den");
        assert_eq!(fold("e\u{0302}\u{0301}"), "e"); // ế as e + circumflex + acute
        assert_eq!(fold("ế"), "e");
    }

    #[test]
    fn plain_text_unchanged_and_empty() {
        assert_eq!(fold("A0004 amply"), "a0004 amply");
        assert_eq!(fold(""), "");
        assert_eq!(fold("Đ"), "d");
    }

    #[test]
    fn sql_translate_lists_match() {
        let (from, to) = sql_translate_pairs();
        assert_eq!(from.chars().count(), to.chars().count());
        let map = |c: char| from.chars().position(|f| f == c).map(|i| to.chars().nth(i).unwrap());
        assert_eq!(map('Đ'), Some('d'));
        assert_eq!(map('ệ'), Some('e'));
        // Mimic translate(lower(..)) in Rust.
        let sim: String = "Thêm THIẾT BỊ Đèn"
            .chars()
            .map(|c| {
                let l = c.to_lowercase().next().unwrap();
                map(c).or_else(|| map(l)).unwrap_or(l)
            })
            .collect();
        assert_eq!(sim, "them thiet bi den");
    }
}
