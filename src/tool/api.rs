//! Hàm máy chủ của Tool hỗ trợ (`/api/tool/…`). Công tắc và quyền ở `apps.rs` (`tool.dlc`, `tool.dlc_sync`) do lớp `guard` chặn.

use leptos::prelude::*;

use crate::api::du_lieu_chung::{DanhSach, LocLan, LocSoSanh, MucLichSu, SoSanh, ThayDoi, TrangLan};
use crate::api::sheet_sync::SyncPreview;

#[cfg(feature = "ssr")]
use crate::server::{db::pool, du_lieu_chung as dlc};

#[cfg(feature = "ssr")]
fn loi_db(e: sqlx::Error) -> ServerFnError {
    leptos::logging::error!("tool hỗ trợ: {e}");
    ServerFnError::new("Không đọc được dữ liệu. Thử lại sau.")
}

/// Các danh sách dùng chung và nguồn của từng danh sách.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_danh_sach() -> Result<Vec<DanhSach>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::danh_sach::tat_ca(pool()).await.map_err(loi_db)
}

/// So hai nguồn của một danh sách. `None` = không có danh sách hoặc nguồn này.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_so_sanh(loc: LocSoSanh) -> Result<Option<SoSanh>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::so_sanh::trang(pool(), &loc, crate::api::du_lieu_chung::MOI_TRANG).await.map_err(loi_db)
}

/// Các lần có thay đổi, mới nhất trước.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_lich_su(loc: LocLan) -> Result<TrangLan, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::lich_su::cac_lan(pool(), &loc).await.map_err(loi_db)
}

/// Các mục đổi trong một lần (tối đa `lich_su::XEM_TOI_DA`).
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_mot_lan(id: String) -> Result<Vec<ThayDoi>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::lich_su::mot_lan(pool(), &id).await.map_err(loi_db)
}

/// Lịch sử của mục có ID Hạng mục `ma` trong danh sách `ds`.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_mot_muc(ds: String, ma: String) -> Result<Vec<MucLichSu>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::lich_su::mot_muc(pool(), &ds, &ma).await.map_err(loi_db)
}

/// "Đồng bộ lại" một nguồn: `luu` = false chỉ xem trước. `xac_nhan` = đã đồng ý khi mất nhiều mục.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_dong_bo(nguon: String, luu: bool, xac_nhan: bool) -> Result<SyncPreview, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dlc::dong_bo::bam_tay(pool(), me.id, &nguon, luu, xac_nhan).await.map_err(loi_db)
}

// ---- Chuyển đổi dữ liệu. Mỗi người chỉ mở được bản nháp của mình (kiểm trong `phien::mo`). ----

#[cfg(feature = "ssr")]
use crate::server::chuyen_doi as cd;
use super::kieu::{BangDb, KeXem, KetQua, KhopXem, Lenh, LocLichSu, LocSo, MotLan, Phien, SoXem, TrangLichSu};

/// Bản nháp đang làm của người gọi. `moi` = bỏ bản đang làm, bắt đầu lại.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_mo(moi: bool) -> Result<Phien, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::dang_lam(pool(), me.id, moi).await.map_err(loi_db)
}

/// Thêm một tab Google Sheet. `tab` rỗng và file có nhiều tab thì trả danh sách tab để chọn.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_them_sheet(phien: String, link: String, tab: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    Ok(match cd::nguon::doc_sheet(&link, &tab).await {
        Ok(cd::nguon::Doc::Xong(n)) => cd::phien::them_nguon(pool(), me.id, &phien, n).await.map_err(loi_db)?,
        Ok(cd::nguon::Doc::ChonTab(tab)) => KetQua { tab, message: "File có nhiều tab. Chọn một tab.".into(), ..Default::default() },
        Err(m) => KetQua::loi(m),
    })
}

/// Email của khóa Google mà tool đang dùng, để người dùng chia sẻ Sheet cho đúng tài khoản. `None` = chưa có khóa.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_email() -> Result<Option<String>, ServerFnError> {
    crate::api::auth::require_user().await?;
    Ok(crate::server::sheets::service_account_email(cd::nguon::KHOA))
}

/// Các bảng trên Database người gọi đọc được.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_cac_bang() -> Result<Vec<BangDb>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    cd::nguon::cac_bang(pool(), &quyen).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_them_bang(phien: String, ma: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    Ok(match cd::nguon::doc_db(pool(), &ma, &me, &quyen).await {
        Ok(n) => cd::phien::them_nguon(pool(), me.id, &phien, n).await.map_err(loi_db)?,
        Err(m) => KetQua::loi(m),
    })
}

/// Sửa bản nháp. Chưa đụng tới nguồn nào.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_cd_lam(phien: String, lenh: Lenh) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::lam(pool(), me.id, &phien, lenh).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_khop(phien: String, phu: String) -> Result<Option<KhopXem>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::khop(pool(), me.id, &phien, phu).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_so(loc: LocSo) -> Result<Option<SoXem>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::so(pool(), me.id, loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_ke(phien: String, chi_doi: bool, trang: usize) -> Result<Option<KeXem>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::ke(pool(), me.id, &phien, chi_doi, trang).await.map_err(loi_db)
}

/// Chạy bản nháp đúng như mẫu đã xem (`phien_ban`). Ghi vào bảng cần thêm quyền `tool.cd_ghi`.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_chay(phien: String, phien_ban: i32) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    let ghi = crate::api::auth::feature_allowed(&me, "tool.cd_ghi").await?;
    cd::chay::chay(pool(), &me, &phien, phien_ban, ghi).await.map_err(loi_db)
}

/// Admin thấy mọi lần, người khác chỉ thấy lần của mình.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_lich_su(loc: LocLichSu) -> Result<TrangLichSu, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::lich_su::cac_lan(pool(), &me, &loc, cd::lich_su::MAC_DINH).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_mot_lan(id: String, trang: usize) -> Result<Option<MotLan>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::lich_su::mot_lan(pool(), &me, &id, trang, cd::lich_su::MAC_DINH).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_tra_lai(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    cd::chay::tra_lai(pool(), &me, &id).await.map_err(loi_db)
}

/// Admin cho phép hoặc thôi cho phép ghi vào một bảng tự tạo.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_cho_ghi(ma: String, co: bool) -> Result<(), ServerFnError> {
    crate::api::auth::require_admin().await?;
    cd::nguon::dat_cho_ghi(pool(), &ma, co).await.map_err(loi_db)
}
