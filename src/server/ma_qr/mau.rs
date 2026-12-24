//! Mẫu QR: đọc nguồn, kiểm tra, lưu thành từng bản, danh sách mã.

use std::collections::{HashMap, HashSet};

use sqlx::types::{Json, Uuid};
use sqlx::{PgPool, Postgres, QueryBuilder};

use super::trang::{kiem, mot_tem, Tem};
use super::ve::{noi_dung, Ma, MA_DAI_NHAT};
use crate::server::auth::users::AuthUser;
use crate::server::chuyen_doi::nguon::{self, Doc};
use crate::server::chuyen_doi::tinh::Nguon;
use crate::tool::kieu::{KetQua, Loai};
use crate::tool::kieu_qr::*;

/// Cột lọc: từ 2 tới chừng này giá trị khác nhau.
const GIA_TRI_LOC: usize = 50;
const GIO: &str = "to_char(m.luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI')";

enum KetDoc {
    Xong(Box<Nguon>),
    ChonTab(Vec<String>),
}

async fn doc_nguon(pool: &PgPool, me: &AuthUser, quyen: &[String], n: &NguonQr) -> Result<KetDoc, String> {
    match n.loai {
        Loai::Sheet => Ok(match nguon::doc_sheet(&n.link, &n.tab).await? {
            Doc::Xong(n) => KetDoc::Xong(Box::new(n)),
            Doc::ChonTab(t) => KetDoc::ChonTab(t),
        }),
        Loai::Db if n.bang.is_empty() => Err("Chọn bảng.".into()),
        Loai::Db => nguon::doc_db(pool, &n.bang, me, quyen).await.map(|n| KetDoc::Xong(Box::new(n))),
        Loai::Excel => Err("Nguồn mã chỉ nhận Database hoặc Google Sheet.".into()),
    }
}

/// Dòng tiêu đề và các dòng dữ liệu.
fn tach(n: &Nguon) -> (&[String], &[Vec<String>]) {
    (&n.luoi[n.tieu_de], &n.luoi[n.tieu_de + 1..])
}

fn la_cot_ma(ten: &str) -> bool {
    let t = ten.trim().to_lowercase();
    t == "id" || t == "mã" || t.starts_with("id ") || t.starts_with("mã ") || t == "code"
}

/// "Kiểm tra nguồn": đọc được thì trả các cột.
pub async fn kiem_nguon(pool: &PgPool, me: &AuthUser, quyen: &[String], n: &NguonQr) -> KiemNguon {
    let n = match doc_nguon(pool, me, quyen, n).await {
        Ok(KetDoc::Xong(n)) => n,
        Ok(KetDoc::ChonTab(tab)) => return KiemNguon { tab, message: "File có nhiều tab. Chọn một tab.".into(), ..Default::default() },
        Err(message) => return KiemNguon { message, ..Default::default() },
    };
    let (dau, dong) = tach(&n);
    let cot: Vec<CotNguon> = dau
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.is_empty())
        .map(|(i, t)| CotNguon { ten: t.clone(), vi_du: dong.iter().map(|d| &d[i]).filter(|v| !v.is_empty()).take(3).map(|v| v.chars().take(60).collect()).collect() })
        .collect();
    let co = |f: &dyn Fn(&str) -> bool| cot.iter().map(|c| c.ten.as_str()).find(|t| f(t)).unwrap_or_default().to_string();
    let goi_y = (co(&la_cot_ma), co(&|t| t.to_lowercase().starts_with("tên")));
    KiemNguon { ok: true, so_dong: dong.iter().filter(|d| d.iter().any(|c| !c.is_empty())).count(), ten: n.ten.clone(), cot, goi_y, ..Default::default() }
}

/// Danh sách mã lấy ra từ nguồn.
#[derive(Default)]
struct DocMa {
    dong: Vec<DongMa>,
    cot_loc: Vec<String>,
    trong: usize,
    gop: usize,
    /// Mã có nhiều tên khác nhau
    lech: Vec<String>,
    dai: Vec<String>,
}

