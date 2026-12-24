//! Thêm / sửa nguồn (3 bước: Chọn nguồn → Ghép cột → Xem trước) và gợi ý ghép cột.

use std::collections::BTreeMap;

use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::danh_sach::{self, Hang};
use super::doc_sheet::{self, Dong};
use super::{dong_bo, NHOM};
use crate::api::du_lieu_chung::{Cot, DocThu, NguonInput, XemTruoc, KIND};
use crate::api::equipment::MutationResult;
use crate::api::sheet_sources::SheetSourceInput;
use crate::components::ui::text_fold::fold;
use crate::server::databases::routing;
use crate::server::sheet_sources::{self, SourceError};
use crate::server::sheets::{self, range_tab, GoogleApp};
use crate::server::sync_schedule;

/// Tiêu đề thường gặp của từng cột gốc (không dấu); so nguyên tiêu đề trước, rồi tới tiêu đề bắt đầu bằng chữ đó.
const TEN_THUONG_GAP: [(&str, &[&str]); 9] = [
    ("ma", &["id hang muc", "ma hang muc", "ma vat tu", "ma ccdc", "ma csvc", "id", "ma", "ma so"]),
    ("ma_cty", &["id cong ty", "ma cong ty", "ma tai san", "so tai san"]),
    ("ngay", &["ngay", "ngay nhap", "ngay mua"]),
    ("du_an", &["du an", "toa nha", "toa"]),
    ("hang_muc", &["hang muc", "nhom"]),
    ("loai", &["loai"]),
    ("ten", &["ten hang muc", "ten vat tu", "ten"]),
    ("model", &["model/quy cach", "model", "quy cach"]),
    ("vi_tri", &["vi tri", "khu vuc"]),
];

/// Gợi ý ghép: mỗi tiêu đề chỉ dùng cho một cột.
pub fn goi_y(cot: &[Cot], tieu_de: &[String]) -> BTreeMap<String, String> {
    let td: Vec<(String, &String)> = tieu_de.iter().map(|h| (fold(h).split_whitespace().collect::<Vec<_>>().join(" "), h)).collect();
    let ten = |c: &Cot| -> Vec<String> {
        let mut v = vec![fold(&c.ten)];
        if c.goc {
            v.extend(TEN_THUONG_GAP.iter().filter(|t| t.0 == c.key).flat_map(|t| t.1.iter().map(|s| s.to_string())));
        }
        v
    };
    let mut kq: BTreeMap<String, String> = BTreeMap::new();
    for nguyen in [true, false] {
        for c in cot {
            if kq.contains_key(&c.key) || (!nguyen && !c.goc) {
                continue;
            }
            let hop = ten(c).into_iter().find_map(|t| {
                td.iter().find(|(f, h)| !kq.values().any(|x| x == *h) && if nguyen { *f == t } else { f.starts_with(&format!("{t} ")) }).map(|(_, h)| (*h).clone())
            });
            if let Some(h) = hop {
                kq.insert(c.key.clone(), h);
            }
        }
    }
    kq
}

struct Sach {
    sheet_id: String,
    h: Hang,
}

/// Kiểm phần chung của các bước. `Err` = câu báo cho người dùng.
async fn kiem(pool: &PgPool, n: &NguonInput) -> Result<Result<Sach, String>, sqlx::Error> {
    let sheet_id = match sheets::parse_sheet_input(&n.link) {
        Ok(v) => v,
        Err(m) => return Ok(Err(m)),
    };
    if !(1..=50).contains(&n.hang_tieu_de) {
        return Ok(Err("Hàng tiêu đề phải từ 1 đến 50".into()));
    }
    let h = match Uuid::parse_str(&n.danh_sach_id) {
        Ok(id) => danh_sach::mot(pool, id).await?,
        Err(_) => None,
    };
    Ok(h.map(|h| Sach { sheet_id, h }).ok_or_else(|| "Không tìm thấy danh sách".into()))
}

