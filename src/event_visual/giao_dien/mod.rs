//! Mục LỊCH TIỆC: Lịch tháng (tiệc từ Google Sheet) và Lịch tuần (phiếu BEO từ mail), chọn qua menu con của LỊCH TIỆC.
//! Tiệc đã ghép được phiếu BEO (khớp trên 80%) có nút "Xem phiếu BEO ›" và hiện tên theo BEO (tên chính thức);
//! chưa ghép thì chỉ có nhãn "Tiệc chưa gửi beo" (không bấm được).
//! Admin bấm nhãn "khớp %" để xem từng tiêu chí và xác nhận hoặc đổi phiếu thủ công; người khác không thấy nhãn này.
//! Mỗi thẻ/cửa sổ một file riêng (xem `pipelines/knowledge/tech-gop-new-ui-spec.md`).

mod ccdc;
mod chi_tiet_tiec;
mod chung;
mod khoi_ngay;
mod khop_beo;
mod khung;
mod ky_thuat;
mod lich_thang;
mod lich_tuan;
mod mo_phong;
mod the_phieu_beo;
mod the_tiec;
mod tong_quan;
mod xem_pdf;

pub use ccdc::ChecksCcdcPage;
pub use chi_tiet_tiec::EventPage;
pub use lich_thang::LichThangPage;
pub use lich_tuan::LichTuanPage;
pub use mo_phong::StageScreen;
pub use tong_quan::TongQuanPage;
pub use xem_pdf::{BeoViewerPage, LayoutViewerPage};