fn lay_ma(dau: &[String], dong: &[Vec<String>], cot_ma: usize, cot_ten: usize) -> DocMa {
    let mut ra = DocMa::default();
    let mut vi_tri: HashMap<&str, usize> = HashMap::new();
    let mut goc = Vec::new();
    for d in dong.iter().filter(|d| d.iter().any(|c| !c.is_empty())) {
        let (ma, ten) = (d[cot_ma].as_str(), &d[cot_ten]);
        if ma.is_empty() {
            ra.trong += 1;
        } else if let Some(i) = vi_tri.get(ma) {
            ra.gop += 1;
            if ra.dong[*i].ten != *ten && !ra.lech.iter().any(|l| l == ma) {
                ra.lech.push(ma.into());
            }
        } else {
            if ma.chars().count() > MA_DAI_NHAT {
                ra.dai.push(ma.chars().take(30).collect());
            }
            vi_tri.insert(ma, ra.dong.len());
            goc.push(d);
            ra.dong.push(DongMa { ma: ma.into(), ten: ten.clone(), ..Default::default() });
        }
    }
    let loc: Vec<usize> = (0..dau.len())
        .filter(|i| *i != cot_ma && *i != cot_ten && !dau[*i].is_empty())
        .filter(|i| {
            let mut khac = HashSet::new();
            goc.iter().all(|d| d[*i].is_empty() || !khac.insert(&d[*i]) || khac.len() <= GIA_TRI_LOC) && khac.len() > 1 && khac.len() < goc.len()
        })
        .take(3)
        .collect();
    for (d, g) in ra.dong.iter_mut().zip(&goc) {
        for (k, i) in loc.iter().enumerate() {
            d.cot[k] = g[*i].clone();
        }
    }
    ra.cot_loc = loc.into_iter().map(|i| dau[i].clone()).collect();
    ra
}

fn vai_ma(v: &[String]) -> String {
    let con = v.len().saturating_sub(5);
    let s = v.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    if con > 0 { format!("{s} và {con} mã khác") } else { s }
}

/// Đủ thứ để lưu, sau khi đọc nguồn và kiểm tra.
pub struct DaKiem {
    pub kq: KiemMau,
    ma: DocMa,
    cau_hinh: CauHinh,
}

