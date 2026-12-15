//! Mục LỊCH TIỆC: hai thẻ Lịch Tháng (tiệc từ Google Sheet, mở mặc định) và Lịch Tuần (phiếu BEO từ mail).
//! Bố cục theo ảnh mockup đã duyệt. Tiệc đã ghép được phiếu BEO (khớp trên 80%) có nút "XEM PHIẾU BEO ›" và hiện
//! tên theo BEO (tên chính thức); chưa ghép thì chỉ có nhãn "Tiệc chưa gửi beo" (không bấm được).
//! Admin bấm chip "khớp %" để xem từng tiêu chí và xác nhận hoặc đổi phiếu thủ công.
//! Mỗi thẻ/cửa sổ một file riêng (xem `pipelines/knowledge/tech-gop-new-ui-spec.md`).

mod chi_tiet_tiec;
mod chung;
mod khoi_ngay;
mod khop_beo;
mod khung;
mod ky_thuat;
mod lich_thang;
mod lich_tuan;
mod mo_phong;
mod tab_lich;
mod the_phieu_beo;
mod the_tiec;
mod xem_pdf;

pub use chi_tiet_tiec::EventPage;
pub use lich_thang::LichThangPage;
pub use lich_tuan::LichTuanPage;
pub use mo_phong::StageScreen;
pub use xem_pdf::{BeoViewerPage, LayoutViewerPage};

