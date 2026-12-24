#![recursion_limit = "256"]
#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::routing::get;
    use axum::{middleware, Router};
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use maintenance_dashboard::app::*;
    use maintenance_dashboard::server::auth::middleware::require_login;
    use maintenance_dashboard::server::auth::{session, throttle};
    use maintenance_dashboard::server::db;
    use maintenance_dashboard::server::export::http as export;
    use maintenance_dashboard::server::security::{self, security_layer};
    use tower_http::services::{ServeDir, ServeFile};

    // Kiểm tra sức khỏe cho nơi chạy (Render). KHÔNG chạm database, để mỗi lần kiểm tra
    // không đánh thức Neon và không tốn giờ tính toán của gói miễn phí.
    async fn healthz() -> &'static str {
        "ok"
    }

    // Đọc file .env (nếu có) để lấy DATABASE_URL và các biến cấu hình.
    // Biến môi trường đã đặt sẵn không bị file .env ghi đè.
    dotenvy::dotenv().ok();
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new("info"))
        .try_init();

    // Kết nối database và thử một câu truy vấn đơn giản
    let pool = match db::connect().await {
        Ok(pool) => pool,
        Err(e) => {
            eprintln!("Không kết nối được database: {e}");
            std::process::exit(1);
        }
    };
    match db::run_migrations(&pool).await {
        Ok(unknown) => {
            if !unknown.is_empty() {
                let list = unknown.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ");
                tracing::warn!(
                    "Database có migration mới hơn bản app đang chạy (version: {list}). App vẫn chạy tiếp; cần deploy bản code mới nhất. Không xoá dòng trong _sqlx_migrations."
                );
            }
            db::set_unknown_migrations(unknown);
        }
        Err(e) => {
            eprintln!("Chạy migration thất bại: {e}");
            std::process::exit(1);
        }
    }
    let version: String = sqlx::query_scalar("SELECT version()")
        .fetch_one(&pool)
        .await
        .expect("Kết nối được nhưng chạy truy vấn thử bị lỗi");
    log!("Kết nối database thành công: {version}");

    // Chia sẻ pool cho server function, middleware và các đường dẫn xuất file
    db::init_pool(pool.clone());
    if let Err(e) = maintenance_dashboard::server::auth::users::seed_admin(&pool).await {
        eprintln!("Không thể khởi tạo ADMIN: {e}");
        std::process::exit(1);
    }

    // Mục D (Chuyển dữ liệu): lần chuyển đang chạy dở khi máy chủ tắt thì thành lỗi (nhóm vẫn ở database cũ),
    // rồi nạp nhóm nào nằm ở database nào. Phải xong trước khi nhận yêu cầu.
    match maintenance_dashboard::server::databases::transfer::recover(&pool).await {
        Ok(n) if n > 0 => tracing::warn!("Có {n} lần chuyển dữ liệu bị dừng vì máy chủ khởi động lại; nhóm vẫn ở database cũ."),
        Ok(_) => {}
        Err(e) => tracing::error!("Kiểm tra lần chuyển dữ liệu dở thất bại: {e}"),
    }
    if let Err(e) = maintenance_dashboard::server::databases::routing::load(&pool).await {
        eprintln!("Không đọc được nhóm dữ liệu nằm ở database nào: {e}");
        std::process::exit(1);
    }
    // Khung 1: bản cập nhật cấu trúc theo nhóm (migrations_nhom/) chạy trên database đang giữ từng nhóm. Lỗi thì app vẫn
    // chạy, nhóm đó chỉ xem (mục D hiện dòng lỗi có mã tra cứu).
    let failed = maintenance_dashboard::server::databases::group_migrations::run_all(&pool).await;
    if failed > 0 {
        tracing::error!("Có {failed} nhóm dữ liệu chưa cập nhật được cấu trúc, đang chỉ xem (xem mã tra cứu ở dòng lỗi phía trên).");
    }
    // L025: đổi mã bộ phận "KT" viết cứng của 4 dòng tấm sân khấu / catwalk (kho CC-DC) sang bộ phận "Kỹ thuật".
    maintenance_dashboard::event_visual::khoi_dong::sua_ma_bo_phan_ccdc(&pool).await;
    // L030: đọc lại (chạy nền) PDF của phiếu BEO lưu trước khi app biết đọc số khách và các ô BEO mới.
    maintenance_dashboard::event_visual::khoi_dong::doc_lai_beo(pool.clone());
    // Xoá file BEO, layout của tiệc đã qua hơn 30 ngày; thông tin phiếu giữ nguyên
    maintenance_dashboard::event_visual::khoi_dong::don_file_beo(pool.clone());
    // Phần 2: bản sao tra cứu thiết bị đúng kiểu trên mọi database (VIEW / bảng chép lại), vòng tự thử lại khi chưa
    // cập nhật được (C3 a), rồi kiểm dữ liệu lệch sau khi gỡ khóa ngoại (B8 a). Lỗi không dừng app.
    maintenance_dashboard::server::databases::lookup::arrange(&pool).await;
    maintenance_dashboard::server::databases::checks::check_links(&pool).await;
    maintenance_dashboard::server::databases::lookup::spawn_retry(pool.clone());

    // Khóa Google nằm trong database (tab Cài đặt): nạp vào bộ nhớ.
    if let Err(e) = maintenance_dashboard::server::google_keys::load_all(&pool).await {
        tracing::error!("Nạp khóa Google thất bại: {e}");
    }

    // Thêm cài đặt mặc định cho app mới trong danh mục (không đụng tới app đã có)
    if let Err(e) = maintenance_dashboard::server::apps::ensure_defaults(&pool).await {
        eprintln!("Không thể khởi tạo cài đặt ứng dụng: {e}");
        std::process::exit(1);
    }

    // Dọn các phiên đăng nhập hết hạn và nhật ký đăng nhập quá cũ
    if let Ok(n) = session::purge_expired(&pool).await {
        if n > 0 {
            log!("Đã dọn {n} phiên đăng nhập hết hạn");
        }
    }
    if let Ok(n) = throttle::purge_old(&pool).await {
        if n > 0 {
            log!("Đã dọn {n} bản ghi đăng nhập quá cũ");
        }
    }
    log!("Cấu hình bảo mật: {:?}", security::config());
    // Đồng bộ định kỳ các nguồn Google Sheet theo chu kỳ Admin đặt trong Cài đặt (không nguồn nào có lịch thì gần như không làm gì)
    maintenance_dashboard::server::ghi_sheet::noi_nang_luong(maintenance_dashboard::nang_luong::sync::ghi_sheet);
    maintenance_dashboard::server::scheduler::spawn(pool.clone());

    let conf = get_configuration(None).unwrap();
    // Render (và các nơi chạy container khác) cho biết cổng qua biến PORT; phải lắng nghe trên mọi địa chỉ mạng.
    // Không có PORT (chạy trên máy bạn) thì dùng địa chỉ trong Cargo.toml.
    let addr = match std::env::var("PORT").ok().and_then(|p| p.parse::<u16>().ok()) {
        Some(port) => std::net::SocketAddr::from(([0, 0, 0, 0], port)),
        None => conf.leptos_options.site_addr,
    };
    let leptos_options = conf.leptos_options;
    // Bật hash tên file giao diện mà thiếu hash.txt / file thì app sẽ chết câm (404 JS/WASM): dừng ngay để Render giữ bản cũ.
    if let Err(msg) = maintenance_dashboard::server::assets::check_hashed_assets(&leptos_options) {
        eprintln!("\nLỖI: {msg}");
        std::process::exit(1);
    }
    log!("File giao diện: hash {}", if leptos_options.hash_files { "bật" } else { "tắt" });
    let site_root = leptos_options.site_root.to_string();
    let routes = generate_route_list(App);

    let app = Router::new()
        // File tĩnh được phục vụ trực tiếp, ưu tiên hơn mọi route của ứng dụng
        .nest_service("/pkg", ServeDir::new(format!("{site_root}/pkg")))
        // Trình xem file: xem.js/xem.css và thư viện pdf.js, docx-preview, jszip (không dùng CDN)
        .nest_service("/xem", ServeDir::new(format!("{site_root}/xem")))
        .route_service(
            "/favicon.ico",
            ServeFile::new(format!("{site_root}/favicon.ico")),
        )
        .route_service(
            "/event-visual.css",
            ServeFile::new(format!("{site_root}/event-visual.css")),
        )
        .route_service(
            "/ho-so.css",
            ServeFile::new(format!("{site_root}/ho-so.css")),
        )
        .route("/healthz", get(healthz))
        // Tải dữ liệu ra CSV/Excel (nằm trong vùng yêu cầu đăng nhập vì ở trước lớp middleware bên dưới)
        .route("/export/equipment", get(export::equipment))
        .route("/export/annual", get(export::annual))
        .route("/export/monthly", get(export::monthly))
        .route("/export/history", get(export::history))
        .route("/export/repairs", get(export::repairs))
        .route(
            "/events/{id}/pdf",
            get(maintenance_dashboard::event_visual::http::pdf_handler).with_state(pool.clone()),
        )
        .route(
            "/events/{id}/layout-pdf",
            get(maintenance_dashboard::event_visual::http::layout_pdf_handler).with_state(pool.clone()),
        )
        // Hồ sơ kỹ thuật: xem/tải file trên Drive và thêm/gia hạn file (thân yêu cầu là nội dung file, tối đa 20 MB)
        .route("/ho-so/tep/{id}", get(maintenance_dashboard::ho_so::http::file_handler))
        .route(
            "/ho-so/them",
            axum::routing::post(maintenance_dashboard::ho_so::http::add_handler)
                .layer(axum::extract::DefaultBodyLimit::max(21 * 1024 * 1024)),
        )
        // Hồ sơ › Hướng dẫn vận hành: thêm hướng dẫn / file mới (cùng giới hạn 20 MB)
        .route(
            "/ho-so/huong-dan/them",
            axum::routing::post(maintenance_dashboard::ho_so::http::huong_dan_add_handler)
                .layer(axum::extract::DefaultBodyLimit::max(21 * 1024 * 1024)),
        )
        // Sửa chữa: gửi ảnh (thân yêu cầu là ảnh đã nén, tối đa 10 MB) và xem ảnh
        .route(
            "/sua-chua/anh",
            axum::routing::post(maintenance_dashboard::sua_chua::http::upload_handler)
                .layer(axum::extract::DefaultBodyLimit::max(11 * 1024 * 1024)),
        )
        // Ảnh thiết bị: gửi (đã nén ở trình duyệt, tối đa 2 MB) và xem
        .route(
            "/equipment/anh",
            axum::routing::post(maintenance_dashboard::server::anh_thiet_bi::gui_len).layer(axum::extract::DefaultBodyLimit::max(3 * 1024 * 1024)),
        )
        .route("/equipment/anh/{id}", get(maintenance_dashboard::server::anh_thiet_bi::xem))
        .route("/events/xuat", get(maintenance_dashboard::event_visual::http::export_handler))
        .route("/ho-so/xuat", get(maintenance_dashboard::ho_so::http::export_handler))
        .route("/nang-luong/xuat", get(maintenance_dashboard::nang_luong::http::export_handler))
        // Tool hỗ trợ: thân yêu cầu là file Excel
        .route(
            "/tool/chuyen-doi/tep",
            axum::routing::post(maintenance_dashboard::server::chuyen_doi::xuat::tep)
                .layer(axum::extract::DefaultBodyLimit::max(11 * 1024 * 1024)),
        )
        .route("/tool/chuyen-doi/xuat", get(maintenance_dashboard::server::chuyen_doi::xuat::xuat))
        .route(
            "/tool/doi-ma/tep",
            axum::routing::post(maintenance_dashboard::server::doi_ma::tep::tep).layer(axum::extract::DefaultBodyLimit::max(11 * 1024 * 1024)),
        )
        .route("/tool/doi-ma/xuat", get(maintenance_dashboard::server::doi_ma::tep::xuat))
        .route("/tool/ma-qr/anh", get(maintenance_dashboard::server::ma_qr::tai::anh))
        .route("/tool/ma-qr/tai", axum::routing::post(maintenance_dashboard::server::ma_qr::tai::tai))
        .route("/tool/du-lieu-chung/xuat", get(maintenance_dashboard::server::du_lieu_chung::xuat_file::xuat_so_sanh))
        .route("/settings/du-lieu-chung/xuat", get(maintenance_dashboard::server::du_lieu_chung::xuat_file::export_handler))
        .route("/sua-chua/xuat", get(maintenance_dashboard::sua_chua::http::export_handler))
        .route("/sua-chua/anh/{id}", get(maintenance_dashboard::sua_chua::http::photo_handler))
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        // Chặn trang/hàm server của app đang tắt. Đặt TRONG lớp đăng nhập: người chưa đăng nhập vẫn về /login trước.
        .layer(middleware::from_fn(maintenance_dashboard::server::apps::guard))
        // Chưa đăng nhập thì mọi trang (trừ /login, /healthz và file tĩnh) đều bị chuyển về /login
        .layer(middleware::from_fn(require_login))
        // Admin đang "Xem thử như…": chỉ xem, chặn mọi thao tác ghi và xuất file
        .layer(middleware::from_fn(maintenance_dashboard::server::auth::xem_thu::chan))
        // Lớp ngoài cùng: chặn yêu cầu ghi từ trang khác (CSRF) và gắn tiêu đề bảo mật cho mọi phản hồi
        .layer(middleware::from_fn(security_layer))
        // Ngoài cùng: đo thời gian xử lý mỗi yêu cầu (tiêu đề Server-Timing, log yêu cầu chậm)
        .layer(middleware::from_fn(maintenance_dashboard::server::timing::timing_layer))
        .with_state(leptos_options);

    log!("listening on http://{}", &addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    // Cần ConnectInfo để biết địa chỉ IP của kết nối (dùng cho giới hạn đăng nhập theo IP)
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // no client-side main function
    // unless we want this to work with e.g., Trunk for pure client-side testing
    // see lib.rs for hydration function instead
}