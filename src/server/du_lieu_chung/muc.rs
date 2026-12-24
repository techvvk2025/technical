//! "Xem mục": tìm, lọc, đếm theo tình trạng, từng trang.

use std::collections::{BTreeMap, HashMap};

use sqlx::types::{Json, Uuid};
use sqlx::{PgPool, Postgres, QueryBuilder};

use super::danh_sach::{self, Hang};
use super::dong_bo::hien;
use super::{bo_dau, NHOM};
use crate::api::du_lieu_chung::{Cot, DanhSach, LocMuc, Muc, NguonTom, NhomTrung, TinhTrang, TrangMuc, TrangTrung, MOI_TRANG, TRUNG_MOI_TRANG};
use crate::server::databases::routing;

/// Số giá trị tối đa của ô chọn Loại, Dự án.
const LUA_CHON_TOI_DA: i64 = 300;
/// Số từ tối đa của ô tìm.
const TU_TOI_DA: usize = 8;

/// Cùng mã, đang dùng, ở nguồn khác trong danh sách.
const TRUNG: &str = "(NOT m.ngung AND EXISTS (SELECT 1 FROM dlc_muc k WHERE k.danh_sach_id = m.danh_sach_id AND k.ma = m.ma AND k.id <> m.id AND NOT k.ngung))";

/// Còn việc chờ ghi lên Sheet. Hàng chờ ở database chính nên các mã được đọc trước rồi đưa vào câu hỏi (bảng `w`).
const CHO: &str = "(w.ma IS NOT NULL)";

/// Các (nguồn, mã) còn chờ ghi, tách thành hai mảng.
type Cho = (Vec<Uuid>, Vec<String>);

async fn dang_cho(pool: &PgPool, nguon: &[(Uuid, NguonTom)]) -> Result<Cho, sqlx::Error> {
    let id: Vec<Uuid> = nguon.iter().filter(|n| n.1.hai_chieu).filter_map(|n| Uuid::parse_str(&n.1.id).ok()).collect();
    Ok(if id.is_empty() { Cho::default() } else { super::sua::cho_ghi(pool, &id).await?.into_iter().unzip() })
}

fn noi_cho(q: &mut QueryBuilder<Postgres>, cho: &Cho) {
    q.push(" LEFT JOIN unnest(").push_bind(cho.0.clone()).push("::uuid[], ").push_bind(cho.1.clone());
    q.push("::text[]) AS w(source_id, ma) ON w.source_id = m.source_id AND w.ma = m.ma");
}

/// Điều kiện lọc, không gồm tình trạng. `cho` = `None` khi câu hỏi không dùng tới "Chờ ghi".
fn dieu_kien(q: &mut QueryBuilder<Postgres>, ds: Uuid, l: &LocMuc, cho: Option<&Cho>) {
    q.push(" FROM dlc_muc m");
    if let Some(c) = cho {
        noi_cho(q, c);
    }
    q.push(" WHERE m.danh_sach_id = ").push_bind(ds);
    // Từng từ, không phân biệt dấu và thứ tự
    for tu in l.tim.split_whitespace().take(TU_TOI_DA) {
        let tu = tu.chars().take(60).collect::<String>().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        let (truoc, sau) = bo_dau("\u{1}").split_once('\u{1}').map(|(a, b)| (a.to_string(), b.to_string())).expect("có chỗ đặt tham số");
        q.push(" AND m.tim LIKE '%' || ").push(truoc).push_bind(tu).push(sau).push(" || '%'");
    }
    if let Ok(id) = Uuid::parse_str(&l.nguon) {
        q.push(" AND m.source_id = ").push_bind(id);
    }
    if !l.loai.is_empty() {
        q.push(" AND m.loai = ").push_bind(l.loai.clone());
    }
    if !l.du_an.is_empty() {
        q.push(" AND m.du_an = ").push_bind(l.du_an.clone());
    }
}

