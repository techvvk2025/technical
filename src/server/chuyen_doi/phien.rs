//! Bản nháp đang làm của một người, và mọi lệnh sửa bản nháp. Mỗi người chỉ thấy và sửa được bản nháp của mình.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use sqlx::types::{Json, Uuid};
use sqlx::{PgConnection, PgPool};

use super::nguon::{self, khong_ghi, NGUON_TOI_DA};
use super::tinh::{self, Nguon};
use crate::tool::kieu::{Cach, Cap, CauHinh, KeXem, KetQua, KhopXem, Lenh, LocSo, Loai, NguonXem, PhuXem, Phien, Quyet, SoXem, MOI_TRANG};

/// Số ô người dùng tự sửa tối đa trong một lần.
const SUA_TAY_TOI_DA: usize = 2_000;
const KHONG_CO: &str = "Bản nháp này đã chạy hoặc không còn. Tải lại trang.";

pub struct Mo {
    pub id: Uuid,
    pub ch: CauHinh,
    pub phien_ban: i32,
    pub nguon: Vec<Nguon>,
}

type HangNguon = (Uuid, String, String, Json<serde_json::Value>, i32, Json<Vec<Vec<String>>>);

pub async fn cac_nguon(c: &mut PgConnection, phien: Uuid) -> Result<Vec<Nguon>, sqlx::Error> {
    let r: Vec<HangNguon> = sqlx::query_as("SELECT id, loai, ten, dia_chi, tieu_de, luoi FROM cd_nguon WHERE phien_id = $1 ORDER BY doc_luc, id").bind(phien).fetch_all(c).await?;
    Ok(r.into_iter().map(|(id, loai, ten, d, t, l)| Nguon { id, loai: Loai::doc(&loai), ten, dia_chi: d.0, tieu_de: t.max(0) as usize, luoi: l.0 }).collect())
}

/// Bản nháp `id` của chính người này. Khóa dòng để hai lệnh liền nhau không đè lên nhau.
pub async fn mo(c: &mut PgConnection, me: Uuid, id: &str) -> Result<Option<Mo>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(None) };
    let r: Option<(Json<CauHinh>, i32)> = sqlx::query_as("SELECT cau_hinh, phien_ban FROM cd_phien WHERE id = $1 AND nguoi_id = $2 AND trang_thai = 'nhap' FOR UPDATE").bind(id).bind(me).fetch_optional(&mut *c).await?;
    let Some((ch, phien_ban)) = r else { return Ok(None) };
    Ok(Some(Mo { id, ch: ch.0, phien_ban, nguon: cac_nguon(c, id).await? }))
}

async fn cat(c: &mut PgConnection, id: Uuid, ch: &CauHinh) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE cd_phien SET cau_hinh = $2, phien_ban = phien_ban + 1 WHERE id = $1").bind(id).bind(Json(ch)).execute(c).await.map(|_| ())
}

/// Bản nháp đang làm (chưa có thì tạo). `moi` = bỏ bản đang làm, bắt đầu lại.
pub async fn dang_lam(pool: &PgPool, me: Uuid, moi: bool) -> Result<Phien, sqlx::Error> {
    if moi {
        sqlx::query("DELETE FROM cd_phien WHERE nguoi_id = $1 AND trang_thai = 'nhap'").bind(me).execute(pool).await?;
    }
    sqlx::query("INSERT INTO cd_phien (nguoi_id) VALUES ($1) ON CONFLICT (nguoi_id) WHERE trang_thai = 'nhap' DO NOTHING").bind(me).execute(pool).await?;
    xem(pool, me).await
}

/// Chỉ đọc bản nháp đang làm, không tạo: chưa có thì trả bản trống.
pub async fn xem(pool: &PgPool, me: Uuid) -> Result<Phien, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM cd_phien WHERE nguoi_id = $1 AND trang_thai = 'nhap'").bind(me).fetch_optional(&mut *tx).await?;
    let Some(id) = id else { return Ok(Phien::default()) };
    let m = mo(&mut tx, me, &id.to_string()).await?.ok_or(sqlx::Error::RowNotFound)?;
    tx.commit().await?;
    let cho = nguon::cho_ghi(pool).await?;
    let mau: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, ten FROM cd_mau ORDER BY lower(ten) LIMIT 100").fetch_all(pool).await?;
    let phu = |n: &Nguon| {
        let c = m.ch.phu.get(&n.id.to_string());
        let da_ghep: BTreeSet<usize> = c.iter().flat_map(|c| c.cap.iter().flatten()).map(|c| c.phu).collect();
        let con_lai = (0..n.rong()).filter(|j| !da_ghep.contains(j) && n.dong().iter().any(|&i| !n.o(i, *j).is_empty())).map(|j| (j, n.ten_cot(j), c.is_some_and(|c| c.lay_them.contains(&j)))).collect();
        PhuXem { con_lai, id: n.id.to_string(), sua_theo: c.is_some_and(|c| c.sua_theo), da_khop: c.is_some_and(|c| c.cap.is_some()) }
    };
    Ok(Phien {
        id: m.id.to_string(),
        phu: m.nguon.iter().filter(|n| !m.ch.chinh.is_empty() && n.id.to_string() != m.ch.chinh).map(phu).collect(),
        nguon: m.nguon.iter().map(|n| xem_nguon(n, khong_ghi(n, &cho))).collect(),
        chinh: m.ch.chinh,
        dich: m.ch.dich,
        co_sua_tay: m.ch.sua_tay.len(),
        mau: mau.into_iter().map(|x| (x.0.to_string(), x.1)).collect(),
    })
}

