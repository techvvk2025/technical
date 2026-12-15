//! Cài đặt → Nguồn dữ liệu (ADMIN): mọi nơi lấy dữ liệu vào ứng dụng, tách hai nhóm.
//! - Google Sheet: danh sách thiết bị, lịch sử bảo trì, sửa chữa và lịch Banquet (khai báo, kiểm tra kết nối, đồng bộ).
//! - Mail: quét hộp thư lấy phiếu lịch tiệc.

use leptos::prelude::*;

use crate::event_visual::ui::{MailScanPanel, MatchPanel};
use crate::ho_so::ui::HoSoSourcePanel;
use crate::sua_chua::ui::SuaChuaSourcePanel;
use super::settings::nguon_sheet::SheetSourcesPanel;

const GROUP_TITLE: &str = "mb-1 text-sm font-semibold uppercase tracking-wide text-slate-300";

#[component]
pub fn DataSourcesPanel() -> impl IntoView {
    view! {
        <section class="mb-8">
            <p class="mb-4 text-xs text-slate-400">
                "Các sheet cấp dữ liệu cho Bảo trì và lịch Banquet. Mọi nút đồng bộ nằm ở đây, các trang Lịch và Banquet chỉ để xem."
            </p>
            <SheetSourcesPanel />
        </section>
        <section class="mb-8">
            <h2 class=GROUP_TITLE>"Hồ sơ kỹ thuật"</h2>
            <p class="mb-4 text-xs text-slate-400">"Google Sheet danh mục hồ sơ và thư mục Drive chứa file."</p>
            <HoSoSourcePanel />
        </section>
        <section class="mb-8">
            <h2 class=GROUP_TITLE>"Sửa chữa"</h2>
            <p class="mb-4 text-xs text-slate-400">"Google Sheet ghi yêu cầu sửa chữa, thư mục Drive chứa ảnh, chu kỳ tự đồng bộ, danh sách hạng mục và khu vực."</p>
            <SuaChuaSourcePanel />
        </section>
        <section>
            <h2 class=GROUP_TITLE>"Mail"</h2>
            <p class="mb-4 text-xs text-slate-400">"Hộp thư nhận phiếu lịch tiệc."</p>
            <MailScanPanel />
            <MatchPanel />
        </section>
    }
}