fn theo_tinh_trang(q: &mut QueryBuilder<Postgres>, t: TinhTrang) {
    match t {
        TinhTrang::TatCa => {}
        TinhTrang::DangDung => {
            q.push(" AND NOT m.ngung");
        }
        TinhTrang::Ngung => {
            q.push(" AND m.ngung");
        }
        TinhTrang::TrungMa => {
            q.push(" AND ").push(TRUNG);
        }
        TinhTrang::ChoGhi => {
            q.push(" AND ").push(CHO);
        }
    }
}

type MucDb = (Uuid, Uuid, Json<BTreeMap<String, Option<String>>>, bool, bool, bool);

fn o_cua_muc() -> String {
    format!("m.id, m.source_id, {}", super::dong_bo::doi_tuong("m"))
}

/// Các mục theo bộ lọc, xếp theo mã. Chọn đúng các mục của trang trước rồi mới lấy nội dung:
/// trang cuối của danh sách lớn không phải dựng nội dung cho mọi mục bị bỏ qua.
async fn doc(pool: &PgPool, ds: Uuid, l: &LocMuc, cho: &Cho, gioi_han: i64, bo_qua: i64) -> Result<Vec<MucDb>, sqlx::Error> {
    let mut q = QueryBuilder::new("WITH p AS MATERIALIZED (SELECT m.id");
    dieu_kien(&mut q, ds, l, (l.tinh_trang == TinhTrang::ChoGhi).then_some(cho));
    theo_tinh_trang(&mut q, l.tinh_trang);
    q.push(" ORDER BY m.ma, m.id LIMIT ").push_bind(gioi_han).push(" OFFSET ").push_bind(bo_qua);
    q.push(format!(") SELECT {}, m.ngung, {TRUNG}, {CHO} FROM p JOIN dlc_muc m ON m.id = p.id", o_cua_muc()));
    noi_cho(&mut q, cho);
    q.push(" ORDER BY m.ma, m.id");
    q.build_query_as().fetch_all(pool).await
}

fn doi(cot: &[Cot], nguon: &HashMap<String, String>, (id, src, o, ngung, trung, cho): MucDb) -> Muc {
    let src = src.to_string();
    Muc {
        id: id.to_string(),
        o: cot.iter().map(|c| o.0.get(&c.key).cloned().flatten().map(|v| hien(c.kieu, &v)).unwrap_or_default()).collect(),
        nguon: nguon.get(&src).cloned().unwrap_or_else(|| "Nguồn đã gỡ".into()),
        nguon_id: src,
        tinh_trang: if cho { TinhTrang::ChoGhi } else if ngung { TinhTrang::Ngung } else if trung { TinhTrang::TrungMa } else { TinhTrang::DangDung },
    }
}

async fn mo(pool: &PgPool, ds: &str) -> Result<Option<(Hang, Vec<(Uuid, NguonTom)>)>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(ds) else { return Ok(None) };
    let Some(h) = danh_sach::mot(pool, id).await? else { return Ok(None) };
    Ok(Some((h, danh_sach::nguon_tom(pool, Some(id)).await?)))
}

fn ten_nguon(nguon: &[(Uuid, NguonTom)]) -> HashMap<String, String> {
    nguon.iter().map(|(_, n)| (n.id.clone(), n.ten.clone())).collect()
}