fn xem_nguon(n: &Nguon, khong_ghi: String) -> NguonXem {
    let dong = n.dong();
    let phu_de = match n.loai {
        Loai::Sheet => String::new(),
        Loai::Excel => n.dia_chi["file"].as_str().unwrap_or_default().to_string(),
        Loai::Db => String::new(),
    };
    let cat = |s: &str| s.chars().take(60).collect::<String>();
    NguonXem {
        id: n.id.to_string(),
        loai: n.loai,
        ten: n.ten.clone(),
        phu_de,
        so_dong: dong.len(),
        tieu_de: n.tieu_de,
        cot: (0..n.rong()).map(|j| (j, n.ten_cot(j))).collect(),
        dau: dong.iter().take(5).map(|&i| n.luoi[i].iter().map(|c| cat(c)).collect()).collect(),
        dong_dau: n.luoi.iter().take(10).map(|r| cat(&r.iter().filter(|c| !c.is_empty()).cloned().collect::<Vec<_>>().join(" · "))).collect(),
        khong_ghi,
    }
}

pub async fn them_nguon(pool: &PgPool, me: Uuid, phien: &str, mut n: Nguon) -> Result<KetQua, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let Some(m) = mo(&mut tx, me, phien).await? else { return Ok(KetQua::loi(KHONG_CO)) };
    if m.nguon.len() as i64 >= NGUON_TOI_DA {
        return Ok(KetQua::loi(format!("Tối đa {NGUON_TOI_DA} nguồn một lần.")));
    }
    // Hai nguồn trùng tên thì đánh số để phân biệt trong lịch sử
    let goc = n.ten.clone();
    let mut so = 1;
    while m.nguon.iter().any(|x| x.ten == n.ten) {
        so += 1;
        n.ten = format!("{goc} ({so})");
    }
    sqlx::query("INSERT INTO cd_nguon (id, phien_id, loai, ten, dia_chi, tieu_de, luoi, doc_luc) VALUES ($1, $2, $3, $4, $5, $6, $7, clock_timestamp())")
        .bind(n.id)
        .bind(m.id)
        .bind(n.loai.ma())
        .bind(&n.ten)
        .bind(Json(&n.dia_chi))
        .bind(n.tieu_de as i32)
        .bind(Json(&n.luoi))
        .execute(&mut *tx)
        .await?;
    cat(&mut tx, m.id, &m.ch).await?;
    tx.commit().await?;
    Ok(KetQua::xong(format!("Đã đọc {} dòng.", n.dong().len()), n.id.to_string()))
}

/// Mẫu khớp cột, lưu theo tên cột để dùng cho lần đọc sau.
#[derive(Serialize, Deserialize)]
struct MauKhop {
    cap: Vec<(String, String, bool, Cach)>,
    sua_theo: bool,
}

fn tim<'a>(ds: &'a [Nguon], id: &str) -> Option<&'a Nguon> {
    ds.iter().find(|n| n.id.to_string() == id)
}

/// Các cột lấy thêm đánh số theo thứ tự đã tích: tích, bỏ một cột thì phần đã sửa của các cột đó tính lại từ đầu.
fn bo_cot_them(ch: &mut CauHinh, rong: usize) {
    ch.sua_tay.retain(|x| x.1 < rong);
    ch.cot_moi.iter_mut().for_each(|c| c.retain(|c| c.cot < rong));
}

fn so_cot_them(ch: &CauHinh) -> usize {
    ch.phu.values().map(|p| p.lay_them.len()).sum()
}

