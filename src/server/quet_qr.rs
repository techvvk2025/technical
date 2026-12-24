//! Quét mã QR: tìm mã trong mẫu, ghi lịch sử quét, trả các form người quét được dùng.

use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::api::export::urlencode;
use crate::api::quet_qr::{Quet, FORM};
use crate::server::auth::users::AuthUser;
use crate::server::databases::{lookup::THIET_BI, routing};
use crate::server::ma_thiet_bi::BangMa;

/// `duoc` = khóa các form người này có quyền.
pub async fn quet(pool: &PgPool, me: &AuthUser, mau: &str, ma: &str, duoc: &[&str]) -> Result<Quet, sqlx::Error> {
    let loi = |s: &str| Ok(Quet { loi: s.into(), ma: ma.chars().take(100).collect(), ..Default::default() });
    let r: Option<(Uuid, String, bool, Vec<String>)> =
        sqlx::query_as("SELECT id, ten, da_xoa, ARRAY(SELECT jsonb_array_elements_text(cau_hinh->'form')) FROM qr_mau WHERE ma_ngan = $1").bind(mau).fetch_optional(pool).await?;
    let Some((id, ten_mau, da_xoa, form)) = r else { return loi("Mã QR này không thuộc app.") };
    if da_xoa {
        return loi("Mẫu của mã QR này đã bị xóa.");
    }
    // Tem in trước khi đổi ID: tìm theo mọi ID của thiết bị, đúng chữ trên tem trước
    let moi_ma = BangMa::doc(pool).await?.moi_ma(ma);
    let r = sqlx::query_as::<_, (String, String)>("SELECT ma, ten FROM qr_ma WHERE mau_id = $1 AND (ma = $2 OR upper(ma) = ANY($3)) ORDER BY ma = $2 DESC LIMIT 1");
    let Some((ma, ten)) = r.bind(id).bind(ma).bind(if moi_ma.len() > 1 { &moi_ma[..] } else { &[] }).fetch_optional(pool).await? else {
        return loi("Mã này không còn trong danh sách của mẫu.");
    };
    // Mở lại trang trong vòng 1 phút thì vẫn tính là một lần quét. Admin đang xem thử thì không ghi dưới tên người đó
    if !me.xem_thu {
        sqlx::query("INSERT INTO qr_quet (mau_id, ma, ten, nguoi_id, nguoi) SELECT $1, $2, $3, $4, $5 WHERE NOT EXISTS (SELECT 1 FROM qr_quet WHERE luc > now() - interval '1 minute' AND mau_id = $1 AND ma = $2 AND nguoi_id = $4)")
            .bind(id)
            .bind(&ma)
            .bind(&ten)
            .bind(me.id)
            .bind(&me.username)
            .execute(pool)
            .await?;
    }
    let tb: Option<(Uuid, String)> = sqlx::query_as("SELECT id, code FROM equipment WHERE deleted_at IS NULL AND upper(code) = ANY($1)").bind(if moi_ma.len() > 1 { moi_ma } else { vec![ma.to_uppercase()] }).fetch_optional(&routing::pool_or(THIET_BI, pool)).await?;
    let form = FORM
        .iter()
        .filter(|f| form.iter().any(|x| x == f.0) && duoc.contains(&f.0))
        .filter_map(|f| {
            let (tb_id, code) = tb.as_ref()?;
            let href = match f.0 {
                "bao_sua" => format!("/sua-chua?bao-hong={tb_id}"),
                _ => format!("/maintenance/history?them={}", urlencode(code)),
            };
            Some((f.1.to_string(), href))
        })
        .collect();
    let loi = if tb.is_none() { "Mã này không có trong Danh sách thiết bị nên chưa mở được form.".to_string() } else { String::new() };
    Ok(Quet { loi, mau: ten_mau, ma, ten, form })
}