pub async fn doc_thu(pool: &PgPool, n: &NguonInput) -> Result<DocThu, sqlx::Error> {
    let s = match kiem(pool, n).await? {
        Ok(s) => s,
        Err(message) => return Ok(DocThu { message, ..Default::default() }),
    };
    let app = GoogleApp::CommonData;
    let tabs = match sheets::tabs(app, &s.sheet_id).await {
        Ok(t) => t,
        Err(e) => return Ok(DocThu { message: doc_sheet::cau_loi(&e, &s.sheet_id, &n.tab), ..Default::default() }),
    };
    // Chưa chọn tab: file một tab thì lấy luôn, nhiều tab thì lấy tab đầu để người dùng thấy và đổi
    let Some((tab, so_dong)) = tabs.iter().find(|t| t.0 == n.tab).or(tabs.first()).cloned() else {
        return Ok(DocThu { message: "File này không có tab nào đọc được".into(), ..Default::default() });
    };
    let mut kq = DocThu { tabs: tabs.into_iter().map(|t| t.0).collect(), tab: tab.clone(), ..Default::default() };
    let hang = n.hang_tieu_de as usize;
    let vung = format!("{}!{hang}:{}", doc_sheet::ten_tab(&tab), (hang + 20).min(so_dong.max(hang)));
    let dong = match sheets::fetch_values(app, &s.sheet_id, &vung).await {
        Ok(d) => d,
        Err(e) => {
            kq.message = doc_sheet::cau_loi(&e, &s.sheet_id, &tab);
            return Ok(kq);
        }
    };
    let sach = |c: &String| crate::server::import::text::clean(c);
    let tieu_de: Vec<String> = dong.first().map(|r| r.iter().map(sach).collect()).unwrap_or_default();
    let mau = dong.iter().enumerate().skip(1).find(|(_, r)| r.iter().any(|c| !c.trim().is_empty()));
    kq.dong_mau = mau.map(|(i, _)| hang + i).unwrap_or(0);
    for (i, h) in tieu_de.iter().enumerate() {
        // Tiêu đề lặp lại: app ghép theo tên nên chỉ dùng được cột đầu
        if h.is_empty() || kq.tieu_de.contains(h) {
            continue;
        }
        kq.tieu_de.push(h.clone());
        kq.mau.push(mau.and_then(|(_, r)| r.get(i)).map(sach).unwrap_or_default());
    }
    if kq.tieu_de.is_empty() {
        kq.message = format!("Hàng {hang} của tab \"{tab}\" không có tiêu đề nào. Kiểm tra lại số hàng tiêu đề.");
        return Ok(kq);
    }
    kq.ok = true;
    kq.goi_y = goi_y(&s.h.cot(), &kq.tieu_de);
    kq.message = format!("Đọc được tab {tab} · {} cột tiêu đề", kq.tieu_de.len());
    Ok(kq)
}

fn dong_hien(cot: &[Cot], d: &Dong) -> Vec<String> {
    cot.iter().zip(&d.o).map(|(c, v)| v.as_deref().map(|v| dong_bo::hien(c.kieu, v)).unwrap_or_default()).collect()
}