/// Kiểm tra toàn bộ trước khi lưu: nguồn, mã, từng form, tem mẫu. `id` rỗng = mẫu mới.
pub async fn kiem_mau(pool: &PgPool, me: &AuthUser, quyen: &[String], id: &str, ten: &str, cau_hinh: &CauHinh, dia_chi: &str) -> Result<DaKiem, sqlx::Error> {
    let mut ch = cau_hinh.clone();
    let mut muc = Vec::new();
    let mut them = |ok: bool, ten: &str, chi_tiet: String| muc.push(MucKiem { ok, ten: ten.into(), chi_tiet });

    let ten = ten.trim();
    let trung: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM qr_mau WHERE NOT da_xoa AND lower(ten) = lower($1) AND id::text <> $2)").bind(ten).bind(id).fetch_one(pool).await?;
    match ten {
        "" => them(false, "Tên mẫu", "Chưa đặt tên.".into()),
        t if t.chars().count() > 100 => them(false, "Tên mẫu", "Tên dài quá 100 ký tự.".into()),
        _ if trung => them(false, "Tên mẫu", "Đã có mẫu khác cùng tên.".into()),
        t => them(true, "Tên mẫu", t.into()),
    }

    let mut ma = DocMa::default();
    match doc_nguon(pool, me, quyen, &ch.nguon).await {
        Err(e) => them(false, "Nguồn mã", e),
        Ok(KetDoc::ChonTab(_)) => them(false, "Nguồn mã", "Chưa chọn tab.".into()),
        Ok(KetDoc::Xong(n)) => {
            ch.nguon.ten = n.ten.clone();
            them(true, "Nguồn mã", format!("Đọc được {}", n.ten));
            let (dau, dong) = tach(&n);
            let tim = |c: &str| match dau.iter().filter(|d| !c.is_empty() && *d == c).count() {
                0 => Err(if c.is_empty() { "Chưa chọn cột.".to_string() } else { format!("Nguồn không có cột “{c}”.") }),
                1 => Ok(dau.iter().position(|d| d == c).unwrap_or_default()),
                n => Err(format!("Nguồn có {n} cột cùng tên “{c}”.")),
            };
            match (tim(&ch.cot_ma), tim(&ch.cot_ten)) {
                (Ok(a), Ok(b)) => {
                    ma = lay_ma(dau, dong, a, b);
                    let mut loi = Vec::new();
                    if ma.dong.is_empty() {
                        loi.push("Cột này không có mã nào.".to_string());
                    }
                    if !ma.lech.is_empty() {
                        loi.push(format!("{} mã có nhiều tên khác nhau: {}.", ma.lech.len(), vai_ma(&ma.lech)));
                    }
                    if !ma.dai.is_empty() {
                        loi.push(format!("{} mã dài quá {MA_DAI_NHAT} ký tự: {}.", ma.dai.len(), vai_ma(&ma.dai)));
                    }
                    if loi.is_empty() {
                        let mut s = format!("{} mã", ma.dong.len());
                        if ma.gop > 0 {
                            s += &format!(", gộp {} dòng trùng", ma.gop);
                        }
                        if ma.trong > 0 {
                            s += &format!(", bỏ qua {} dòng không có mã", ma.trong);
                        }
                        them(true, "Cột làm mã", s);
                    } else {
                        them(false, "Cột làm mã", loi.join(" "));
                    }
                    them(true, "Cột tên in trên tem", ch.cot_ten.clone());
                }
                (a, b) => {
                    for (k, r, c) in [("Cột làm mã", a, &ch.cot_ma), ("Cột tên in trên tem", b, &ch.cot_ten)] {
                        match r {
                            Ok(_) => them(true, k, c.clone()),
                            Err(e) => them(false, k, e),
                        }
                    }
                }
            }
        }
    }

    ch.form.retain(|f| FORM.iter().any(|x| x.0 == f));
    ch.form.sort();
    ch.form.dedup();
    if ch.form.is_empty() {
        them(false, "Form mở ra khi quét", "Chưa chọn form nào.".into());
    } else if !ma.dong.is_empty() {
        // Hai form có sẵn đều cần một thiết bị trong Danh sách thiết bị
        let cac: Vec<&str> = ma.dong.iter().map(|d| d.ma.as_str()).collect();
        let khop: i64 = sqlx::query_scalar("SELECT count(*) FROM (SELECT DISTINCT upper(x) AS x FROM unnest($1::text[]) x) s WHERE EXISTS (SELECT 1 FROM equipment e WHERE e.deleted_at IS NULL AND upper(e.code) = s.x)").bind(&cac).fetch_one(pool).await?;
        for f in &ch.form {
            them(khop > 0, ten_form(f), format!("{khop} trên {} mã có trong Danh sách thiết bị", cac.len()));
        }
    }

    let mut tem = String::new();
    if let Some(d) = ma.dong.first().filter(|_| ma.dai.is_empty()) {
        let c = CaiTem::default();
        let thu = Ma::tao(noi_dung(dia_chi, "MMMMMM", &d.ma)).and_then(|qr| {
            let t = Tem { ma: d.ma.clone(), ten: d.ten.clone(), qr };
            kiem(&t, &c)?;
            mot_tem(&t, &c)
        });
        match thu {
            Ok(s) => {
                tem = s;
                them(true, "Đọc lại tem mẫu", format!("Đúng mã {}", d.ma));
            }
            Err(e) => them(false, "Đọc lại tem mẫu", e),
        }
    }
    let kq = KiemMau { dat: muc.iter().all(|m| m.ok) && !tem.is_empty(), so_ma: ma.dong.len(), muc, tem };
    Ok(DaKiem { kq, ma, cau_hinh: ch })
}

/// Mã ngắn của mẫu, nằm trong QR: 6 ký tự, bỏ các chữ dễ nhầm.
fn ma_ngan() -> String {
    const CHU: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    nguon::ma_moi().as_bytes()[..6].iter().map(|b| CHU[(b % 32) as usize] as char).collect()
}

async fn ghi_ma(c: &mut sqlx::PgConnection, id: Uuid, ma: &DocMa) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM qr_ma WHERE mau_id = $1").bind(id).execute(&mut *c).await?;
    let cot = |f: &dyn Fn(&DongMa) -> String| ma.dong.iter().map(f).collect::<Vec<_>>();
    let l = |k: usize| cot(&move |d| d.cot[k].clone());
    sqlx::query("INSERT INTO qr_ma (mau_id, ma, ten, loc, stt) SELECT $1, x.ma, x.ten, ARRAY[x.a, x.b, x.c], x.stt FROM unnest($2::text[], $3::text[], $4::text[], $5::text[], $6::text[]) WITH ORDINALITY AS x (ma, ten, a, b, c, stt)")
        .bind(id)
        .bind(cot(&|d| d.ma.clone()))
        .bind(cot(&|d| d.ten.clone()))
        .bind(l(0))
        .bind(l(1))
        .bind(l(2))
        .execute(&mut *c)
        .await?;
    sqlx::query("UPDATE qr_mau SET cot_loc = $2, doc_luc = now() WHERE id = $1").bind(id).bind(&ma.cot_loc).execute(&mut *c).await?;
    Ok(())
}