/// Làm một lệnh trên bản nháp. Chỉ sửa bản nháp, chưa đụng tới nguồn nào.
pub async fn lam(pool: &PgPool, me: Uuid, phien: &str, lenh: Lenh) -> Result<KetQua, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let Some(mut m) = mo(&mut tx, me, phien).await? else { return Ok(KetQua::loi(KHONG_CO)) };
    let khong_thay = || Ok(KetQua::loi("Không thấy bảng này. Tải lại trang."));
    let ch = &mut m.ch;
    let mut bao = String::new();
    match lenh {
        Lenh::Chinh(id) => {
            if tim(&m.nguon, &id).is_none() {
                return khong_thay();
            }
            if ch.chinh != id {
                *ch = CauHinh { chinh: id, ..Default::default() };
            }
        }
        Lenh::TieuDe(id, dong) => {
            let Some(n) = tim(&m.nguon, &id).filter(|n| n.loai != Loai::Db && dong + 1 < n.luoi.len()) else { return khong_thay() };
            sqlx::query("UPDATE cd_nguon SET tieu_de = $2 WHERE id = $1").bind(n.id).bind(dong as i32).execute(&mut *tx).await?;
            if ch.chinh == id {
                *ch = CauHinh { chinh: id, ..Default::default() };
            } else {
                ch.phu.remove(&id);
            }
        }
        Lenh::BoNguon(id) => {
            let Some(n) = tim(&m.nguon, &id) else { return khong_thay() };
            sqlx::query("DELETE FROM cd_nguon WHERE id = $1").bind(n.id).execute(&mut *tx).await?;
            if ch.chinh == id {
                *ch = CauHinh::default();
            } else {
                ch.phu.remove(&id);
            }
        }
        Lenh::Cap(id, cap) => {
            let (Some(a), Some(b)) = (tim(&m.nguon, &ch.chinh), tim(&m.nguon, &id).filter(|_| id != ch.chinh)) else { return khong_thay() };
            if cap.iter().any(|c| c.chinh >= a.rong() || c.phu >= b.rong()) {
                return khong_thay();
            }
            if cap.iter().map(|c| c.chinh).collect::<BTreeSet<_>>().len() < cap.len() || cap.iter().map(|c| c.phu).collect::<BTreeSet<_>>().len() < cap.len() {
                return Ok(KetQua::loi("Mỗi cột chỉ dùng trong một cặp."));
            }
            let ghep: BTreeSet<usize> = cap.iter().map(|c| c.phu).collect();
            let p = ch.phu.entry(id).or_default();
            p.lay_them.retain(|j| !ghep.contains(j));
            p.cap = Some(cap);
            bo_cot_them(ch, a.rong());
        }
        Lenh::LayThem(id, cot, co) => {
            let (Some(a), Some(_)) = (tim(&m.nguon, &ch.chinh), tim(&m.nguon, &id).filter(|n| id != ch.chinh && cot < n.rong())) else { return khong_thay() };
            let p = ch.phu.entry(id).or_default();
            if co { p.lay_them.insert(cot) } else { p.lay_them.remove(&cot) };
            bo_cot_them(ch, a.rong());
        }
        Lenh::Quyet(id, dong, q) => {
            let (Some(a), Some(b)) = (tim(&m.nguon, &ch.chinh), tim(&m.nguon, &id).filter(|_| id != ch.chinh)) else { return khong_thay() };
            if dong >= b.luoi.len() || matches!(q, Some(Quyet::Cung(n)) if n <= a.tieu_de || n >= a.luoi.len()) {
                return khong_thay();
            }
            let p = ch.phu.entry(id).or_default();
            p.them.remove(&dong);
            match q {
                Some(q) => p.quyet.insert(dong, q),
                None => p.quyet.remove(&dong),
            };
        }
        Lenh::QuyetHet(id, ly_do) => {
            let (Some(a), Some(b)) = (tim(&m.nguon, &ch.chinh), tim(&m.nguon, &id).filter(|_| id != ch.chinh)) else { return khong_thay() };
            let p = ch.phu.entry(id).or_default();
            let het = tinh::chua_duyet(a, b, p, &ly_do);
            bao = format!("Đã duyệt {} dòng là cùng món.", het.len());
            p.quyet.extend(het.into_iter().map(|(d, n)| (d, Quyet::Cung(n))));
        }
        Lenh::Them(id, dong, co) => {
            let (Some(a), Some(b)) = (tim(&m.nguon, &ch.chinh), tim(&m.nguon, &id).filter(|_| id != ch.chinh)) else { return khong_thay() };
            let p = ch.phu.entry(id).or_default();
            let ds = match dong {
                Some(d) if d < b.luoi.len() => vec![d],
                Some(_) => return khong_thay(),
                None => tinh::chi_o_phu(a, b, p),
            };
            if co { p.them.extend(ds) } else { ds.iter().for_each(|d| { p.them.remove(d); }) }
        }
        Lenh::SuaTheo(id, co) => {
            if tim(&m.nguon, &id).is_none() || id == ch.chinh {
                return khong_thay();
            }
            ch.phu.entry(id).or_default().sua_theo = co;
        }
        Lenh::Dich(d) => ch.dich = d,
        Lenh::BangMoi(ten, cot) => {
            let Some(a) = tim(&m.nguon, &ch.chinh) else { return khong_thay() };
            let rong = a.rong() + so_cot_them(ch);
            if cot.iter().any(|c| c.cot >= rong || c.ten.chars().count() > 100) || ten.chars().count() > 100 {
                return Ok(KetQua::loi("Tên bảng, tên cột tối đa 100 chữ."));
            }
            ch.ten_bang_moi = ten.trim().to_string();
            ch.cot_moi = Some(cot);
        }
        Lenh::SuaTay(dong, cot, gia) => {
            let Some(a) = tim(&m.nguon, &ch.chinh).filter(|a| dong > a.tieu_de && dong < a.luoi.len() && cot < a.rong() + so_cot_them(ch)) else { return khong_thay() };
            ch.sua_tay.retain(|x| (x.0, x.1) != (dong, cot));
            if let Some(g) = gia.map(|g| g.trim().to_string()) {
                if g.chars().count() > 2_000 {
                    return Ok(KetQua::loi("Nội dung một ô tối đa 2.000 chữ."));
                }
                if ch.sua_tay.len() >= SUA_TAY_TOI_DA {
                    return Ok(KetQua::loi(format!("Tối đa {SUA_TAY_TOI_DA} ô sửa tay một lần.")));
                }
                if cot >= a.rong() || g != a.o(dong, cot) || !g.is_empty() {
                    ch.sua_tay.push((dong, cot, g));
                }
            }
        }
        Lenh::LuuMau(id, ten) => {
            let (Some(a), Some(b)) = (tim(&m.nguon, &ch.chinh), tim(&m.nguon, &id)) else { return khong_thay() };
            let ten = ten.trim();
            if ten.is_empty() || ten.chars().count() > 100 {
                return Ok(KetQua::loi("Nhập tên mẫu (tối đa 100 chữ)."));
            }
            let p = ch.phu.entry(id.clone()).or_default();
            let k = MauKhop { cap: p.cap.iter().flatten().map(|c| (a.ten_cot(c.chinh), b.ten_cot(c.phu), c.nhan_dang, c.cach)).collect(), sua_theo: p.sua_theo };
            if k.cap.is_empty() {
                return Ok(KetQua::loi("Chưa có cặp cột nào để lưu."));
            }
            let r = sqlx::query("INSERT INTO cd_mau (ten, noi_dung, nguoi_id) VALUES ($1, $2, $3) ON CONFLICT (lower(ten)) DO NOTHING").bind(ten).bind(Json(k)).bind(me).execute(&mut *tx).await?;
            if r.rows_affected() == 0 {
                return Ok(KetQua::loi("Đã có mẫu tên này. Đặt tên khác."));
            }
            bao = "Đã lưu mẫu.".into();
        }
        Lenh::DungMau(id, mau) => {
            let (Some(a), Some(b)) = (tim(&m.nguon, &ch.chinh), tim(&m.nguon, &id).filter(|_| id != ch.chinh)) else { return khong_thay() };
            let Ok(mau) = Uuid::parse_str(&mau) else { return khong_thay() };
            let Some(k): Option<Json<MauKhop>> = sqlx::query_scalar("SELECT noi_dung FROM cd_mau WHERE id = $1").bind(mau).fetch_optional(&mut *tx).await? else { return khong_thay() };
            let vi_tri = |n: &Nguon, t: &str| (0..n.rong()).find(|&j| n.ten_cot(j) == t);
            let cap: Vec<Cap> = k.cap.iter().filter_map(|c| Some(Cap { chinh: vi_tri(a, &c.0)?, phu: vi_tri(b, &c.1)?, nhan_dang: c.2, cach: c.3 })).collect();
            if cap.is_empty() {
                return Ok(KetQua::loi("Hai bảng này không có cột nào giống tên trong mẫu."));
            }
            bao = format!("Dùng được {} trên {} cặp cột của mẫu.", cap.len(), k.cap.len());
            let p = ch.phu.entry(id).or_default();
            p.cap = Some(cap);
            p.sua_theo = k.sua_theo;
        }
    }
    cat(&mut tx, m.id, &m.ch).await?;
    tx.commit().await?;
    Ok(KetQua::xong(bao, ""))
}

