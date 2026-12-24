//! Phần máy chủ của màn hình "Chờ duyệt ghi Sheet": danh sách, duyệt, bỏ, ghi lại.

use std::collections::BTreeMap;

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::ghi::{self, KetQua, LoiGhi};
use super::google::{self, SheetThat};
use super::hang_cho::{self, Viec};
use super::logic::ten_truong;
use super::{BAO_TRI, DU_LIEU_CHUNG, THIET_BI};
use crate::api::equipment::MutationResult;
use crate::api::du_lieu_chung::Kieu;
use crate::api::ghi_sheet::{ChoDuyetData, ChoDuyetItem, ChoGhi, LoaiViec};
use crate::server::du_lieu_chung::{dong_bo::hien, ghi as dlc};
use crate::nang_luong::cot::{la_nang_luong, ten_o, theo_kind, KINDS};
use crate::server::sheet_sources;

#[derive(sqlx::FromRow)]
struct Dong {
    #[sqlx(flatten)]
    v: Viec,
    loi: String,
    nguon: Option<String>,
    nguoi: Option<String>,
    luc: String,
}

impl Dong {
    fn hien(self) -> ChoDuyetItem {
        let Dong { v, loi, nguon, nguoi, luc } = self;
        let loai = match v.viec.as_str() {
            "SUA" => LoaiViec::Sua,
            "XOA" => LoaiViec::Xoa,
            _ => LoaiViec::Them,
        };
        let chung = v.kind == DU_LIEU_CHUNG;
        let nang_luong = theo_kind(&v.kind);
        let (truong, kieu) = match loai {
            LoaiViec::Sua if nang_luong.is_some() => (ten_o(&v.kind, &v.khoa).to_string(), Default::default()),
            LoaiViec::Sua if chung => dlc::truong(&v),
            LoaiViec::Sua => (ten_truong(&v.khoa).to_string(), Default::default()),
            _ => Default::default(),
        };
        let so_nl = nang_luong.is_some() && v.khoa.starts_with("so");
        let h = |s: &str| if so_nl { hien(Kieu::So, s) } else if chung && loai == LoaiViec::Sua { hien(kieu, s) } else { s.to_string() };
        ChoDuyetItem {
            id: v.id.to_string(),
            xung_dot: v.trang_thai == "XUNG_DOT",
            truong,
            loai,
            chung,
            nang_luong: nang_luong.is_some(),
            nhom: if let Some(f) = nang_luong { format!("Năng Lượng · {}", f.ten) } else if chung { v.du_lieu.as_ref().and_then(|d| d["ds"].as_str()).unwrap_or("Dữ liệu chung").to_string() } else { "Bảo trì".to_string() },
            cu: h(&v.cu),
            moi: h(&v.moi),
            tren_sheet: h(&v.tren_sheet),
            ma: if nang_luong.is_some() { ghi::ngay_hien(&v.ma) } else { v.ma },
            nguon: nguon.unwrap_or_else(|| "chưa rõ nguồn".to_string()),
            loi,
            nguoi_luc: format!("{} · {luc}", nguoi.unwrap_or_else(|| "—".to_string())),
        }
    }
}

pub async fn danh_sach(pool: &PgPool) -> Result<ChoDuyetData, sqlx::Error> {
    let dong = sqlx::query_as::<_, Dong>(
        "SELECT c.id, c.source_id, c.kind, c.viec, c.ma, c.khoa, c.cu, c.moi, c.tren_sheet, c.du_lieu, c.so_ban, c.trang_thai, c.loi, \
                COALESCE(s.label, (SELECT min(a.label) FROM sheet_sources a WHERE a.kind = c.kind AND a.is_active HAVING count(*) = 1)) AS nguon, \
                u.full_name AS nguoi, to_char(c.luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM HH24:MI') AS luc \
         FROM sheet_cho_ghi c LEFT JOIN sheet_sources s ON s.id = c.source_id LEFT JOIN users u ON u.id = c.nguoi \
         WHERE c.trang_thai IN ('CHO_DUYET', 'XUNG_DOT') ORDER BY c.luc DESC, c.id",
    )
    .fetch_all(pool);
    let cho_ghi = sqlx::query_as::<_, (String, i64, String)>(
        "SELECT kind, count(*), COALESCE(max(loi), '') FROM sheet_cho_ghi WHERE trang_thai = 'CHO_GHI' GROUP BY kind ORDER BY kind",
    )
    .fetch_all(pool);
    let (dong, cho_ghi) = tokio::try_join!(dong, cho_ghi)?;
    let items = dong.into_iter().map(Dong::hien).collect();
    Ok(ChoDuyetData { items, cho_ghi: cho_ghi.into_iter().map(|(kind, so, loi)| ChoGhi { kind, so, loi }).collect() })
}

/// Chia việc theo nguồn sẽ ghi. Việc chưa rõ nguồn mà loại đó không có đúng một nguồn đang bật thì trả lại kèm lý do.
async fn chia_nguon(pool: &PgPool, viec: Vec<Viec>) -> Result<(BTreeMap<Uuid, Vec<Viec>>, Vec<String>), sqlx::Error> {
    let mut theo: BTreeMap<Uuid, Vec<Viec>> = BTreeMap::new();
    let mut loi = Vec::new();
    for v in viec {
        let id = match v.source_id {
            Some(id) => Some(id),
            None => match hang_cho::nguon_bat(pool, &v.kind).await?.as_slice() {
                [s] => Some(s.id),
                _ => None,
            },
        };
        match id {
            Some(id) => theo.entry(id).or_default().push(v),
            None => {
                let m = "chưa rõ ghi vào file nào (cần đúng một nguồn cùng loại đang bật)";
                hang_cho::dat_loi(pool, v.id, m).await?;
                loi.push(format!("{}: {m}", v.ma));
            }
        }
    }
    Ok((theo, loi))
}