pub async fn xem_truoc(pool: &PgPool, n: &NguonInput) -> Result<XemTruoc, sqlx::Error> {
    let s = match kiem(pool, n).await? {
        Ok(s) => s,
        Err(message) => return Ok(XemTruoc { message, ..Default::default() }),
    };
    let cot = s.h.cot();
    let kq = match doc_sheet::doc(&s.sheet_id, &n.tab, n.hang_tieu_de as usize, &cot, &n.ghep).await {
        Ok(k) => k,
        Err(l) => return Ok(XemTruoc { message: l.cau, ..Default::default() }),
    };
    let ban_than = Uuid::parse_str(&n.id).unwrap_or(Uuid::nil());
    let ma: Vec<String> = kq.dong.iter().map(|d| d.ma.clone()).collect();
    let trung: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT source_id, count(*) FROM dlc_muc WHERE danh_sach_id = $1 AND source_id <> $2 AND NOT ngung AND ma = ANY($3) GROUP BY source_id ORDER BY 2 DESC",
    )
    .bind(s.h.id)
    .bind(ban_than)
    .bind(&ma)
    .fetch_all(&routing::pool_or(NHOM, pool))
    .await?;
    let se_ngung: i64 = sqlx::query_scalar("SELECT count(*) FROM dlc_muc WHERE source_id = $1 AND NOT ngung AND ma <> ALL($2)")
        .bind(ban_than)
        .bind(&ma)
        .fetch_one(&routing::pool_or(NHOM, pool))
        .await?;
    let ten = danh_sach::nguon(pool, Some(s.h.id)).await?;
    Ok(XemTruoc {
        ok: true,
        message: String::new(),
        dong_doc: kq.tong,
        se_them: kq.dong.len(),
        trung: trung.into_iter().map(|(id, n)| (ten.iter().find(|t| t.1 == id).map(|t| t.2.clone()).unwrap_or_else(|| "nguồn khác".into()), n)).collect(),
        dong_loi: kq.dong_loi,
        se_ngung,
        dau: kq.dong.iter().take(5).map(|d| dong_hien(&cot, d)).collect(),
        loi: kq.loi,
    })
}

pub async fn dang_luu(pool: &PgPool, id: &str) -> Result<Option<NguonInput>, sqlx::Error> {
    let Ok(uid) = Uuid::parse_str(id) else { return Ok(None) };
    let Some(src) = sheet_sources::get(pool, uid).await?.filter(|s| s.kind == KIND) else { return Ok(None) };
    let Some((h, ghep)) = dong_bo::khai_bao(pool, uid).await? else { return Ok(None) };
    let phut: Option<i32> = sqlx::query_scalar("SELECT sync_interval_minutes FROM sheet_sources WHERE id = $1").bind(uid).fetch_one(pool).await?;
    Ok(Some(NguonInput {
        id: id.into(),
        danh_sach_id: h.id.to_string(),
        ten: src.label,
        link: src.sheet_id,
        tab: range_tab(&src.sheet_range).unwrap_or_default(),
        hang_tieu_de: src.header_row,
        tu_dong_bo: phut.unwrap_or(0),
        hai_chieu: super::sua::hai_chieu(pool, uid).await?,
        ghep,
    }))
}