/// Chạy phần tính nặng trên luồng riêng, mỗi lúc một việc để không chiếm bộ nhớ của app.
pub async fn tinh_nang<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, sqlx::Error> {
    static MOT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
    let _g = MOT.acquire().await.map_err(|_| sqlx::Error::WorkerCrashed)?;
    tokio::task::spawn_blocking(f).await.map_err(|_| sqlx::Error::WorkerCrashed)
}

/// Bước 2. Lần đầu thì app tự đề xuất các cặp cột và lưu vào bản nháp.
pub async fn khop(pool: &PgPool, me: Uuid, phien: &str, phu: String) -> Result<Option<KhopXem>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let Some(mut m) = mo(&mut tx, me, phien).await? else { return Ok(None) };
    let (Some(a), Some(b)) = (tim(&m.nguon, &m.ch.chinh).cloned(), tim(&m.nguon, &phu).filter(|_| phu != m.ch.chinh).cloned()) else { return Ok(None) };
    let co = m.ch.phu.get(&phu).and_then(|p| p.cap.clone());
    let moi = co.is_none();
    let (cap, xem) = tinh_nang(move || {
        let cap = co.unwrap_or_else(|| tinh::de_xuat(&a, &b));
        let x = tinh::xem_khop(&a, &b, &cap);
        (cap, x)
    })
    .await?;
    if moi {
        m.ch.phu.entry(phu).or_default().cap = Some(cap);
        cat(&mut tx, m.id, &m.ch).await?;
    }
    tx.commit().await?;
    Ok(Some(xem))
}