/// Một trang các mã có ở từ hai nguồn trở lên. `None` = không có danh sách này.
pub async fn trung(pool: &PgPool, ds: &str, trang: i64) -> Result<Option<TrangTrung>, sqlx::Error> {
    let Some((h, nguon)) = mo(pool, ds).await? else { return Ok(None) };
    let data = routing::pool_or(NHOM, pool);
    let nhom: Vec<(String, i64)> = sqlx::query_as(
        "SELECT ma, count(*) OVER () FROM dlc_muc WHERE danh_sach_id = $1 AND NOT ngung GROUP BY ma HAVING count(*) > 1 ORDER BY ma LIMIT $2 OFFSET $3",
    )
    .bind(h.id)
    .bind(TRUNG_MOI_TRANG)
    .bind((trang.max(1) - 1).saturating_mul(TRUNG_MOI_TRANG))
    .fetch_all(&data)
    .await?;
    let (cho, ten, cot) = (dang_cho(pool, &nguon).await?, ten_nguon(&nguon), h.cot());
    let ma: Vec<String> = nhom.iter().map(|n| n.0.clone()).collect();
    let mut q = QueryBuilder::new(format!("SELECT {}, m.ngung, true, {CHO}", o_cua_muc()));
    dieu_kien(&mut q, h.id, &LocMuc::default(), Some(&cho));
    q.push(" AND NOT m.ngung AND m.ma = ANY(").push_bind(ma).push(") ORDER BY m.ma, m.source_id");
    let hang: Vec<MucDb> = q.build_query_as().fetch_all(&data).await?;
    let tong = nhom.first().map_or(0, |n| n.1);
    let mut theo: BTreeMap<String, Vec<Muc>> = BTreeMap::new();
    for m in hang {
        let khoa = m.2.get("ma").cloned().flatten().unwrap_or_default();
        theo.entry(khoa).or_default().push(doi(&cot, &ten, m));
    }
    let nhom = nhom
        .into_iter()
        .filter_map(|(ma, _)| {
            let muc = theo.remove(&ma)?;
            let khac = (0..cot.len()).filter(|i| muc.iter().any(|m| m.o[*i] != muc[0].o[*i])).collect();
            Some(NhomTrung { ma, khac, muc })
        })
        .collect();
    let so = nguon.into_iter().map(|n| n.1).collect();
    Ok(Some(TrangTrung { danh_sach: danh_sach::doi(&h, so, 0, tong), nhom, tong }))
}

pub async fn trang(pool: &PgPool, l: &LocMuc) -> Result<Option<TrangMuc>, sqlx::Error> {
    let Some((h, nguon)) = mo(pool, &l.ds).await? else { return Ok(None) };
    let data = routing::pool_or(NHOM, pool);
    let mut q = QueryBuilder::new(format!("SELECT count(*), count(*) FILTER (WHERE NOT m.ngung), count(*) FILTER (WHERE {TRUNG}), count(*) FILTER (WHERE {CHO}), count(*) FILTER (WHERE m.ngung)"));
    let cho = dang_cho(pool, &nguon).await?;
    dieu_kien(&mut q, h.id, l, Some(&cho));
    let dem: (i64, i64, i64, i64, i64) = q.build_query_as().fetch_one(&data).await?;
    let ten = ten_nguon(&nguon);
    let cot = h.cot();
    let muc = doc(&data, h.id, l, &cho, MOI_TRANG, (l.trang.max(1) - 1).saturating_mul(MOI_TRANG)).await?.into_iter().map(|m| doi(&cot, &ten, m)).collect();
    let chon = |c: &'static str| {
        sqlx::query_scalar::<_, String>(match c {
            "loai" => "SELECT DISTINCT loai FROM dlc_muc WHERE danh_sach_id = $1 AND loai IS NOT NULL ORDER BY 1 LIMIT $2",
            _ => "SELECT DISTINCT du_an FROM dlc_muc WHERE danh_sach_id = $1 AND du_an IS NOT NULL ORDER BY 1 LIMIT $2",
        })
        .bind(h.id)
        .bind(LUA_CHON_TOI_DA)
        .fetch_all(&data)
    };
    let (loai, du_an) = (chon("loai").await?, chon("du_an").await?);
    let ds: DanhSach = danh_sach::doi(&h, nguon.into_iter().map(|n| n.1).collect(), dem.1, dem.2);
    Ok(Some(TrangMuc { danh_sach: ds, muc, dem: dem.into(), loai, du_an }))
}

/// Mọi mục theo bộ lọc để xuất file, tối đa `gioi_han`.
pub async fn tat_ca(pool: &PgPool, l: &LocMuc, gioi_han: i64) -> Result<Option<(DanhSach, Vec<Muc>)>, sqlx::Error> {
    let Some((h, nguon)) = mo(pool, &l.ds).await? else { return Ok(None) };
    let ten = ten_nguon(&nguon);
    let cot = h.cot();
    let muc = doc(&routing::pool_or(NHOM, pool), h.id, l, &dang_cho(pool, &nguon).await?, gioi_han, 0).await?.into_iter().map(|m| doi(&cot, &ten, m)).collect();
    Ok(Some((danh_sach::doi(&h, Vec::new(), 0, 0), muc)))
}
