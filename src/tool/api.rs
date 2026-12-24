//! Hàm máy chủ của Tool hỗ trợ (`/api/tool/…`). Công tắc và quyền ở `apps.rs` (`tool.dlc`, `tool.dlc_sync`) do lớp `guard` chặn.

use leptos::prelude::*;

use crate::api::du_lieu_chung::{DanhSach, LocLan, LocSoSanh, MucInput, MucLichSu, SoSanh, ThayDoi, TraVe, TrangLan, TrangTrung};
use crate::api::equipment::MutationResult;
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

/// Các mã có ở từ hai nguồn trở lên của danh sách `ds`.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_trung(ds: String, trang: i64) -> Result<Option<TrangTrung>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::muc::trung(pool(), &ds, trang).await.map_err(loi_db)
}

/// "Đồng bộ theo bản này": chép nội dung của mục sang mục cùng mã ở các nguồn Hai chiều khác.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_theo_ban_nay(id: String) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::theo_ban_nay(pool(), me.id, &id).await }).await
}

/// Sửa một mục mã trùng.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_sua_muc(muc: MucInput) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::luu(pool(), me.id, &muc).await }).await
}

/// Xóa một mục mã trùng: chờ duyệt ở "Chờ duyệt ghi Sheet".
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_xoa_muc(id: String) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::xoa(pool(), me.id, &id).await }).await
}

/// "Khôi phục bản này" của một mục.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_khoi_phuc(khoa: String) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::khoi_phuc(pool(), me.id, &khoa).await }).await
}

/// "Trả về trước lần này": `luu` = false chỉ đếm.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_tra_ve(lan: String, luu: bool) -> Result<TraVe, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::tra_ve(pool(), me.id, &lan, luu).await }).await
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
    if me.xem_thu {
        return cd::phien::xem(pool(), me.id).await.map_err(loi_db);
    }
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

// ---- Tạo mã QR code. Quyền: `tool.qr` xem, in, tải; `tool.qr_sua` tạo, sửa, xóa mẫu. ----

#[cfg(feature = "ssr")]
use crate::server::ma_qr as qr;
use super::kieu_qr::{BanMau, CauHinh, KiemMau, KiemNguon, LanIn, LanQuet, LocMa, LocQr, MauChiTiet, MauDong, NguonQr, TrangLs, TrangMa, XemIn, YeuCauIn};

/// Địa chỉ app ghi vào mã, lấy từ yêu cầu của người đang dùng.
#[cfg(feature = "ssr")]
async fn dia_chi_app() -> Result<String, ServerFnError> {
    let h: axum::http::HeaderMap = leptos_axum::extract().await?;
    qr::tai::dia_chi(&h).ok_or_else(|| ServerFnError::new("Yêu cầu không hợp lệ."))
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_mau() -> Result<Vec<MauDong>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::mau::cac_mau(pool()).await.map_err(loi_db)
}

/// Cài đặt của một mẫu; `ban` = một bản cũ.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_mot(id: String, ban: Option<i32>) -> Result<Option<MauChiTiet>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::mau::mot(pool(), &id, ban).await.map_err(loi_db)
}

/// Các bảng người gọi đọc được, và email phải chia sẻ Google Sheet.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_bang() -> Result<(Vec<BangDb>, Option<String>), ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    let bang = cd::nguon::cac_bang(pool(), &quyen).await.map_err(loi_db)?;
    Ok((bang, crate::server::sheets::service_account_email(cd::nguon::KHOA)))
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_nguon(nguon: NguonQr) -> Result<KiemNguon, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    Ok(qr::mau::kiem_nguon(pool(), &me, &quyen, &nguon).await)
}

/// Kiểm tra trước khi lưu, kèm tem mẫu. Chưa lưu gì.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qr_kiem(id: String, ten: String, cau_hinh: CauHinh) -> Result<KiemMau, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    Ok(qr::mau::kiem_mau(pool(), &me, &quyen, &id, &ten, &cau_hinh, &dia_chi_app().await?).await.map_err(loi_db)?.kq)
}

