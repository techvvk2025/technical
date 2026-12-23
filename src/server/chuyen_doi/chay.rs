//! "Đồng ý mẫu và chạy" và "Trả lại như cũ". Ghi nhật ký TRƯỚC, ghi nguồn SAU: app tắt giữa chừng thì lịch sử vẫn còn
//! từng ô định ghi, với kết quả "Chưa ghi".

use std::collections::{BTreeMap, HashMap};

use sqlx::types::{Json, Uuid};
use sqlx::{PgConnection, PgPool};
use tokio::sync::Mutex;

use super::ghi::{self, Ra, Viec, XONG};
use super::nguon::{self, bang_id, khong_ghi, CotBang};
use super::phien::{self, tinh_nang};
use super::tinh::{self, Doi, Nguon};
use crate::server::auth::users::AuthUser;
use crate::tool::kieu::{CauHinh, CAN_DIEN, Dich, KetQua, Loai};

/// Mỗi lúc chỉ một lần ghi: hai người cùng ghi một Sheet thì người sau đọc được nội dung người trước vừa ghi.
static MOT_LAN: Mutex<()> = Mutex::const_new(());
pub const TRONG_FILE: &str = "Trong file";
/// Nội dung nguồn của các lần đã chạy giữ bấy nhiêu ngày để tải file; nhật ký từng ô thì giữ mãi.
const GIU_FILE_NGAY: i32 = 90;

fn ten_nguoi(me: &AuthUser) -> &str {
    if me.full_name.trim().is_empty() { &me.username } else { &me.full_name }
}

async fn cat_doi(c: &mut PgConnection, lan: Uuid, ten: &HashMap<Uuid, String>, doi: &[Doi], ket_qua: impl Fn(&Doi) -> &'static str) -> Result<(), sqlx::Error> {
    for (k, lo) in doi.chunks(2_000).enumerate() {
        let mut q = sqlx::QueryBuilder::new("INSERT INTO cd_doi (lan_id, stt, nguon_id, bang, dong, cot, ten_dong, ten_cot, truoc, sau, ca_dong, khoa, do_dau, ket_qua) ");
        q.push_values(lo.iter().enumerate(), |mut b, (i, d)| {
            b.push_bind(lan)
                .push_bind((k * 2_000 + i) as i32)
                .push_bind(d.nguon)
                .push_bind(ten.get(&d.nguon).cloned().unwrap_or_default())
                .push_bind(d.dong as i32)
                .push_bind(d.cot.map(|c| c as i32))
                .push_bind(&d.ten_dong)
                .push_bind(&d.ten_cot)
                .push_bind(&d.truoc)
                .push_bind(&d.sau)
                .push_bind(d.cot.is_none().then_some(Json(&d.ca_dong)))
                .push_bind(Json(&d.khoa))
                .push_bind(&d.do_dau)
                .push_bind(ket_qua(d));
        });
        q.build().execute(&mut *c).await?;
    }
    Ok(())
}

/// Lựa chọn đã dùng, ghi thành câu để xem lại trong lịch sử.
fn cach_da_chon(ds: &[Nguon], ch: &CauHinh) -> Vec<String> {
    let Some(chinh) = ds.iter().find(|n| n.id.to_string() == ch.chinh) else { return vec![] };
    let mut ra = vec![format!("Bảng cần điền kết quả: {} ({})", chinh.ten, chinh.loai.ten())];
    for p in ds.iter().filter(|n| n.id != chinh.id) {
        let Some(c) = ch.phu.get(&p.id.to_string()) else { continue };
        ra.push(format!("Bảng dữ liệu: {} ({}) · Sửa theo kết quả: {}", p.ten, p.loai.ten(), if c.sua_theo { "Có" } else { "Không" }));
        for x in c.cap.iter().flatten() {
            ra.push(format!("{} ↔ {}: {}, {}", chinh.ten_cot(x.chinh), p.ten_cot(x.phu), if x.nhan_dang { "nhận dạng" } else { "chỉ báo lệch" }, x.cach.ten()));
        }
        for (d, q) in &c.quyet {
            let ten = |n: &Nguon, d: usize| n.luoi.get(d).map(|r| r.iter().filter(|c| !c.is_empty()).take(3).cloned().collect::<Vec<_>>().join(" · ")).unwrap_or_default();
            ra.push(match q {
                crate::tool::kieu::Quyet::Cung(n) => format!("Cùng món: {} = {}", ten(chinh, *n), ten(p, *d)),
                crate::tool::kieu::Quyet::Khac => format!("Khác món: {}", ten(p, *d)),
            });
        }
    }
    ra
}