/// Trả về future không mượn gì để chạy được trong tác vụ riêng.
pub async fn duyet(pool: &'static PgPool, admin: Uuid, ids: Vec<Uuid>) -> Result<MutationResult, sqlx::Error> {
    let _khoa = super::khoa().await;
    let viec = hang_cho::theo_id(pool, &ids).await?;
    if viec.is_empty() {
        return Ok(MutationResult::failure("Các dòng đã chọn không còn chờ duyệt. Danh sách đã được tải lại."));
    }
    let (theo, loi) = chia_nguon(pool, viec).await?;
    let mut tong = KetQua { loi, ..Default::default() };
    for (id, ds) in theo {
        let Some(src) = sheet_sources::get(pool, id).await? else { continue };
        if !src.is_active {
            tong.loi.push(format!("Nguồn «{}» đang tắt, hãy bật trước khi duyệt", src.label));
            continue;
        }
        let kq = match SheetThat::mo(&src).await {
            Ok(_) if la_nang_luong(&src.kind) => super::chay_nang_luong(pool, &src, ds.clone(), Some(admin)).await,
            Ok(bang) => ghi::duyet(pool, &src, &bang, ds.clone(), admin).await,
            Err(e) => Err(LoiGhi::Dung(google::cau_loi(&e, &src))),
        };
        match kq {
            Ok(k) => {
                if k.da_ghi > 0 {
                    ghi::nhat_ky(pool, admin, "Duyệt ghi lên Google Sheet", &da_xong(pool, &ds).await?).await?;
                }
                tong.da_ghi += k.da_ghi;
                tong.xung_dot += k.xung_dot;
                tong.loi.extend(k.loi);
            }
            Err(LoiGhi::Dung(m)) => tong.loi.push(m),
            Err(LoiGhi::Db(e)) => return Err(e),
        }
    }
    Ok(MutationResult { ok: tong.loi.is_empty() && tong.xung_dot == 0, message: cau_ket_qua(&tong), code: String::new() })
}

/// Những việc trong `ds` đã ghi xong.
async fn da_xong(pool: &PgPool, ds: &[Viec]) -> Result<Vec<Viec>, sqlx::Error> {
    let ids: Vec<Uuid> = ds.iter().map(|v| v.id).collect();
    let xong: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM sheet_cho_ghi WHERE id = ANY($1) AND trang_thai = 'DA_GHI'").bind(&ids).fetch_all(pool).await?;
    Ok(ds.iter().filter(|v| xong.contains(&v.id)).cloned().collect())
}

pub fn cau_ket_qua(k: &KetQua) -> String {
    let mut c = Vec::new();
    if k.da_ghi > 0 {
        c.push(format!("Đã ghi {} dòng lên Google Sheet.", k.da_ghi));
    }
    if k.xung_dot > 0 {
        c.push(format!("{} dòng xung đột: xem tab Xung đột.", k.xung_dot));
    }
    if !k.loi.is_empty() {
        let them = if k.loi.len() > 3 { format!("; và {} dòng khác", k.loi.len() - 3) } else { String::new() };
        c.push(format!("Chưa ghi được: {}{them}", k.loi.iter().take(3).cloned().collect::<Vec<_>>().join("; ")));
    }
    if c.is_empty() {
        c.push("Không còn dòng nào cần ghi.".to_string());
    }
    c.join(" ")
}

pub async fn bo(pool: &'static PgPool, admin: Uuid, ids: Vec<Uuid>) -> Result<MutationResult, sqlx::Error> {
    let _khoa = super::khoa().await;
    let viec = hang_cho::theo_id(pool, &ids).await?;
    if viec.is_empty() {
        return Ok(MutationResult::failure("Các dòng đã chọn không còn chờ duyệt. Danh sách đã được tải lại."));
    }
    let mut xong = Vec::new();
    let mut loi = None;
    for v in viec {
        match ghi::bo(pool, &v, admin).await {
            Ok(()) => xong.push(v),
            Err(LoiGhi::Dung(m)) => {
                loi = Some(m);
                break;
            }
            Err(LoiGhi::Db(e)) => return Err(e),
        }
    }
    ghi::nhat_ky(pool, admin, "Bỏ thay đổi chờ ghi Google Sheet", &xong).await?;
    Ok(match loi {
        Some(m) => MutationResult::failure(format!("Đã bỏ {} dòng. {m}", xong.len())),
        None => MutationResult { ok: true, message: format!("Đã bỏ {} dòng, dùng nội dung của Google Sheet.", xong.len()), code: String::new() },
    })
}

pub async fn ghi_lai(pool: &'static PgPool) -> Result<MutationResult, sqlx::Error> {
    super::ghi_dang_cho(pool, THIET_BI).await;
    super::ghi_dang_cho(pool, BAO_TRI).await;
    super::ghi_dang_cho(pool, DU_LIEU_CHUNG).await;
    for kind in KINDS {
        super::ghi_dang_cho(pool, kind).await;
    }
    let con: Vec<(i64, String)> =
        sqlx::query_as("SELECT count(*), COALESCE(max(loi), '') FROM sheet_cho_ghi WHERE trang_thai = 'CHO_GHI' HAVING count(*) > 0").fetch_all(pool).await?;
    Ok(match con.first() {
        None => MutationResult { ok: true, message: "Không còn dòng nào chờ ghi lên Google Sheet.".to_string(), code: String::new() },
        Some((n, loi)) if loi.is_empty() => MutationResult::failure(format!("Còn {n} dòng chờ ghi. Cần đúng một nguồn cùng loại đang bật.")),
        Some((n, loi)) => MutationResult::failure(format!("Còn {n} dòng chờ ghi: {loi}")),
    })
}