/// Kiểm lại rồi lưu thành một bản mới. `tu_ban` = bản cũ được khôi phục hoặc sao chép.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qr_luu(id: String, ten: String, cau_hinh: CauHinh, tu_ban: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    let k = qr::mau::kiem_mau(pool(), &me, &quyen, &id, &ten, &cau_hinh, &dia_chi_app().await?).await.map_err(loi_db)?;
    qr::mau::luu(pool(), &me, &id, &ten, k, &tu_ban).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_xoa(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    qr::mau::xoa(pool(), &me, &id).await.map_err(loi_db)
}

/// Đọc lại nguồn để cập nhật danh sách mã.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_doc_lai(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    qr::mau::doc_lai(pool(), &me, &quyen, &id, &dia_chi_app().await?).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ma(loc: LocMa) -> Result<Option<TrangMa>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::mau::trang_ma(pool(), &loc).await.map_err(loi_db)
}

/// Mọi mã theo bộ lọc, để chọn hết.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_ma_het(loc: LocMa) -> Result<Vec<String>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::mau::het_ma(pool(), &loc).await.map_err(loi_db)
}

/// Đọc lại từng mã và trang xem trước. Chưa in, chưa tải.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qr_xem(yeu_cau: YeuCauIn) -> Result<XemIn, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::tai::xem(pool(), &yeu_cau, &dia_chi_app().await?).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ls_ban(loc: LocQr) -> Result<TrangLs<BanMau>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::lich_su::cac_ban(pool(), &loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ls_quet(loc: LocQr) -> Result<TrangLs<LanQuet>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::lich_su::cac_quet(pool(), &loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ls_in(loc: LocQr) -> Result<TrangLs<LanIn>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::lich_su::cac_in(pool(), &loc).await.map_err(loi_db)
}

// ---- Đổi ID thiết bị. Quyền: `tool.doi_ma` soạn bảng; đổi, làm tiếp, trả lại chỉ Admin (19/12/2026: mỗi lần đổi mã phải được Admin xác nhận). ----

#[cfg(feature = "ssr")]
use crate::server::doi_ma as dm;
use super::kieu_doi_ma::{DongLan, LanDoi, LocDoi, TrangDoi, XemDoi};

#[server(prefix = "/api/tool")]
pub async fn tool_dm_trang(loc: LocDoi) -> Result<TrangDoi, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    dm::soan::trang(pool(), me.id, &loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_sua(id: String, ma_moi: String, ten_moi: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::soan::sua(pool(), me.id, &id, &ma_moi, &ten_moi).await.map_err(loi_db)
}

/// Điền ID gợi ý cho các dòng theo bộ lọc còn trống ID mới.
#[server(prefix = "/api/tool")]
pub async fn tool_dm_goi_y(loc: LocDoi) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::soan::goi_y(pool(), me.id, &loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_bo_het() -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::soan::bo_het(pool(), me.id).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_sheet(link: String, tab: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::tep::nhan(me.id, cd::nguon::doc_sheet(&link, &tab).await).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_xem() -> Result<XemDoi, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    dm::chay::xem(pool(), me.id).await.map_err(loi_db)
}

/// Đổi đúng bảng đã xem. Chạy trong tác vụ riêng: người dùng đóng trang thì vẫn đổi cho xong.
#[server(prefix = "/api/tool")]
pub async fn tool_dm_chay(dau: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::chay::chay(pool(), &me, &dau).await }).await
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_lam_tiep() -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::chay::lam_tiep(pool(), &me).await }).await
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_tra_lai(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::chay::tra_lai(pool(), &me, &id).await }).await
}

/// (tổng số lần, các lần của trang)
#[server(prefix = "/api/tool")]
pub async fn tool_dm_lich_su(trang: i64) -> Result<(i64, Vec<LanDoi>), ServerFnError> {
    crate::api::auth::require_user().await?;
    dm::chay::cac_lan(pool(), trang).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_mot_lan(id: String) -> Result<Vec<DongLan>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dm::chay::mot_lan(pool(), &id).await.map_err(loi_db)
}