/// Ghi các việc của một nguồn, trả kết quả từng việc.
async fn ghi_nguon(pool: &PgPool, n: &Nguon, viec: &[Viec], xoa: bool) -> Ra {
    let het = |m: &str| viec.iter().map(|v| (v.stt, m.to_string(), v.d.dong)).collect::<Ra>();
    match (n.loai, bang_id(n)) {
        (Loai::Sheet, _) => match ghi::mo_sheet(&n.dia_chi).await {
            Ok(b) => ghi::sheet(&b, &n.dia_chi, n.tieu_de, viec, xoa).await,
            Err(m) => het(&m),
        },
        (Loai::Db, Some(id)) => {
            let stt: Vec<i32> = serde_json::from_value(n.dia_chi["stt"].clone()).unwrap_or_default();
            ghi::bang(pool, id, &stt, viec, xoa).await.unwrap_or_else(|e| het(&nguon::loi_db(e)))
        }
        (Loai::Excel, _) => het(TRONG_FILE),
        (Loai::Db, None) => het("Bảng này của app, tool chỉ đọc."),
    }
}

/// Ghi lần lượt từng nguồn (bảng cần điền kết quả trước) rồi chốt số liệu của lần chạy. `bo` = việc không ghi ra nguồn.
async fn ghi_het(pool: &PgPool, lan: Uuid, ds: &[Nguon], chinh: Uuid, doi: Vec<Doi>, bo: impl Fn(&Doi) -> bool, xoa: bool) -> Result<i64, sqlx::Error> {
    let mut theo: BTreeMap<(bool, Uuid), Vec<Viec>> = BTreeMap::new();
    for (i, d) in doi.into_iter().enumerate().filter(|(_, d)| !bo(d)) {
        theo.entry((d.nguon != chinh, d.nguon)).or_default().push(Viec { stt: i as i32, d });
    }
    for ((_, id), viec) in theo {
        let ra = match ds.iter().find(|n| n.id == id) {
            Some(n) => ghi_nguon(pool, n, &viec, xoa).await,
            None => viec.iter().map(|v| (v.stt, "Không còn thông tin của bảng này.".to_string(), v.d.dong)).collect(),
        };
        let (mut stt, mut kq, mut dong) = (vec![], vec![], vec![]);
        for (s, k, d) in ra {
            stt.push(s);
            kq.push(k);
            dong.push(d as i32);
        }
        sqlx::query("UPDATE cd_doi c SET ket_qua = x.kq, dong = x.dong FROM unnest($2::int[], $3::text[], $4::int[]) x(stt, kq, dong) WHERE c.lan_id = $1 AND c.stt = x.stt")
            .bind(lan)
            .bind(stt)
            .bind(kq)
            .bind(dong)
            .execute(pool)
            .await?;
    }
    chot(pool, lan, chinh).await
}

async fn chot(pool: &PgPool, lan: Uuid, chinh: Uuid) -> Result<i64, sqlx::Error> {
    let duoc = format!("ket_qua IN ('{XONG}', '{TRONG_FILE}')");
    let chua: i32 = sqlx::query_scalar(&format!(
        "UPDATE cd_lan SET xong = true, them = d.them, sua_chinh = d.c, sua_phu = d.p, chua_duoc = d.x \
         FROM (SELECT count(*) FILTER (WHERE cot IS NULL AND {duoc})::int AS them, count(*) FILTER (WHERE cot IS NOT NULL AND nguon_id = $2 AND {duoc})::int AS c, \
                      count(*) FILTER (WHERE cot IS NOT NULL AND nguon_id <> $2 AND {duoc})::int AS p, count(*) FILTER (WHERE NOT {duoc})::int AS x \
               FROM cd_doi WHERE lan_id = $1) d WHERE id = $1 RETURNING chua_duoc"
    ))
    .bind(lan)
    .bind(chinh)
    .fetch_one(pool)
    .await?;
    Ok(chua as i64)
}