/// Lưu mẫu sau khi kiểm tra đạt, giữ thêm một bản. `id` rỗng = mẫu mới.
/// `tu_ban` = lấy cài đặt từ bản cũ (khôi phục khi có `id`, tạo bản sao khi mẫu mới).
pub async fn luu(pool: &PgPool, me: &AuthUser, id: &str, ten: &str, k: DaKiem, tu_ban: &str) -> Result<KetQua, sqlx::Error> {
    if !k.kq.dat {
        let sai: Vec<String> = k.kq.muc.iter().filter(|m| !m.ok).map(|m| format!("{}: {}", m.ten, m.chi_tiet)).collect();
        return Ok(KetQua::loi(format!("Chưa lưu. {}", sai.join(" "))));
    }
    let (ten, tu_ban) = (ten.trim(), tu_ban.chars().take(120).collect::<String>());
    let mut tx = pool.begin().await?;
    let (mau, ban, viec) = if id.is_empty() {
        let moi: Uuid = sqlx::query_scalar("INSERT INTO qr_mau (ma_ngan, ten, cau_hinh, nguoi) VALUES ($1, $2, $3, $4) RETURNING id").bind(ma_ngan()).bind(ten).bind(Json(&k.cau_hinh)).bind(&me.username).fetch_one(&mut *tx).await?;
        (moi, 1, if tu_ban.is_empty() { "tao" } else { "sao" })
    } else {
        let Ok(id) = Uuid::parse_str(id) else { return Ok(KetQua::loi("Không tìm thấy mẫu này.")) };
        let r: Option<i32> = sqlx::query_scalar("UPDATE qr_mau SET ten = $2, cau_hinh = $3, nguoi = $4, luc = now(), ban = ban + 1, da_xoa = false WHERE id = $1 RETURNING ban")
            .bind(id)
            .bind(ten)
            .bind(Json(&k.cau_hinh))
            .bind(&me.username)
            .fetch_optional(&mut *tx)
            .await?;
        let Some(ban) = r else { return Ok(KetQua::loi("Không tìm thấy mẫu này.")) };
        (id, ban, if tu_ban.is_empty() { "sua" } else { "khoi_phuc" })
    };
    sqlx::query("INSERT INTO qr_ban (mau_id, ban, ten, cau_hinh, viec, tu_ban, nguoi) VALUES ($1, $2, $3, $4, $5, $6, $7)").bind(mau).bind(ban).bind(ten).bind(Json(&k.cau_hinh)).bind(viec).bind(tu_ban).bind(&me.username).execute(&mut *tx).await?;
    ghi_ma(&mut tx, mau, &k.ma).await?;
    tx.commit().await?;
    Ok(KetQua::xong(format!("Đã lưu mẫu “{ten}”, bản {ban}, {} mã.", k.kq.so_ma), mau.to_string()))
}

pub async fn xoa(pool: &PgPool, me: &AuthUser, id: &str) -> Result<KetQua, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(KetQua::loi("Không tìm thấy mẫu này.")) };
    let ten: Option<String> = sqlx::query_scalar(
        "WITH m AS (UPDATE qr_mau SET da_xoa = true, ban = ban + 1, nguoi = $2, luc = now() WHERE id = $1 AND NOT da_xoa RETURNING id, ban, ten, cau_hinh) \
         INSERT INTO qr_ban (mau_id, ban, ten, cau_hinh, viec, nguoi) SELECT id, ban, ten, cau_hinh, 'xoa', $2 FROM m RETURNING ten",
    )
    .bind(id)
    .bind(&me.username)
    .fetch_optional(pool)
    .await?;
    Ok(ten.map_or_else(|| KetQua::loi("Mẫu này đã xóa trước đó."), |t| KetQua::xong(format!("Đã xóa mẫu “{t}”. Mở lại được trong Lịch sử mã đã tạo."), "")))
}