/// Bước 3.
pub async fn so(pool: &PgPool, me: Uuid, l: LocSo) -> Result<Option<SoXem>, sqlx::Error> {
    let mut c = pool.begin().await?;
    let Some(m) = mo(&mut c, me, &l.phien).await? else { return Ok(None) };
    drop(c);
    tinh_nang(move || {
        let (a, b) = (tim(&m.nguon, &m.ch.chinh)?, tim(&m.nguon, &l.phu)?);
        Some(tinh::xem_so(a, b, m.ch.phu.get(&l.phu)?, &l))
    })
    .await
}

/// Bước 4: những gì sẽ đổi. `chi_doi` = chỉ các ô sẽ đổi, không kèm ô khác nhau nhưng giữ nguyên.
pub async fn ke(pool: &PgPool, me: Uuid, phien: &str, chi_doi: bool, trang: usize) -> Result<Option<KeXem>, sqlx::Error> {
    let mut c = pool.begin().await?;
    let Some(mut m) = mo(&mut c, me, phien).await? else { return Ok(None) };
    drop(c);
    let cho = nguon::cho_ghi(pool).await?;
    tinh_nang(move || {
        tinh::mo_rong(&mut m.nguon, &mut m.ch);
        let chinh = tim(&m.nguon, &m.ch.chinh)?;
        let k = tinh::ke_hoach(&m.nguon, &m.ch);
        let mut o: Vec<_> = k.o.iter().filter(|o| !chi_doi || o.phu_theo || o.se_thanh != o.chinh).cloned().collect();
        let tong_o = o.len();
        o = o.into_iter().skip(trang.max(1).saturating_sub(1).saturating_mul(MOI_TRANG)).take(MOI_TRANG).collect();
        let chan = match k.chua_so.first() {
            Some(t) => format!("{t}: chưa khớp đủ cột. Quay lại bước Khớp cột."),
            None => tinh::chan(&m.nguon, &m.ch, &k, |n| khong_ghi(n, &cho)),
        };
        Some(KeXem {
            phien_ban: m.phien_ban,
            them: k.them(),
            sua_chinh: k.dem(chinh.id),
            sua_phu: m.nguon.iter().filter(|n| n.id != chinh.id).map(|n| (n.id.to_string(), k.dem(n.id))).collect(),
            chua_duyet: k.chua_duyet,
            cot: k.cot.iter().map(|(n, c, d)| (n.to_string(), c.clone(), *d)).collect(),
            tong_o,
            o,
            dich: m.ch.dich,
            ten_bang_moi: m.ch.ten_bang_moi.clone(),
            dong_moi: if m.ch.dich == crate::tool::kieu::Dich::BangMoi { tinh::sau_khi_doi(chinh, k.doi.iter()).len() - 1 } else { 0 },
            cot_moi: m.ch.cot_moi.clone().unwrap_or_else(|| tinh::cot_moi(chinh)),
            chan,
        })
    })
    .await
}
