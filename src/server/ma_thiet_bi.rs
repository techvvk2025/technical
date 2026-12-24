//! ID cũ và ID đang dùng của thiết bị (bảng `ma_thiet_bi`, ghi bởi Tool hỗ trợ › Đổi ID thiết bị).
//! Google Sheet, tem QR, hướng dẫn còn ghi ID cũ vẫn về đúng thiết bị; dấu nhận dạng dòng lịch sử tính theo ID gốc.

use std::collections::{HashMap, HashSet};

use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::components::ui::text_fold::fold;
use crate::server::import::text::{clean, key};

pub const DANG_DOI: &str = "Đang đổi ID thiết bị dở dang. Mở Tool hỗ trợ › Đổi ID thiết bị, bấm Làm tiếp trước.";

#[derive(Debug, Default, Clone)]
pub struct BangMa {
    /// key(ID bất kỳ) → (ID đang dùng, ID gốc)
    ma: HashMap<String, (String, String)>,
    /// key(ID đang dùng) → (các tên cũ, tên đặt ở lần đổi gần nhất)
    ten: HashMap<String, (HashSet<String>, String)>,
}

impl BangMa {
    pub async fn doc(main: &PgPool) -> Result<Self, sqlx::Error> {
        let ma: Vec<(String, String, String)> = sqlx::query_as("SELECT ma, nay, goc FROM ma_thiet_bi").fetch_all(main).await?;
        let ten: Vec<(Uuid, String, String, String)> =
            sqlx::query_as("SELECT d.thiet_bi_id, d.ma_moi, d.ten_cu, d.ten_moi FROM doi_ma_dong d JOIN doi_ma_lan l ON l.id = d.lan_id ORDER BY l.luc, d.stt").fetch_all(main).await?;
        let mut theo: HashMap<Uuid, (String, HashSet<String>, String)> = HashMap::new();
        for (id, ma_moi, cu, moi) in ten {
            let t = theo.entry(id).or_default();
            t.0 = key(&ma_moi);
            if cu != moi {
                t.1.insert(clean(&cu));
            }
            t.2 = moi;
        }
        Ok(Self {
            ma: ma.into_iter().map(|(m, nay, goc)| (key(&m), (nay, goc))).collect(),
            ten: theo.into_values().filter(|t| !t.1.is_empty()).map(|(m, cu, moi)| (m, (cu, moi))).collect(),
        })
    }

    /// Bảng giả cho test (cả test của khối khác).
    #[doc(hidden)]
    pub fn thu(ds: &[(&str, &str, &str)]) -> Self {
        Self { ma: ds.iter().map(|(m, n, g)| (key(m), (n.to_string(), g.to_string()))).collect(), ten: HashMap::new() }
    }

    /// ID đang dùng; ID lạ thì giữ nguyên.
    pub fn nay(&self, ma: &str) -> String {
        self.ma.get(&key(ma)).map_or_else(|| ma.to_string(), |x| x.0.clone())
    }

    /// ID gốc, chỉ để tính dấu nhận dạng.
    pub fn goc<'a>(&'a self, ma: &'a str) -> &'a str {
        self.ma.get(&key(ma)).map_or(ma, |x| x.1.as_str())
    }

    pub fn cung(&self, a: &str, b: &str) -> bool {
        key(&self.nay(a)) == key(&self.nay(b))
    }

    /// Mọi ID của thiết bị đang mang `ma`, kể cả `ma`.
    pub fn moi_ma(&self, ma: &str) -> Vec<String> {
        let nay = key(&self.nay(ma));
        let mut v: Vec<String> = self.ma.iter().filter(|(_, x)| key(&x.0) == nay).map(|(k, _)| k.to_uppercase()).collect();
        v.push(ma.trim().to_uppercase());
        v.sort();
        v.dedup();
        v
    }

    /// Sheet còn ghi tên cũ của thiết bị đã đổi tên bằng tool thì không kéo tên cũ về app.
    pub fn con_ten_cu(&self, ma: &str, ten_sheet: &str, ten_app: &str) -> bool {
        self.ten.get(&key(&self.nay(ma))).is_some_and(|(cu, moi)| moi == ten_app && cu.contains(&clean(ten_sheet)))
    }
}

/// Có lần đổi ID dở dang: đồng bộ và ghi Sheet phải chờ, vì các bảng chưa cùng một ID.
pub async fn dang_do(main: &PgPool) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM doi_ma_lan WHERE NOT xong)").fetch_one(main).await
}

/// ID đang dùng của thiết bị từng mang `ma`. `None` = ID này chưa đổi lần nào, hoặc chính là ID đang dùng.
pub async fn ma_nay(main: &PgPool, ma: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT nay FROM ma_thiet_bi WHERE ma = upper($1) AND nay <> ma").bind(ma.trim()).fetch_optional(main).await
}

/// Chữ viết tắt cho ID: bỏ dấu, Đ thành D; một chữ lấy `mot_chu` chữ cái đầu, nhiều chữ lấy chữ cái đầu mỗi chữ.
/// Chữ bắt đầu bằng số không tính. Không còn chữ nào thì rỗng.
pub fn chu_dau(ten: &str, mot_chu: usize) -> String {
    let s: String = fold(ten).to_uppercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    let words: Vec<&str> = s.split_whitespace().filter(|w| w.starts_with(|c: char| c.is_ascii_alphabetic())).collect();
    match words[..] {
        [] => String::new(),
        [mot] => mot.chars().filter(char::is_ascii_alphanumeric).take(mot_chu).collect(),
        _ => words.iter().filter_map(|w| w.chars().next()).take(12).collect(),
    }
}

/// `prefix-NNNNN` với số tiếp theo sau số lớn nhất đang dùng với cùng phần chữ `prefix`.
pub fn so_tiep(prefix: &str, da_co: &[String]) -> String {
    let dau = format!("{prefix}-");
    let max = da_co.iter().filter_map(|m| m.strip_prefix(dau.as_str())).filter_map(|n| n.parse::<u32>().ok()).max().unwrap_or(0);
    format!("{prefix}-{:05}", max + 1)
}