pub async fn chay(pool: &PgPool, me: &AuthUser, phien: &str, phien_ban: i32, duoc_ghi: bool) -> Result<KetQua, sqlx::Error> {
    let _g = MOT_LAN.lock().await;
    let cho = nguon::cho_ghi(pool).await?;
    let mut tx = pool.begin().await?;
    let Some(mut m) = phien::mo(&mut tx, me.id, phien).await? else { return Ok(KetQua::loi("Bản nháp này đã chạy hoặc không còn. Tải lại trang.")) };
    if m.phien_ban != phien_ban {
        return Ok(KetQua::loi("Nội dung vừa thay đổi. Xem lại mẫu rồi bấm chạy."));
    }
    let dich = m.ch.dich;
    if dich != Dich::File && !duoc_ghi {
        return Ok(KetQua::loi("Tài khoản này chưa có quyền ghi. Chọn Chỉ xuất file, hoặc nhờ Admin cấp quyền."));
    }
    let (ds, ch, ke) = tinh_nang(move || {
        tinh::mo_rong(&mut m.nguon, &mut m.ch);
        let k = tinh::ke_hoach(&m.nguon, &m.ch);
        (m.nguon, m.ch, k)
    })
    .await?;
    if let Some(t) = ke.chua_so.first() {
        return Ok(KetQua::loi(format!("{t}: chưa khớp đủ cột.")));
    }
    let chan = tinh::chan(&ds, &ch, &ke, |n| khong_ghi(n, &cho));
    if !chan.is_empty() {
        return Ok(KetQua::loi(chan));
    }
    let Some(chinh) = ds.iter().find(|n| n.id.to_string() == ch.chinh) else { return Ok(KetQua::loi("Chưa chọn bảng cần điền kết quả.")) };
    let ten_moi = ch.ten_bang_moi.trim().to_string();
    if dich == Dich::BangMoi && sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM cd_bang WHERE lower(ten) = lower($1))").bind(&ten_moi).fetch_one(&mut *tx).await? {
        return Ok(KetQua::loi("Đã có bảng tên này. Đặt tên khác."));
    }

    let mut ten: Vec<String> = ds.iter().filter(|n| n.id == chinh.id || ch.phu.contains_key(&n.id.to_string())).map(|n| if n.id == chinh.id { format!("{}{CAN_DIEN}", n.ten) } else { n.ten.clone() }).collect();
    ten.sort_by_key(|t| !t.ends_with(CAN_DIEN));
    if dich == Dich::BangMoi {
        ten.insert(0, ten_moi.clone());
    }
    let viec = match dich {
        Dich::BangChinh => "dien",
        Dich::BangMoi => "bang_moi",
        Dich::File => "file",
    };
    let lan: Uuid = sqlx::query_scalar("INSERT INTO cd_lan (phien_id, nguoi_id, nguoi, viec, bang, cach) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id")
        .bind(m.id)
        .bind(me.id)
        .bind(ten_nguoi(me))
        .bind(viec)
        .bind(&ten)
        .bind(Json(cach_da_chon(&ds, &ch)))
        .fetch_one(&mut *tx)
        .await?;
    let ten_nguon: HashMap<Uuid, String> = ds.iter().map(|n| (n.id, n.ten.clone())).collect();
    // Thay đổi của bảng cần điền kết quả nằm sẵn trong bảng mới, còn bảng cần điền kết quả giữ nguyên
    let chinh_id = chinh.id;
    let o_file = move |d: &Doi| dich == Dich::File || (dich == Dich::BangMoi && d.nguon == chinh_id);
    cat_doi(&mut tx, lan, &ten_nguon, &ke.doi, |d| if o_file(d) { TRONG_FILE } else { "Chưa ghi" }).await?;
    sqlx::query("UPDATE cd_phien SET trang_thai = 'da_chay' WHERE id = $1").bind(m.id).execute(&mut *tx).await?;
    let mut so_dong = 0;
    if dich == Dich::BangMoi {
        let cot: Vec<_> = ch.cot_moi.clone().unwrap_or_else(|| tinh::cot_moi(chinh)).into_iter().filter(|c| c.tao).collect();
        let bang = tinh::sau_khi_doi(chinh, ke.doi.iter());
        let khai: Vec<CotBang> = cot.iter().map(|c| CotBang { ten: c.ten.trim().to_string(), la_so: c.la_so }).collect();
        // Bảng do Admin tạo thì ghi được ngay; người khác tạo thì chờ Admin cho phép
        let id: Uuid = sqlx::query_scalar("INSERT INTO cd_bang (ten, cot, cho_ghi, nguoi_id) VALUES ($1, $2, $3, $4) RETURNING id").bind(&ten_moi).bind(Json(khai)).bind(me.role.is_admin()).bind(me.id).fetch_one(&mut *tx).await?;
        so_dong = bang.len() - 1;
        for (k, lo) in bang[1..].chunks(5_000).enumerate() {
            let o: Vec<Json<Vec<&str>>> = lo.iter().map(|r| Json(cot.iter().map(|c| r[c.cot].as_str()).collect())).collect();
            sqlx::query("INSERT INTO cd_bang_dong (bang_id, stt, o) SELECT $1, $2 + n::int, o FROM unnest($3::jsonb[]) WITH ORDINALITY x(o, n)").bind(id).bind((k * 5_000) as i32).bind(o).execute(&mut *tx).await?;
        }
    }
    sqlx::query("UPDATE cd_nguon n SET luoi = '[]' FROM cd_phien p WHERE p.id = n.phien_id AND p.trang_thai = 'da_chay' AND n.doc_luc < now() - make_interval(days => $1) AND n.luoi <> '[]'").bind(GIU_FILE_NGAY).execute(&mut *tx).await?;
    tx.commit().await?;

    let chua = if dich == Dich::File {
        chot(pool, lan, chinh_id).await?
    } else {
        ghi_het(pool, lan, &ds, chinh_id, ke.doi, o_file, false).await?
    };
    if dich == Dich::BangMoi {
        sqlx::query("UPDATE cd_lan SET them = $2 WHERE id = $1").bind(lan).bind(so_dong as i32).execute(pool).await?;
    }
    let cau = match (dich, chua) {
        (Dich::File, _) => "Đã tạo file.".to_string(),
        (Dich::BangMoi, 0) => format!("Đã tạo bảng {ten_moi} với {so_dong} dòng."),
        (_, 0) => "Đã ghi xong.".to_string(),
        (_, n) => format!("Đã chạy, còn {n} chỗ chưa ghi được. Xem lý do trong lịch sử."),
    };
    Ok(KetQua { canh_bao: chua > 0, ..KetQua::xong(cau, lan.to_string()) })
}

