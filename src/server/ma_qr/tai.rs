//! In tem, tải PDF, tải ảnh. Mọi mã đều được đọc lại trước; còn mã nào không đúng thì không xuất.
//! Quyền `tool.qr` do lớp `guard` kiểm theo đường dẫn.

use std::collections::HashSet;
use std::io::Write;

use axum::extract::Query;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::Form;
use serde::Deserialize;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::trang::{self, kiem, Tem};
use super::ve::{noi_dung, Ma};
use crate::api::export::urlencode;
use crate::server::auth::users::AuthUser;
use crate::server::auth::{http as auth_http, session};
use crate::server::export::http::text_error;
use crate::tool::kieu_qr::*;

/// Ô của mã nhỏ hơn chừng này (mm) thì báo khó quét.
const O_NHO: f64 = 0.4;

/// Địa chỉ app mà người đang dùng mở, để ghi vào mã.
pub fn dia_chi(h: &HeaderMap) -> Option<String> {
    let lay = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(|v| v.split(',').next().unwrap_or_default().trim().to_string()).filter(|v| !v.is_empty());
    let may = lay("x-forwarded-host").or_else(|| lay("host"))?;
    if may.len() > 200 || !may.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':')) {
        return None;
    }
    let giao = lay("x-forwarded-proto").filter(|p| p == "http" || p == "https").unwrap_or_else(|| if noi_bo(&may) { "http" } else { "https" }.into());
    Some(format!("{giao}://{may}"))
}

fn noi_bo(may: &str) -> bool {
    ["localhost", "127.", "192.168.", "10."].iter().any(|d| may.starts_with(d))
}

struct Bo {
    tem: Vec<Tem>,
    hong: Vec<(String, String)>,
    o_nho: usize,
}

/// Tạo và đọc lại từng mã theo đúng cách xuất.
fn dung(dong: Vec<(String, String)>, dia_chi: &str, mau: &str, cach: Cach, c: &CaiTem) -> Bo {
    let mut b = Bo { tem: Vec::with_capacity(dong.len()), hong: Vec::new(), o_nho: 0 };
    for (ma, ten) in dong {
        let t = Ma::tao(noi_dung(dia_chi, mau, &ma)).and_then(|qr| {
            let t = Tem { ma: ma.clone(), ten, qr };
            if cach == Cach::Anh {
                t.qr.doc_lai_anh()?;
            } else if kiem(&t, c)? < O_NHO {
                b.o_nho += 1;
            }
            Ok(t)
        });
        match t {
            Ok(t) => b.tem.push(t),
            Err(e) => b.hong.push((ma, e)),
        }
    }
    b
}

/// (id, mã ngắn, các dòng (mã, tên) theo thứ tự trong nguồn) của những mã được chọn.
async fn chon(pool: &PgPool, mau: &str, ma: &[String]) -> Result<Option<(Uuid, String, Vec<(String, String)>)>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(mau) else { return Ok(None) };
    let Some(ngan) = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau WHERE id = $1 AND NOT da_xoa").bind(id).fetch_optional(pool).await? else { return Ok(None) };
    let dong = sqlx::query_as("SELECT ma, ten FROM qr_ma WHERE mau_id = $1 AND ma = ANY($2) ORDER BY stt").bind(id).bind(ma).fetch_all(pool).await?;
    Ok(Some((id, ngan, dong)))
}

struct San {
    id: Uuid,
    bo: Bo,
    /// Số mã được chọn nhưng không còn trong danh sách
    mat: usize,
}