/// Đọc lại nguồn, cập nhật danh sách mã. Kiểm không đạt thì giữ danh sách cũ.
pub async fn doc_lai(pool: &PgPool, me: &AuthUser, quyen: &[String], id: &str, dia_chi: &str) -> Result<KetQua, sqlx::Error> {
    let Some(m) = mot(pool, id, None).await?.filter(|m| !m.da_xoa) else { return Ok(KetQua::loi("Không tìm thấy mẫu này.")) };
    let k = kiem_mau(pool, me, quyen, &m.id, &m.ten, &m.cau_hinh, dia_chi).await?;
    if !k.kq.dat {
        let sai: Vec<String> = k.kq.muc.iter().filter(|m| !m.ok).map(|m| format!("{}: {}", m.ten, m.chi_tiet)).collect();
        return Ok(KetQua::loi(format!("Giữ danh sách cũ. {}", sai.join(" "))));
    }
    let mau = Uuid::parse_str(&m.id).unwrap_or_default();
    let mut tx = pool.begin().await?;
    let cu: Vec<String> = sqlx::query_scalar("SELECT ma FROM qr_ma WHERE mau_id = $1").bind(mau).fetch_all(&mut *tx).await?;
    ghi_ma(&mut tx, mau, &k.ma).await?;
    tx.commit().await?;
    let (cu, moi): (HashSet<&str>, HashSet<&str>) = (cu.iter().map(String::as_str).collect(), k.ma.dong.iter().map(|d| d.ma.as_str()).collect());
    Ok(KetQua::xong(format!("Đã đọc lại: {} mã, thêm {}, bớt {}.", moi.len(), moi.difference(&cu).count(), cu.difference(&moi).count()), ""))
}

type HangMau = (Uuid, String, Json<CauHinh>, i32, String, String, i64);

fn dong_mau((id, ten, c, ban, nguoi, luc, so_ma): HangMau) -> MauDong {
    MauDong { id: id.to_string(), ten, nguon: c.0.nguon.ten, loai: c.0.nguon.loai.ten().into(), so_ma, form: c.0.form.iter().map(|f| ten_form(f).to_string()).collect(), ban, nguoi, luc }
}

pub async fn cac_mau(pool: &PgPool) -> Result<Vec<MauDong>, sqlx::Error> {
    let r: Vec<HangMau> = sqlx::query_as(&format!("SELECT m.id, m.ten, m.cau_hinh, m.ban, m.nguoi, {GIO}, (SELECT count(*) FROM qr_ma x WHERE x.mau_id = m.id) FROM qr_mau m WHERE NOT m.da_xoa ORDER BY lower(m.ten)")).fetch_all(pool).await?;
    Ok(r.into_iter().map(dong_mau).collect())
}

/// Cài đặt hiện tại của mẫu, hoặc của một bản cũ.
pub async fn mot(pool: &PgPool, id: &str, ban: Option<i32>) -> Result<Option<MauChiTiet>, sqlx::Error> {
    let Ok(ma) = Uuid::parse_str(id) else { return Ok(None) };
    let r: Option<(String, i32, Json<CauHinh>, bool)> =
        sqlx::query_as("SELECT b.ten, b.ban, b.cau_hinh, m.da_xoa FROM qr_mau m JOIN qr_ban b ON b.mau_id = m.id AND b.ban = coalesce($2, m.ban) WHERE m.id = $1").bind(ma).bind(ban).fetch_optional(pool).await?;
    Ok(r.map(|(ten, ban, c, da_xoa)| MauChiTiet { id: id.into(), ten, ban, cau_hinh: c.0, da_xoa }))
}

/// Điều kiện lọc; `bo` = bỏ qua cột lọc này (để tính các giá trị còn chọn được của chính nó).
fn loc(q: &mut QueryBuilder<Postgres>, id: Uuid, l: &LocMa, bo: usize) {
    q.push(" WHERE x.mau_id = ").push_bind(id);
    for (i, v) in l.cot.iter().enumerate().filter(|(i, v)| *i != bo && !v.is_empty()) {
        q.push(format!(" AND x.loc[{}] = ", i + 1)).push_bind(v.clone());
    }
    for tu in l.tim.split_whitespace().take(8) {
        q.push(" AND strpos(lower(x.ma || ' ' || x.ten), lower(").push_bind(tu.to_string()).push(")) > 0");
    }
}

