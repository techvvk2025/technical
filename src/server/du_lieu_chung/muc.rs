//! "Xem mục": tìm, lọc, đếm theo tình trạng, từng trang.

use std::collections::{BTreeMap, HashMap};

use sqlx::types::{Json, Uuid};
use sqlx::{PgPool, Postgres, QueryBuilder};

use super::danh_sach::{self, Hang};
use super::dong_bo::hien;
use super::{bo_dau, NHOM};
use crate::api::du_lieu_chung::{Cot, DanhSach, LocMuc, Muc, NguonTom, TinhTrang, TrangMuc, MOI_TRANG};
use crate::server::databases::routing;

/// Số giá trị tối đa của ô chọn Loại, Dự án.
const LUA_CHON_TOI_DA: i64 = 300;
/// Số từ tối đa của ô tìm.
const TU_TOI_DA: usize = 8;

/// Cùng mã, đang dùng, ở nguồn khác trong danh sách.
const TRUNG: &str = "(NOT m.ngung AND EXISTS (SELECT 1 FROM dlc_muc k WHERE k.danh_sach_id = m.danh_sach_id AND k.ma = m.ma AND k.id <> m.id AND NOT k.ngung))";

/// Điều kiện lọc, không gồm tình trạng.
fn dieu_kien(q: &mut QueryBuilder<Postgres>, ds: Uuid, l: &LocMuc) {
    q.push(" FROM dlc_muc m WHERE m.danh_sach_id = ").push_bind(ds);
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
    }
}

type MucDb = (Uuid, Uuid, Json<BTreeMap<String, Option<String>>>, bool, bool);

/// Các mục theo bộ lọc, xếp theo mã.
async fn doc(pool: &PgPool, ds: Uuid, l: &LocMuc, gioi_han: i64, bo_qua: i64) -> Result<Vec<MucDb>, sqlx::Error> {
    let mut q = QueryBuilder::new(format!(
        "SELECT m.id, m.source_id, jsonb_build_object('ma', m.ma, 'ma_cty', m.ma_cty, 'ngay', m.ngay::text, 'du_an', m.du_an, \
         'hang_muc', m.hang_muc, 'loai', m.loai, 'ten', m.ten, 'model', m.model, 'vi_tri', m.vi_tri) || m.them, m.ngung, {TRUNG}"
    ));
    dieu_kien(&mut q, ds, l);
    theo_tinh_trang(&mut q, l.tinh_trang);
    q.push(" ORDER BY m.ma, m.id LIMIT ").push_bind(gioi_han).push(" OFFSET ").push_bind(bo_qua);
    q.build_query_as().fetch_all(pool).await
}

fn doi(cot: &[Cot], nguon: &HashMap<Uuid, String>, (id, src, o, ngung, trung): MucDb) -> Muc {
    Muc {
        id: id.to_string(),
        o: cot.iter().map(|c| o.0.get(&c.key).cloned().flatten().map(|v| hien(c.kieu, &v)).unwrap_or_default()).collect(),
        nguon: nguon.get(&src).cloned().unwrap_or_else(|| "Nguồn đã gỡ".into()),
        tinh_trang: if ngung { TinhTrang::Ngung } else if trung { TinhTrang::TrungMa } else { TinhTrang::DangDung },
    }
}

async fn mo(pool: &PgPool, l: &LocMuc) -> Result<Option<(Hang, Vec<(Uuid, Uuid, String)>)>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(&l.ds) else { return Ok(None) };
    let Some(h) = danh_sach::mot(pool, id).await? else { return Ok(None) };
    Ok(Some((h, danh_sach::nguon(pool, Some(id)).await?)))
}

pub async fn trang(pool: &PgPool, l: &LocMuc) -> Result<Option<TrangMuc>, sqlx::Error> {
    let Some((h, nguon)) = mo(pool, l).await? else { return Ok(None) };
    let data = routing::pool_or(NHOM, pool);
    let mut q = QueryBuilder::new(format!("SELECT count(*), count(*) FILTER (WHERE NOT m.ngung), count(*) FILTER (WHERE {TRUNG}), count(*) FILTER (WHERE m.ngung)"));
    dieu_kien(&mut q, h.id, l);
    let dem: (i64, i64, i64, i64) = q.build_query_as().fetch_one(&data).await?;
    let ten: HashMap<Uuid, String> = nguon.iter().map(|n| (n.1, n.2.clone())).collect();
    let cot = h.cot();
    let muc = doc(&data, h.id, l, MOI_TRANG, (l.trang.max(1) - 1).saturating_mul(MOI_TRANG)).await?.into_iter().map(|m| doi(&cot, &ten, m)).collect();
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
    let ds: DanhSach = danh_sach::doi(&h, nguon.into_iter().map(|n| NguonTom { id: n.1.to_string(), ten: n.2 }).collect(), dem.1, dem.2);
    Ok(Some(TrangMuc { danh_sach: ds, muc, dem: [dem.0, dem.1, dem.2, dem.3], loai, du_an }))
}

/// Mọi mục theo bộ lọc để xuất file, tối đa `gioi_han`.
pub async fn tat_ca(pool: &PgPool, l: &LocMuc, gioi_han: i64) -> Result<Option<(DanhSach, Vec<Muc>)>, sqlx::Error> {
    let Some((h, nguon)) = mo(pool, l).await? else { return Ok(None) };
    let ten: HashMap<Uuid, String> = nguon.iter().map(|n| (n.1, n.2.clone())).collect();
    let cot = h.cot();
    let muc = doc(&routing::pool_or(NHOM, pool), h.id, l, gioi_han, 0).await?.into_iter().map(|m| doi(&cot, &ten, m)).collect();
    Ok(Some((danh_sach::doi(&h, Vec::new(), 0, 0), muc)))
}