/// `Err(Ok(..))` = câu báo cho người dùng.
async fn san_sang(pool: &PgPool, y: &YeuCauIn, dia_chi: &str) -> Result<San, Result<String, sqlx::Error>> {
    let ma: HashSet<&String> = y.ma.iter().collect();
    let cau = |s: &str| Err(Ok(s.to_string()));
    if ma.is_empty() {
        return cau("Chưa chọn mã nào.");
    }
    if ma.len() > IN_TOI_DA {
        return Err(Ok(format!("Mỗi lần tối đa {IN_TOI_DA} mã, đang chọn {}.", ma.len())));
    }
    if let Some(e) = y.tem.loi().filter(|_| y.cach != Cach::Anh) {
        return Err(Ok(e));
    }
    let Some((id, ngan, dong)) = chon(pool, &y.mau, &y.ma).await.map_err(Err)? else { return cau("Không tìm thấy mẫu này.") };
    if dong.is_empty() {
        return cau("Các mã này không còn trong danh sách của mẫu.");
    }
    let mat = ma.len() - dong.len();
    let (c, cach, dc) = (y.tem.clone(), y.cach, dia_chi.to_string());
    let bo = tokio::task::spawn_blocking(move || dung(dong, &dc, &ngan, cach, &c)).await.map_err(|_| Ok("Không tạo được mã. Thử lại.".to_string()))?;
    Ok(San { id, bo, mat })
}

/// Kiểm tra đọc lại và trang xem trước. Chưa xuất gì.
pub async fn xem(pool: &PgPool, y: &YeuCauIn, dia_chi: &str) -> Result<XemIn, sqlx::Error> {
    let mut x = XemIn { dia_chi: dia_chi.into(), ..Default::default() };
    let s = match san_sang(pool, y, dia_chi).await {
        Ok(s) => s,
        Err(Ok(m)) => return Ok(XemIn { chan: m, ..x }),
        Err(Err(e)) => return Err(e),
    };
    if s.mat > 0 {
        x.canh_bao.push(format!("{} mã đã chọn không còn trong danh sách, bỏ qua.", s.mat));
    }
    if s.bo.o_nho > 0 {
        x.canh_bao.push(format!("{} mã có ô nhỏ hơn 0,4 mm, điện thoại có thể khó quét. Tăng cỡ tem.", s.bo.o_nho));
    }
    if noi_bo(dia_chi.rsplit("//").next().unwrap_or_default()) {
        x.canh_bao.push("App đang mở bằng địa chỉ nội bộ: mã in ra chỉ quét được trong mạng này.".into());
    }
    x.dat = s.bo.tem.len();
    x.hong = s.bo.hong;
    if y.cach == Cach::Anh {
        x.trang = s.bo.tem.first().map(|t| t.qr.svg()).unwrap_or_default();
    } else {
        x.so_trang = x.dat.div_ceil(y.tem.moi_trang());
        match trang::xem_truoc(&s.bo.tem, &y.tem) {
            Ok(t) => x.trang = t,
            Err(e) => x.chan = e,
        }
    }
    Ok(x)
}

async fn nguoi(headers: &HeaderMap) -> Option<AuthUser> {
    let t = auth_http::session_token(headers)?;
    session::lookup(crate::server::db::pool(), &t).await.ok().flatten().filter(|u| !u.must_change_password)
}

async fn ghi_lan(pool: &PgPool, me: &AuthUser, id: Uuid, cach: Cach, ma: Vec<String>, cai_dat: String) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO qr_in (mau_id, viec, ma, cai_dat, nguoi) VALUES ($1, $2, $3, $4, $5)").bind(id).bind(cach.khoa()).bind(ma).bind(cai_dat).bind(&me.username).execute(pool).await.map(|_| ())
}

/// Tên file chỉ còn chữ, số, `-`, `_`, `.`; ký tự khác thành `-`.
fn ten_file(ma: &str) -> String {
    let s: String = ma.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' }).collect();
    let s = s.trim_matches('.').to_string();
    if s.is_empty() { "ma".into() } else { s }
}

/// ZIP không nén thêm (PNG đã nén sẵn).
fn nen(tem: &[Tem]) -> Result<Vec<u8>, String> {
    let loi = |_| "Không tạo được file ZIP.".to_string();
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let kieu = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut co = HashSet::new();
    for t in tem {
        // Hai mã khác nhau có thể ra cùng tên file
        let goc = ten_file(&t.ma);
        let mut ten = goc.clone();
        let mut i = 2;
        while !co.insert(ten.to_lowercase()) {
            ten = format!("{goc}-{i}");
            i += 1;
        }
        for (duoi, noi) in [("png", t.qr.png()?), ("svg", t.qr.svg().into_bytes())] {
            z.start_file(format!("{}/{ten}.{duoi}", duoi.to_uppercase()), kieu).map_err(loi)?;
            z.write_all(&noi).map_err(|_| "Không tạo được file ZIP.".to_string())?;
        }
    }
    Ok(z.finish().map_err(loi)?.into_inner())
}

