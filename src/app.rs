use leptos::prelude::*;
use leptos_meta::{provide_meta_context, HashedStylesheet, MetaTags, Title};
use leptos_router::{
    components::{ParentRoute, Route, Router, RoutingProgress, Routes},
    path,
};

use crate::api::apps::{my_apps, my_features};
use crate::api::auth::current_user;
use crate::components::layout::AppLayout;
use crate::components::mua::{HinhRoi, SeasonContext};
use crate::components::slow_hint::{RoutingMarker, SlowSpinner};
use crate::pages::{
    change_password::ChangePasswordPage,
    import_export::ImportExportPage, login::LoginPage,
    settings::SettingsPage,
};
use crate::state::{AppState, AppsContext, FeaturesContext, UserContext};
use crate::components::toast::Toasts;
use crate::home::config::APP_NAME;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="vi">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
                // Tên biểu tượng khi thêm app vào màn hình chính (iPhone, Android)
                <meta name="apple-mobile-web-app-title" content=APP_NAME/>
                <meta name="application-name" content=APP_NAME/>
                // Đứng trước wasm: bọc fetch để báo mất kết nối
                <script src="/xem/ket-noi.js"></script>
                <script src="/xem/tai-file.js" defer=""></script>
                <AutoReload options=options.clone() />
                <HashedStylesheet options=options.clone() id="leptos"/>
                <HydrationScripts options/>
                <MetaTags/>
                <link rel="preconnect" href="https://fonts.googleapis.com"/>
                <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin=""/>
                <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Be+Vietnam+Pro:wght@400;500;600;700&display=swap"/>
                <link rel="stylesheet" href="/event-visual.css"/>
                <link rel="stylesheet" href="/ho-so.css"/>
                // Trình xem file trong app (PDF, ảnh, Word, bảng tính); thư viện nạp khi cần
                <link rel="stylesheet" href="/xem/xem.css"/>
                <script src="/xem/xem.js" defer=""></script>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_context(AppState::new());
    provide_context(Toasts::new());
    provide_context(crate::components::anh::HangGuiAnh::new());
    // Người dùng hiện tại: tải một lần, mọi trang dùng chung qua context
    let user = Resource::new(|| (), |_| current_user());
    provide_context(UserContext(user));
    // Các app người dùng được vào: menu và trang hub dùng chung
    let apps = Resource::new(|| (), |_| my_apps());
    provide_context(AppsContext(apps));
    // Các tính năng được dùng: ẩn menu con, nút và khối trang chủ của tính năng bị tắt
    let features = Resource::new(|| (), |_| my_features());
    provide_context(FeaturesContext(features));

    // Mùa đang hiện (Giáng Sinh, Tết…): cả trang đăng nhập
    provide_context(SeasonContext { now: Resource::new(|| (), |_| crate::api::mua::mua_hien_tai()), preview: RwSignal::new(None) });

    provide_context(crate::components::bong_bong::BongBongContext::new());

    // Cờ "đang chuyển trang": Router bật khi bắt đầu điều hướng, tắt khi trang mới đã tải xong
    let (is_routing, set_is_routing) = signal(false);

    view! {
        <Title text=APP_NAME/>

        <Router set_is_routing>
            // Thanh tiến trình mảnh ở mép trên + vòng tròn xoay ở góc phải dưới khi chờ lâu
            <div class="route-progress">
                <RoutingProgress is_routing max_time=std::time::Duration::from_millis(1500) />
            </div>
            {move || is_routing.get().then(|| view! { <RoutingMarker /> })}
            // Vòng xoay duy nhất của cả ứng dụng: hiện khi có khung xương/dấu chuyển trang (data-slow-hint) nằm trên trang >= 2 giây
            <SlowSpinner />
            <HinhRoi is_routing />
            <crate::components::xem_thu::ThanhXemThu />
            <crate::components::theo_doi_bong_bong::TheoDoiBongBong />
            // Đường dẫn không khớp route nào (và không phải file tĩnh) -> trang 404 trong khung giao diện
            <Routes fallback=|| view! { <crate::pages::not_found::NotFoundFrame /> }>
                // Hai trang này không có sidebar/header
                // "/" là trang Tổng quan (KPI) như cũ. Danh sách ứng dụng (hub) ở /apps; trên điện thoại chọn ứng dụng
                // bằng nút dropdown ở thanh dưới cùng. /overview đã bỏ (T22): ra trang 404.
                <Route path=path!("/") view=crate::home::HomePage/>
                <Route path=path!("/apps") view=crate::pages::hub::HubPage/>
                <Route path=path!("/login") view=LoginPage/>
                <Route path=path!("/change-password") view=ChangePasswordPage/>
                // Mở khi quét mã QR (Tool hỗ trợ › Tạo mã QR code)
                <Route path=path!("/q/:mau") view=crate::pages::quet_qr::QuetQrPage/>

                // Mọi trang còn lại nằm trong AppLayout (dock + thanh trên)
                <ParentRoute path=path!("") view=AppLayout>
                    <Route path=path!("/bao-tri/tong-quan") view=crate::pages::bao_tri::tong_quan::TongQuanPage/>
                    // Đường dẫn cũ của Tổng quan Bảo trì (T16): chuyển sang đường dẫn mới
                    <Route path=path!("/dashboard") view=|| view! { <leptos_router::components::Redirect path="/bao-tri/tong-quan" /> }/>
                    <Route path=path!("/equipment") view=crate::pages::bao_tri::thiet_bi::ThietBiPage/>
                    <Route path=path!("/equipment/:id") view=crate::pages::bao_tri::chi_tiet::ChiTietThietBiPage/>
                    <Route path=path!("/maintenance/annual") view=crate::pages::bao_tri::ke_hoach_nam::KeHoachNamPage/>
                    <Route path=path!("/maintenance/monthly") view=crate::pages::bao_tri::lich_thang::LichThangPage/>
                    <Route path=path!("/maintenance/history") view=crate::pages::bao_tri::lich_su::LichSuBaoTriPage/>
                    <Route path=path!("/maintenance/repairs") view=crate::pages::bao_tri::lich_su_sua_chua::LichSuSuaChuaPage/>
                    // Sửa chữa cơ sở đã thành thẻ chính riêng (/sua-chua); giữ đường dẫn cũ để liên kết cũ vẫn dùng được
                    <Route path=path!("/maintenance/facility-repairs") view=|| view! { <leptos_router::components::Redirect path="/sua-chua" /> }/>
                    // Tổng quan từng ứng dụng (đứng trước `/ho-so/:key`, `/events/:id`)
                    <Route path=path!("/sua-chua/tong-quan") view=crate::sua_chua::pages::TongQuanPage/>
                    <Route path=path!("/events/tong-quan") view=crate::event_visual::pages::TongQuanPage/>
                    <Route path=path!("/ho-so/tong-quan") view=crate::ho_so::pages::TongQuanPage/>
                    <Route path=path!("/nang-luong/tong-quan") view=crate::nang_luong::pages::TongQuanPage/>
                    <Route path=path!("/nang-luong/dien") view=crate::nang_luong::pages::DienPage/>
                    <Route path=path!("/nang-luong/nuoc-thuy-cuc") view=crate::nang_luong::pages::NuocThuyCucPage/>
                    <Route path=path!("/nang-luong/dien-w-cafe") view=crate::nang_luong::pages::DienWCafePage/>
                    <Route path=path!("/nang-luong/nuoc-thai") view=crate::nang_luong::pages::NuocThaiPage/>
                    <Route path=path!("/nang-luong/chi-so-dien-toa-nha") view=crate::nang_luong::pages::ChiSoToaNhaPage/>
                    <Route path=path!("/sua-chua") view=crate::sua_chua::pages::SuaChuaPage/>
                    <Route path=path!("/tool/chuyen-doi") view=crate::tool::pages::ChuyenDoiPage/>
                    <Route path=path!("/tool/doi-ma") view=crate::tool::pages::DoiMaPage/>
                    <Route path=path!("/tool/ma-qr") view=crate::tool::pages::MaQrPage/>
                    <Route path=path!("/tool/lich-su-ma-qr") view=crate::tool::pages::LichSuMaQrPage/>
                    <Route path=path!("/tool/du-lieu-chung") view=crate::tool::pages::DuLieuChungPage/>
                    <Route path=path!("/import-export") view=ImportExportPage/>
                    <Route path=path!("/settings") view=SettingsPage/>
                    // Mở từ nút ⚙ ở Trang chủ, không có mục trên menu
                    <Route path=path!("/settings/can-xu-ly") view=crate::home::CanXuLyCaiDatPage/>
                    <Route path=path!("/my-department") view=crate::pages::my_department::MyDepartmentPage/>
                    // Admin-only preview of the shared UI building blocks (not on the menu)
                    <Route path=path!("/mau-giao-dien") view=crate::pages::mau_giao_dien::MauGiaoDienPage/>
                </ParentRoute>
                // Hồ sơ kỹ thuật: bố cục riêng (như Lịch tiệc), dùng chung Router và đăng nhập
                <Route path=path!("/ho-so") view=crate::ho_so::pages::HoSoListPage/>
                // Hướng dẫn vận hành: đứng trước `/ho-so/:key` (đoạn cố định "huong-dan")
                <Route path=path!("/ho-so/huong-dan") view=crate::ho_so::pages::HuongDanPage/>
                <Route path=path!("/ho-so/huong-dan/xem/:id") view=crate::ho_so::pages::HuongDanXemPage/>
                <Route path=path!("/ho-so/:key") view=crate::ho_so::pages::HoSoItemPage/>
                <Route path=path!("/ho-so/:key/xem/:id") view=crate::ho_so::pages::HoSoViewerPage/>
                // Phân hệ Event Visual dùng chung Router và xác thực, nhưng có bố cục riêng.
                <Route path=path!("/events") view=crate::event_visual::pages::LichThangPage/>
                <Route path=path!("/events/week") view=crate::event_visual::pages::LichTuanPage/>
                <Route path=path!("/events/checks-cc-dc") view=crate::event_visual::pages::ChecksCcdcPage/>
                // Quét mail đã chuyển vào Cài đặt → Nguồn dữ liệu; giữ đường dẫn cũ để liên kết cũ vẫn dùng được
                <Route path=path!("/events/admin") view=|| view! {
                    <leptos_router::components::Redirect path="/settings?tab=sources" />
                    <p class="p-6 text-sm text-slate-400">
                        "Quét mail đã chuyển vào "
                        <a class="text-cyan-300 underline" href="/settings?tab=sources">"Cài đặt → Nguồn dữ liệu"</a>"."
                    </p>
                } />
                <Route path=path!("/events/:id/stage") view=crate::event_visual::pages::StageScreen/>
                <Route path=path!("/events/:id/xem-beo") view=crate::event_visual::pages::BeoViewerPage/>
                <Route path=path!("/events/:id/xem-layout") view=crate::event_visual::pages::LayoutViewerPage/>
                <Route path=path!("/events/:id") view=crate::event_visual::pages::EventPage/>
            </Routes>
        </Router>
    }
}