/// Đưa các ô đã ghi của một lần về nội dung trước đó, dòng đã thêm thì bỏ. Ô nào đã có người sửa sau đó thì giữ nguyên.
/// Admin trả lại được mọi lần, người khác chỉ lần của mình.
pub async fn tra_lai(pool: &PgPool, me: &AuthUser, lan: &str) -> Result<KetQua, sqlx::Error> {
    let khong_co = || Ok(KetQua::loi("Không tìm thấy lần chạy này."));
    let Ok(cu) = Uuid::parse_str(lan) else { return khong_co() };
    let _g = MOT_LAN.lock().await;
    let mut tx = pool.begin().await?;
    type Hang = (Option<Uuid>, String, Vec<String>);
    let r: Option<Hang> = sqlx::query_as("SELECT phien_id, viec, bang FROM cd_lan WHERE id = $1 AND ($2 OR nguoi_id = $3) FOR UPDATE").bind(cu).bind(me.role.is_admin()).bind(me.id).fetch_optional(&mut *tx).await?;
    let Some((phien, viec, bang)) = r else { return khong_co() };
    if viec != "dien" {
        return Ok(KetQua::loi("Lần này không ghi vào bảng nào nên không có gì để trả lại."));
    }
    if sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM cd_lan WHERE tra_lai_cua = $1)").bind(cu).fetch_one(&mut *tx).await? {
        return Ok(KetQua::loi("Lần này đã trả lại rồi."));
    }
    let ds = match phien {
        Some(p) => phien::cac_nguon(&mut tx, p).await?,
        None => vec![],
    };
    type Cu = (Uuid, i32, Option<i32>, String, String, String, String, Option<Json<Vec<String>>>, Json<Vec<(usize, String)>>);
    let h: Vec<Cu> = sqlx::query_as("SELECT nguon_id, dong, cot, ten_dong, ten_cot, truoc, sau, ca_dong, khoa FROM cd_doi WHERE lan_id = $1 AND ket_qua = $2 ORDER BY stt").bind(cu).bind(XONG).fetch_all(&mut *tx).await?;
    if h.is_empty() {
        return Ok(KetQua::loi("Lần này không có ô nào đã ghi."));
    }
    // Ô nhận dạng của dòng có thể chính là ô đã đổi: lúc trả lại phải so với nội dung sau khi đổi
    let sau_doi: HashMap<(Uuid, i32, usize), String> = h.iter().filter_map(|x| Some(((x.0, x.1, x.2? as usize), x.6.clone()))).collect();
    let doi: Vec<Doi> = h
        .into_iter()
        .map(|(nguon, dong, cot, ten_dong, ten_cot, truoc, sau, ca, khoa)| Doi {
            nguon,
            dong: dong as usize,
            cot: cot.map(|c| c as usize),
            ten_dong,
            ten_cot,
            truoc: if cot.is_some() { sau } else { "Đã thêm".into() },
            sau: if cot.is_some() { truoc } else { "Bỏ dòng".into() },
            ca_dong: ca.map(|c| c.0).unwrap_or_default(),
            do_dau: "Trả lại như cũ".into(),
            khoa: khoa.0.into_iter().map(|(c, v)| (c, sau_doi.get(&(nguon, dong, c)).cloned().unwrap_or(v))).collect(),
        })
        .collect();
    let chinh: Uuid = match phien {
        Some(p) => sqlx::query_scalar::<_, Option<String>>("SELECT cau_hinh->>'chinh' FROM cd_phien WHERE id = $1").bind(p).fetch_one(&mut *tx).await?.and_then(|s| Uuid::parse_str(&s).ok()).unwrap_or_default(),
        None => Uuid::nil(),
    };
    let moi: Uuid = sqlx::query_scalar("INSERT INTO cd_lan (phien_id, nguoi_id, nguoi, viec, bang, tra_lai_cua) VALUES ($1, $2, $3, 'tra_lai', $4, $5) RETURNING id").bind(phien).bind(me.id).bind(ten_nguoi(me)).bind(bang).bind(cu).fetch_one(&mut *tx).await?;
    let ten: HashMap<Uuid, String> = ds.iter().map(|n| (n.id, n.ten.clone())).collect();
    cat_doi(&mut tx, moi, &ten, &doi, |_| "Chưa ghi").await?;
    tx.commit().await?;
    let chua = ghi_het(pool, moi, &ds, chinh, doi, |_| false, true).await?;
    Ok(KetQua { canh_bao: chua > 0, ..KetQua::xong(if chua == 0 { "Đã trả lại như cũ.".to_string() } else { format!("Đã trả lại, còn {chua} chỗ giữ nguyên. Xem lý do trong lịch sử.") }, moi.to_string()) })
}