fn tra_file(kieu: &'static str, ten: &str, noi: Vec<u8>) -> Response {
    let thuong: String = ten.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '_' }).collect();
    ([(header::CONTENT_TYPE, kieu.to_string()), (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{thuong}\"; filename*=UTF-8''{}", urlencode(ten)))], noi).into_response()
}

fn loi_db(e: sqlx::Error) -> Response {
    tracing::error!("mã QR: {e}");
    text_error(StatusCode::INTERNAL_SERVER_ERROR, "Không đọc được dữ liệu. Thử lại sau.")
}

#[derive(Deserialize)]
pub struct AnhQuery {
    mau: String,
    ma: String,
    loai: String,
}

/// `GET /tool/ma-qr/anh?mau=&ma=&loai=png|svg`: ảnh của một mã.
pub async fn anh(Query(q): Query<AnhQuery>, headers: HeaderMap) -> Response {
    let pool = crate::server::db::pool();
    let Some(me) = nguoi(&headers).await else { return text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập.") };
    let Some(dc) = dia_chi(&headers) else { return text_error(StatusCode::BAD_REQUEST, "Yêu cầu không hợp lệ.") };
    let y = YeuCauIn { mau: q.mau, ma: vec![q.ma], cach: Cach::Anh, ..Default::default() };
    let s = match san_sang(pool, &y, &dc).await {
        Ok(s) => s,
        Err(Ok(m)) => return text_error(StatusCode::BAD_REQUEST, &m),
        Err(Err(e)) => return loi_db(e),
    };
    let Some(t) = s.bo.tem.first() else { return text_error(StatusCode::UNPROCESSABLE_ENTITY, "Mã này đọc lại không đúng nên không tải được.") };
    let (kieu, noi) = match q.loai.as_str() {
        "svg" => ("image/svg+xml", Ok(t.qr.svg().into_bytes())),
        "png" => ("image/png", t.qr.png()),
        _ => return text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ."),
    };
    let noi = match noi {
        Ok(n) => n,
        Err(m) => return text_error(StatusCode::INTERNAL_SERVER_ERROR, &m),
    };
    if let Err(e) = ghi_lan(pool, &me, s.id, Cach::Anh, vec![t.ma.clone()], q.loai.to_uppercase()).await {
        return loi_db(e);
    }
    tra_file(kieu, &format!("{}.{}", ten_file(&t.ma), q.loai), noi)
}

#[derive(Deserialize)]
pub struct TaiForm {
    /// `YeuCauIn` dạng JSON
    yeu_cau: String,
    #[serde(default)]
    dong_y: String,
}

/// `POST /tool/ma-qr/tai`: in, tải PDF hoặc ZIP. Phải đồng ý mẫu; mọi mã đọc lại đúng mới xuất.
pub async fn tai(headers: HeaderMap, Form(f): Form<TaiForm>) -> Response {
    let pool = crate::server::db::pool();
    let Some(me) = nguoi(&headers).await else { return text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập.") };
    let (Some(dc), Ok(y)) = (dia_chi(&headers), serde_json::from_str::<YeuCauIn>(&f.yeu_cau)) else { return text_error(StatusCode::BAD_REQUEST, "Yêu cầu không hợp lệ.") };
    if f.dong_y != "1" {
        return text_error(StatusCode::BAD_REQUEST, "Cần xem và đồng ý mẫu trước.");
    }
    let s = match san_sang(pool, &y, &dc).await {
        Ok(s) => s,
        Err(Ok(m)) => return text_error(StatusCode::BAD_REQUEST, &m),
        Err(Err(e)) => return loi_db(e),
    };
    if let Some((ma, vi)) = s.bo.hong.first() {
        return text_error(StatusCode::UNPROCESSABLE_ENTITY, &format!("Chưa xuất: {} mã đọc lại không đúng, ví dụ {ma}: {vi}", s.bo.hong.len()));
    }
    let ma: Vec<String> = s.bo.tem.iter().map(|t| t.ma.clone()).collect();
    let c = y.tem.clone();
    let cai_dat = match y.cach {
        Cach::Anh => "PNG + SVG".to_string(),
        _ => format!("Tem {} × {} mm, {}, {} × {} tem mỗi trang", c.rong, c.cao, KHO.iter().find(|k| k.0 == c.kho).map_or("", |k| k.1), c.cot, c.hang),
    };
    let ngay = match crate::server::auto_plan::today(pool).await {
        Ok(n) => n.format("%Y-%m-%d").to_string(),
        Err(e) => return loi_db(e),
    };
    let tem = s.bo.tem;
    let cach = y.cach;
    let kq = tokio::task::spawn_blocking(move || match cach {
        Cach::In => trang::trang_in(&tem, &c).map(String::into_bytes),
        Cach::Pdf => trang::pdf(&tem, &c),
        Cach::Anh => nen(&tem),
    })
    .await;
    let noi = match kq {
        Ok(Ok(n)) => n,
        Ok(Err(m)) => return text_error(StatusCode::INTERNAL_SERVER_ERROR, &m),
        Err(_) => return text_error(StatusCode::INTERNAL_SERVER_ERROR, "Không tạo được file. Thử lại."),
    };
    if let Err(e) = ghi_lan(pool, &me, s.id, cach, ma, cai_dat).await {
        return loi_db(e);
    }
    match cach {
        Cach::In => Html(noi).into_response(),
        Cach::Pdf => tra_file("application/pdf", &format!("tem-qr-{ngay}.pdf"), noi),
        Cach::Anh => tra_file("application/zip", &format!("ma-qr-{ngay}.zip"), noi),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(v: &[(&'static str, &str)]) -> HeaderMap {
        v.iter().map(|(k, v)| (axum::http::HeaderName::from_static(k), v.parse().unwrap())).collect()
    }

    #[test]
    fn dia_chi_lay_tu_yeu_cau() {
        assert_eq!(dia_chi(&h(&[("host", "app.example.com")])).unwrap(), "https://app.example.com");
        assert_eq!(dia_chi(&h(&[("host", "127.0.0.1:3000")])).unwrap(), "http://127.0.0.1:3000");
        assert_eq!(dia_chi(&h(&[("host", "x"), ("x-forwarded-host", "app.example.com"), ("x-forwarded-proto", "https")])).unwrap(), "https://app.example.com");
        assert_eq!(dia_chi(&h(&[("host", "a.com/b?")])), None);
        assert_eq!(dia_chi(&h(&[])), None);
    }

    #[test]
    fn zip_du_file_va_khong_trung_ten() {
        let dong = ["A/1", "A 1", "Bơm"].map(|m| (m.to_string(), String::new())).to_vec();
        let b = dung(dong, "https://app.example.com", "K7M2QX", Cach::Anh, &CaiTem::default());
        assert!(b.hong.is_empty());
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(nen(&b.tem).unwrap())).unwrap();
        let ten: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().unwrap().to_string()).collect();
        assert_eq!(ten, ["PNG/A-1.png", "SVG/A-1.svg", "PNG/A-1-2.png", "SVG/A-1-2.svg", "PNG/Bơm.png", "SVG/Bơm.svg"]);
    }

    /// Tem từ 20 mm phải đọc lại được ở mọi cỡ (từng có lỗi: 30 mm bị báo hỏng oan).
    #[test]
    fn co_tem_nao_tu_20_mm_cung_doc_lai_duoc() {
        for mm in 20..=60 {
            let b = dung(vec![("TB-001".into(), "Quạt".into())], "https://app.example.com", "K7M2QX", Cach::In, &CaiTem { rong: mm as f64, cao: mm as f64, ..Default::default() });
            assert!(b.hong.is_empty(), "{mm} mm: {:?}", b.hong);
        }
    }

    #[test]
    fn tem_nho_thi_bao_kho_quet() {
        let b = dung(vec![("A1".into(), "Quạt".into())], "https://app.example.com", "K7M2QX", Cach::In, &CaiTem { rong: 20.0, cao: 20.0, ..Default::default() });
        assert_eq!((b.tem.len(), b.o_nho), (1, 1));
    }
}