pub async fn trang_ma(pool: &PgPool, l: &LocMa) -> Result<Option<TrangMa>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(&l.mau) else { return Ok(None) };
    let r: Option<(Vec<String>, String)> = sqlx::query_as("SELECT cot_loc, to_char(doc_luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI') FROM qr_mau WHERE id = $1 AND NOT da_xoa").bind(id).fetch_optional(pool).await?;
    let Some((ten_cot, doc_luc)) = r else { return Ok(None) };
    let mau: HangMau = sqlx::query_as(&format!("SELECT m.id, m.ten, m.cau_hinh, m.ban, m.nguoi, {GIO}, (SELECT count(*) FROM qr_ma x WHERE x.mau_id = m.id) FROM qr_mau m WHERE m.id = $1")).bind(id).fetch_one(pool).await?;
    let mut cot_loc = Vec::new();
    for (i, ten) in ten_cot.into_iter().enumerate() {
        let mut q = QueryBuilder::new(format!("SELECT DISTINCT x.loc[{}] AS v FROM qr_ma x", i + 1));
        loc(&mut q, id, l, i);
        q.push(format!(" AND x.loc[{}] <> '' ORDER BY v LIMIT 100", i + 1));
        cot_loc.push(CotLoc { ten, gia_tri: q.build_query_scalar().fetch_all(pool).await? });
    }
    let mut q = QueryBuilder::new("SELECT count(*) FROM qr_ma x");
    loc(&mut q, id, l, 9);
    let tong: i64 = q.build_query_scalar().fetch_one(pool).await?;
    let mut q = QueryBuilder::new("SELECT x.ma, x.ten, x.loc[1], x.loc[2], x.loc[3] FROM qr_ma x");
    loc(&mut q, id, l, 9);
    q.push(" ORDER BY x.stt LIMIT ").push_bind(MOI_TRANG as i64).push(" OFFSET ").push_bind((l.trang.max(1) - 1).saturating_mul(MOI_TRANG as i64));
    let r: Vec<(String, String, String, String, String)> = q.build_query_as().fetch_all(pool).await?;
    Ok(Some(TrangMa { mau: dong_mau(mau), loc: cot_loc, tong, doc_luc, dong: r.into_iter().map(|(ma, ten, a, b, c)| DongMa { ma, ten, cot: [a, b, c] }).collect() }))
}

/// Mọi mã theo bộ lọc, để chọn hết; tối đa số mã của một lần in, tải.
pub async fn het_ma(pool: &PgPool, l: &LocMa) -> Result<Vec<String>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(&l.mau) else { return Ok(Vec::new()) };
    let mut q = QueryBuilder::new("SELECT x.ma FROM qr_ma x");
    loc(&mut q, id, l, 9);
    q.push(" ORDER BY x.stt LIMIT ").push_bind(IN_TOI_DA as i64);
    q.build_query_scalar().fetch_all(pool).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn lay_ma_gop_dong_trung_va_chi_ra_ma_nhieu_ten() {
        let dau = r(&["ID", "Tên", "Khu", "Ghi chú"]);
        let d = [r(&["A1", "Quạt", "Bếp", "x"]), r(&["A1", "Quạt", "Bếp", ""]), r(&["A2", "Bơm", "Kho", ""]), r(&["", "Không mã", "Kho", ""]), r(&["A3", "Đèn", "Kho", ""]), r(&["A2", "Loa", "Kho", ""]), r(&["", "", "", ""])];
        let m = lay_ma(&dau, &d, 0, 1);
        assert_eq!((m.dong.len(), m.gop, m.trong, m.lech), (3, 2, 1, r(&["A2"])));
        assert_eq!(m.cot_loc, ["Khu"], "cột có từ 2 giá trị lặp lại mới làm bộ lọc");
        assert_eq!(m.dong[1].cot[0], "Kho");
    }

    #[test]
    fn ma_ngan_khong_co_chu_de_nham() {
        for _ in 0..200 {
            let m = ma_ngan();
            assert!(m.len() == 6 && !m.contains(['0', 'O', '1', 'I']), "{m}");
        }
    }
}