pub async fn luu(pool: &PgPool, actor: Uuid, n: &NguonInput) -> Result<MutationResult, sqlx::Error> {
    let loi = |m: String| Ok(MutationResult::failure(m));
    let s = match kiem(pool, n).await? {
        Ok(s) => s,
        Err(m) => return loi(m),
    };
    let phut = match sync_schedule::validate_interval(Some(n.tu_dong_bo)) {
        Ok(p) => p,
        Err(m) => return loi(m),
    };
    let cot = s.h.cot();
    let ghep: BTreeMap<&String, &String> = n.ghep.iter().filter(|(k, v)| !v.is_empty() && cot.iter().any(|c| c.key == **k)).collect();
    let tieu_de = match doc_sheet::doc_tieu_de(&s.sheet_id, &n.tab, n.hang_tieu_de as usize).await {
        Ok(t) => t,
        Err(e) => return loi(doc_sheet::cau_loi(&e, &s.sheet_id, &n.tab)),
    };
    let thieu = doc_sheet::bao_cao(&cot, &n.ghep, &tieu_de).missing_required;
    if !thieu.is_empty() {
        return loi(format!("Chưa ghép đủ cột: {}", thieu.join(", ")));
    }
    if let Ok(id) = Uuid::parse_str(&n.id) {
        let cho = if n.hai_chieu { 0 } else { super::sua::con_cho(pool, id).await? };
        if cho > 0 {
            return loi(format!("Nguồn này còn {cho} thay đổi chờ ghi lên Google Sheet. Duyệt hoặc bỏ hết ở Chờ duyệt ghi Sheet rồi mới đổi về Chỉ đọc."));
        }
    }
    let input = SheetSourceInput {
        kind: KIND.into(),
        label: n.ten.clone(),
        sheet_input: s.sheet_id.clone(),
        sheet_range: doc_sheet::vung(&n.tab, tieu_de.len()),
        header_row: n.hang_tieu_de,
    };
    // Khai báo nguồn và ghép cột cùng một giao dịch
    let mut tx = pool.begin().await?;
    let id = if n.id.is_empty() {
        sheet_sources::create_in(&mut tx, actor, &input).await
    } else {
        match Uuid::parse_str(&n.id) {
            Ok(id) => sheet_sources::update_in(&mut tx, actor, id, &input).await.map(|_| id),
            Err(_) => return loi("Mã nguồn không hợp lệ".into()),
        }
    };
    let id = match id {
        Ok(id) => id,
        Err(SourceError::Invalid(m)) => return loi(m),
        Err(SourceError::Db(e)) => return Err(e),
    };
    sqlx::query("INSERT INTO dlc_nguon (source_id, danh_sach_id, ghep, hai_chieu) VALUES ($1, $2, $3, $4) ON CONFLICT (source_id) DO UPDATE SET ghep = EXCLUDED.ghep, hai_chieu = EXCLUDED.hai_chieu")
        .bind(id)
        .bind(s.h.id)
        .bind(Json(&ghep))
        .bind(n.hai_chieu)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE sheet_sources SET sync_interval_minutes = $2 WHERE id = $1").bind(id).bind(phut).execute(&mut *tx).await?;
    tx.commit().await?;
    crate::server::sync_schedule::wake();
    // Đã xem trước ở bước 3 nên coi như đã xác nhận
    let p = dong_bo::bam_tay(pool, actor, &id.to_string(), true, true).await?;
    Ok(MutationResult {
        ok: true,
        message: if p.ok { format!("Đã lưu nguồn. {}", p.message) } else { format!("Đã lưu nguồn nhưng chưa đồng bộ được: {}", p.message) },
        code: id.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::du_lieu_chung::{cot_goc, Kieu};

    fn goi(cot: &[Cot], td: &[&str]) -> Vec<(String, String)> {
        goi_y(cot, &td.iter().map(|s| s.to_string()).collect::<Vec<_>>()).into_iter().collect()
    }

    #[test]
    fn goi_y_theo_tieu_de_thuong_gap() {
        let mut cot = cot_goc(None);
        cot.push(Cot { key: "c1".into(), ten: "Đơn vị tính".into(), kieu: Kieu::Chu, ..Default::default() });
        let g = goi(&cot, &["MÃ CSVC", "MÃ TÀI SẢN", "NGÀY NHẬP", "NHÓM", "LOẠI", "TÊN", "QUY CÁCH", "VỊ TRÍ", "ĐƠN VỊ TÍNH", "SỐ SERI"]);
        let co = |k: &str| g.iter().find(|x| x.0 == k).map(|x| x.1.as_str());
        assert_eq!((co("ma"), co("ma_cty"), co("ngay"), co("hang_muc")), (Some("MÃ CSVC"), Some("MÃ TÀI SẢN"), Some("NGÀY NHẬP"), Some("NHÓM")));
        assert_eq!((co("ten"), co("model"), co("vi_tri"), co("c1"), co("du_an")), (Some("TÊN"), Some("QUY CÁCH"), Some("VỊ TRÍ"), Some("ĐƠN VỊ TÍNH"), None));
        // "TÊN HẠNG MỤC" là Tên, không phải Hạng mục; một tiêu đề không dùng hai lần
        let g = goi(&cot, &["ID HẠNG MỤC", "TÊN HẠNG MỤC", "HẠNG MỤC", "MÃ LẠ"]);
        assert_eq!(g, [("hang_muc".into(), "HẠNG MỤC".into()), ("ma".into(), "ID HẠNG MỤC".into()), ("ten".into(), "TÊN HẠNG MỤC".to_string())]);
    }
}
