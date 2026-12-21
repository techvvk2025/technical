use std::sync::OnceLock;

use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CspMode {
    /// Không gửi chính sách nội dung.
    Off,
    /// Chỉ báo vi phạm trong Console của trình duyệt, không chặn gì (mặc định, để kiểm tra trước).
    ReportOnly,
    /// Chặn vi phạm.
    Enforce,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecurityConfig {
    pub csp: CspMode,
    /// Allow the dev auto-reload WebSocket in the CSP (debug builds only; release = production).
    pub dev_websocket: bool,
}

impl SecurityConfig {
    /// Fixed values (they used to come from APP_ENV / CSP_MODE, now constants - TASK-219):
    /// CSP report-only, dev WebSocket only in debug builds (`cargo leptos watch`).
    pub fn fixed() -> Self {
        Self { csp: CspMode::ReportOnly, dev_websocket: cfg!(debug_assertions) }
    }
}

static CONFIG: OnceLock<SecurityConfig> = OnceLock::new();

pub fn config() -> &'static SecurityConfig {
    CONFIG.get_or_init(SecurityConfig::fixed)
}

/// True when the request `Host` is this machine (`localhost`, `127.0.0.1`, `[::1]`, any port): the app runs over
/// plain http there, so the cookie must not be `Secure` and HSTS must not be sent. Everything else (including a
/// missing Host) is treated as public https. A foreign client sending `Host: localhost` only weakens its own response.
pub fn is_loopback_host(host: Option<&str>) -> bool {
    let Some(h) = host else { return false };
    let h = h.trim().to_ascii_lowercase();
    let name = if let Some(rest) = h.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else if h.matches(':').count() == 1 {
        match h.rsplit_once(':') {
            Some((n, p)) if p.chars().all(|c| c.is_ascii_digit()) => n,
            _ => h.as_str(),
        }
    } else {
        h.as_str()
    };
    matches!(name, "localhost" | "127.0.0.1" | "::1")
}

/// Chính sách nội dung: chỉ cho tải tài nguyên từ chính trang này, cấm nhúng khung, cấm <object>,
/// cấm đổi thẻ <base>, cấm gửi form ra ngoài.
/// Lưu ý: 'unsafe-inline' cho script là vì Leptos nhúng script khởi động trực tiếp vào trang.
pub fn csp_policy(dev_websocket: bool) -> String {
    let connect = if dev_websocket {
        "'self' ws://127.0.0.1:3001 ws://localhost:3001"
    } else {
        "'self'"
    };
    format!(
        "default-src 'self'; \
         script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; \
         style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; \
         img-src 'self' data: blob:; \
         font-src 'self' data: blob: https://fonts.gstatic.com; \
         connect-src {connect}; \
         object-src 'none'; \
         base-uri 'self'; \
         form-action 'self'; \
         frame-ancestors 'none'"
    )
}

/// Hai đường dẫn PDF của Lịch tiệc (`/events/{id}/pdf`, `/events/{id}/layout-pdf`): trang xem BEO/layout trong app nhúng
/// chúng vào khung (iframe) CÙNG origin. Chỉ hai đường dẫn này (đúng dạng số) được nới; mọi nơi khác vẫn cấm khung.
pub fn is_embeddable_pdf_path(path: &str) -> bool {
    // Hồ sơ kỹ thuật: /ho-so/tep/<ID file Drive> (PDF/ảnh được nhúng trong trang xem hồ sơ, cùng origin)
    if let Some(id) = path.strip_prefix("/ho-so/tep/") {
        return (10..=100).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    }
    let Some(rest) = path.strip_prefix("/events/") else { return false };
    let Some((id, tail)) = rest.split_once('/') else { return false };
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) && (tail == "pdf" || tail == "layout-pdf")
}

/// Tiêu đề cho PDF được nhúng cùng origin: cho khung của chính trang này, và cho trình xem PDF của trình duyệt chạy
/// (trình xem PDF coi là "object", nên `object-src 'none'` của chính sách chung sẽ làm khung trống).
fn relax_for_embedded_pdf(headers: &mut HeaderMap, cfg: &SecurityConfig) {
    set(headers, "x-frame-options", "SAMEORIGIN");
    let relaxed = csp_policy(cfg.dev_websocket)
        .replace("frame-ancestors 'none'", "frame-ancestors 'self'")
        .replace("object-src 'none'", "object-src 'self'");
    match cfg.csp {
        CspMode::Off => {}
        CspMode::ReportOnly => set(headers, "content-security-policy-report-only", &relaxed),
        CspMode::Enforce => set(headers, "content-security-policy", &relaxed),
    }
}

/// File tĩnh dùng chung (JS, WASM, CSS): file có hash trong tên được cache lâu,
/// file khác phải hỏi lại server. Mọi thứ còn lại là riêng tư.
pub fn is_static_path(path: &str) -> bool {
    path.starts_with("/pkg/") || path.starts_with("/xem/") || path == "/favicon.ico" || path == "/event-visual.css" || path == "/ho-so.css"
}

/// Cache policy for a response, decided from the request path (and status for static files).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachePolicy {
    /// `no-store`: pages and private data.
    Private,
    /// `no-cache`: static file whose name does not change; the browser must revalidate.
    Revalidate,
    /// One year, immutable: file whose name contains a content hash.
    Immutable,
}

/// `<name>.<22-char base64url hash>.<ext>` as produced by cargo-leptos `hash-files`.
pub fn is_hashed_asset_name(file_name: &str) -> bool {
    let parts: Vec<&str> = file_name.split('.').collect();
    if parts.len() < 3 {
        return false;
    }
    let hash = parts[parts.len() - 2];
    hash.len() == 22 && hash.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub fn cache_policy(path: &str, status: StatusCode) -> CachePolicy {
    if !is_static_path(path) {
        return CachePolicy::Private;
    }
    let name = path.rsplit('/').next().unwrap_or("");
    if path.starts_with("/pkg/")
        && is_hashed_asset_name(name)
        && (status.is_success() || status == StatusCode::NOT_MODIFIED)
    {
        CachePolicy::Immutable
    } else {
        // favicon, event-visual.css, unhashed /pkg files, 404s
        CachePolicy::Revalidate
    }
}

fn origin_host(origin: &str) -> Option<&str> {
    let rest = origin.split_once("://")?.1;
    Some(rest.split('/').next().unwrap_or(rest))
}

/// Yêu cầu GHI (không phải GET/HEAD/OPTIONS) có đến từ trang web khác không? (chống CSRF)
///
/// - Trình duyệt hiện đại luôn gửi `Sec-Fetch-Site`: chỉ chấp nhận `same-origin` và `none`.
/// - Nếu thiếu, so `Origin` với `Host` (hoặc `X-Forwarded-Host` khi chạy sau proxy).
/// - Công cụ dòng lệnh (curl...) không gửi các tiêu đề này và không mang cookie của trình duyệt, nên được cho qua.
pub fn is_cross_site(
    method: &Method,
    sec_fetch_site: Option<&str>,
    origin: Option<&str>,
    host: Option<&str>,
    forwarded_host: Option<&str>,
) -> bool {
    if *method == Method::GET || *method == Method::HEAD || *method == Method::OPTIONS {
        return false;
    }
    if let Some(site) = sec_fetch_site {
        return !(site == "same-origin" || site == "none");
    }
    match origin {
        None => false,
        Some(o) => match origin_host(o) {
            None => true, // "null" và các giá trị lạ
            Some(oh) => {
                let same = |h: Option<&str>| h.map(|h| h.eq_ignore_ascii_case(oh)).unwrap_or(false);
                !(same(host) || same(forwarded_host))
            }
        },
    }
}

fn set(headers: &mut HeaderMap, name: &'static str, value: &str) {
    if let Ok(v) = HeaderValue::from_str(value) {
        headers.insert(HeaderName::from_static(name), v);
    }
}

/// `hsts`: send Strict-Transport-Security (false when the request came to a loopback Host over plain http).
pub fn apply_headers(headers: &mut HeaderMap, cfg: &SecurityConfig, policy: CachePolicy, hsts: bool) {
    set(headers, "x-content-type-options", "nosniff");
    set(headers, "x-frame-options", "DENY");
    set(headers, "referrer-policy", "same-origin");
    set(
        headers,
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
    );
    set(headers, "cross-origin-opener-policy", "same-origin");
    set(headers, "cross-origin-resource-policy", "same-origin");
    set(headers, "x-robots-tag", "noindex, nofollow");

    match cfg.csp {
        CspMode::Off => {}
        CspMode::ReportOnly => set(headers, "content-security-policy-report-only", &csp_policy(cfg.dev_websocket)),
        CspMode::Enforce => set(headers, "content-security-policy", &csp_policy(cfg.dev_websocket)),
    }
    if hsts {
        set(headers, "strict-transport-security", "max-age=31536000; includeSubDomains");
    }
    // Trang và dữ liệu riêng tư không được lưu cache (nút Back sau khi đăng xuất không được hiện lại trang cũ).
    // Cache-Control do handler đặt sẵn thì giữ nguyên.
    let value = match policy {
        CachePolicy::Private => "no-store",
        CachePolicy::Revalidate => "no-cache",
        CachePolicy::Immutable => "public, max-age=31536000, immutable",
    };
    headers
        .entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static(value));
}

fn text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

/// Lớp ngoài cùng: chặn yêu cầu ghi từ trang khác, rồi gắn tiêu đề bảo mật vào mọi phản hồi.
pub async fn security_layer(request: Request, next: Next) -> Response {
    let cfg = config();
    let path = request.uri().path().to_string();
    let hsts = !is_loopback_host(request.headers().get(header::HOST).and_then(|v| v.to_str().ok()));

    let blocked = {
        let h = request.headers();
        is_cross_site(
            request.method(),
            text(h, "sec-fetch-site"),
            text(h, "origin"),
            text(h, "host"),
            text(h, "x-forwarded-host"),
        )
    };
    if blocked {
        let mut response =
            (StatusCode::FORBIDDEN, "Yêu cầu bị từ chối: nguồn gốc không hợp lệ.").into_response();
        apply_headers(response.headers_mut(), cfg, CachePolicy::Private, hsts);
        return response;
    }

    let mut response = next.run(request).await;
    let policy = cache_policy(&path, response.status());
    apply_headers(response.headers_mut(), cfg, policy, hsts);
    // Cả phản hồi lỗi (404/401/500) cũng nhúng được cùng origin, để khung xem PDF hiện câu báo thay cho
    // "từ chối kết nối" (L026).
    if is_embeddable_pdf_path(&path) {
        relax_for_embedded_pdf(response.headers_mut(), cfg);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(csp: CspMode, dev: bool) -> SecurityConfig {
        SecurityConfig { csp, dev_websocket: dev }
    }

    #[test]
    fn loopback_host_detection() {
        for h in ["localhost", "localhost:3000", "127.0.0.1:3000", "[::1]:3000", "LOCALHOST", "::1", " 127.0.0.1 "] {
            assert!(is_loopback_host(Some(h)), "{h}");
        }
        for h in ["tech-gop-new-55hr.onrender.com", "127.0.0.1.evil.com", "localhost.evil.com", "evil.com:127", "[::2]:3000", ""] {
            assert!(!is_loopback_host(Some(h)), "{h}");
        }
        assert!(!is_loopback_host(None));
    }

    #[test]
    fn fixed_config_is_report_only() {
        let c = SecurityConfig::fixed();
        assert_eq!(c.csp, CspMode::ReportOnly);
        assert_eq!(c.dev_websocket, cfg!(debug_assertions));
    }

    #[test]
    fn csp_blocks_foreign_origins_and_framing() {
        let p = csp_policy(false);
        for needle in [
            "default-src 'self'",
            "object-src 'none'",
            "base-uri 'self'",
            "form-action 'self'",
            "frame-ancestors 'none'",
            "connect-src 'self'",
            "'wasm-unsafe-eval'",
        ] {
            assert!(p.contains(needle), "thiếu {needle}");
        }
        assert!(!p.contains('*'), "không được dùng ký tự đại diện");
        // Chỉ cho phép hai origin Google Fonts cần thiết cho giao diện Event Visual.
        assert!(p.contains("https://fonts.googleapis.com"));
        assert!(p.contains("https://fonts.gstatic.com"));
        assert!(!p.contains("http://"));
    }

    #[test]
    fn only_the_two_event_pdf_paths_may_be_framed() {
        assert!(is_embeddable_pdf_path("/events/12/pdf"));
        assert!(is_embeddable_pdf_path("/events/12/layout-pdf"));
        assert!(is_embeddable_pdf_path("/ho-so/tep/1AbCdEfGhIjKl"));
        for p in ["/ho-so", "/ho-so/8", "/ho-so/tep/", "/ho-so/tep/a/b", "/ho-so/tep/short", "/ho-so/them"] {
            assert!(!is_embeddable_pdf_path(p), "{p}");
        }
        for p in ["/events/pdf", "/events//pdf", "/events/x/pdf", "/events/12/pdf/", "/events/12", "/events/12/stage", "/export/equipment", "/events/12/xem-beo", "/events/1/2/pdf"] {
            assert!(!is_embeddable_pdf_path(p), "{p}");
        }
    }

    #[test]
    fn embedded_pdf_headers_allow_same_origin_frames_only() {
        let c = cfg(CspMode::Enforce, false);
        let mut h = HeaderMap::new();
        apply_headers(&mut h, &c, CachePolicy::Private, false);
        relax_for_embedded_pdf(&mut h, &c);
        assert_eq!(h["x-frame-options"], "SAMEORIGIN");
        let csp = h["content-security-policy"].to_str().unwrap();
        assert!(csp.contains("frame-ancestors 'self'") && !csp.contains("frame-ancestors 'none'"));
        assert!(csp.contains("object-src 'self'"));
        assert!(csp.contains("default-src 'self'") && !csp.contains('*'));
    }

    #[test]
    fn dev_websocket_only_outside_production() {
        assert!(csp_policy(true).contains("ws://127.0.0.1:3001"));
        assert!(!csp_policy(false).contains("ws://"));
    }

    #[test]
    fn headers_follow_the_config() {
        let mut h = HeaderMap::new();
        apply_headers(&mut h, &cfg(CspMode::Enforce, false), CachePolicy::Private, true);
        assert_eq!(h["x-content-type-options"], "nosniff");
        assert_eq!(h["x-frame-options"], "DENY");
        assert_eq!(h["cache-control"], "no-store");
        assert!(h.contains_key("content-security-policy"));
        assert!(!h.contains_key("content-security-policy-report-only"));
        assert!(h["strict-transport-security"].to_str().unwrap().starts_with("max-age="));

        let mut report = HeaderMap::new();
        apply_headers(&mut report, &cfg(CspMode::ReportOnly, true), CachePolicy::Private, false);
        assert!(report.contains_key("content-security-policy-report-only"));
        assert!(!report.contains_key("content-security-policy"));
        assert!(!report.contains_key("strict-transport-security"));

        let mut off = HeaderMap::new();
        apply_headers(&mut off, &cfg(CspMode::Off, true), CachePolicy::Private, false);
        assert!(!off.contains_key("content-security-policy"));
        assert!(!off.contains_key("content-security-policy-report-only"));
        assert!(off.contains_key("x-frame-options")); // các tiêu đề khác vẫn luôn có
    }

    #[test]
    fn static_files_stay_cacheable() {
        let mut h = HeaderMap::new();
        apply_headers(&mut h, &cfg(CspMode::ReportOnly, false), CachePolicy::Revalidate, false);
        assert_eq!(h["cache-control"], "no-cache");

        // Cache-Control có sẵn thì không bị ghi đè
        let mut keep = HeaderMap::new();
        keep.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=5"));
        apply_headers(&mut keep, &cfg(CspMode::Off, false), CachePolicy::Private, false);
        assert_eq!(keep["cache-control"], "private, max-age=5");
    }

    #[test]
    fn hashed_assets_are_immutable() {
        assert!(is_hashed_asset_name("maintenance_dashboard.AbCdEfGhIjKlMnOpQrStUv.wasm"));
        assert!(is_hashed_asset_name("maintenance_dashboard.yZb17FsXXfOLwlSXMr2ZQg.wasm"));
        assert!(!is_hashed_asset_name("maintenance_dashboard.wasm"));
        assert!(!is_hashed_asset_name("maintenance_dashboard.css"));
        assert!(!is_hashed_asset_name("a.short.js"));
        assert!(!is_hashed_asset_name("x.AbCdEfGhIjKlMnOpQrSt!v.js"));

        let ok = StatusCode::OK;
        let js = "/pkg/maintenance_dashboard.AbCdEfGhIjKlMnOpQrStUv.js";
        assert_eq!(cache_policy(js, ok), CachePolicy::Immutable);
        assert_eq!(cache_policy(js, StatusCode::NOT_MODIFIED), CachePolicy::Immutable);
        assert_eq!(cache_policy(js, StatusCode::NOT_FOUND), CachePolicy::Revalidate);
        assert_eq!(cache_policy("/pkg/maintenance_dashboard.wasm", ok), CachePolicy::Revalidate);
        assert_eq!(cache_policy("/event-visual.css", ok), CachePolicy::Revalidate);
        assert_eq!(cache_policy("/favicon.ico", ok), CachePolicy::Revalidate);
        assert_eq!(cache_policy("/equipment", ok), CachePolicy::Private);

        let mut h = HeaderMap::new();
        apply_headers(&mut h, &cfg(CspMode::Off, false), CachePolicy::Immutable, false);
        assert_eq!(h["cache-control"], "public, max-age=31536000, immutable");
    }

    #[test]
    fn static_paths() {
        assert!(is_static_path("/pkg/app.wasm"));
        assert!(is_static_path("/favicon.ico"));
        assert!(is_static_path("/event-visual.css"));
        assert!(is_static_path("/ho-so.css"));
        assert!(!is_static_path("/ho-so"));
        assert!(!is_static_path("/dashboard"));
        assert!(!is_static_path("/pkgx"));
        assert!(!is_static_path("/export/equipment"));
    }

    #[test]
    fn cross_site_writes_are_blocked() {
        let post = Method::POST;
        // Trình duyệt hiện đại: dựa vào Sec-Fetch-Site
        assert!(is_cross_site(&post, Some("cross-site"), None, Some("app.example"), None));
        assert!(is_cross_site(&post, Some("same-site"), None, Some("app.example"), None));
        assert!(!is_cross_site(&post, Some("same-origin"), None, Some("app.example"), None));
        assert!(!is_cross_site(&post, Some("none"), None, Some("app.example"), None));
        // Không có Sec-Fetch-Site: so Origin với Host
        assert!(!is_cross_site(&post, None, Some("https://app.example"), Some("app.example"), None));
        assert!(is_cross_site(&post, None, Some("https://evil.example"), Some("app.example"), None));
        assert!(is_cross_site(&post, None, Some("null"), Some("app.example"), None));
        assert!(is_cross_site(&post, None, Some("https://app.example:8443"), Some("app.example"), None));
        assert!(!is_cross_site(&post, None, Some("http://127.0.0.1:3000"), Some("127.0.0.1:3000"), None));
        // Sau proxy: Host bị đổi nhưng X-Forwarded-Host giữ tên miền gốc
        assert!(!is_cross_site(&post, None, Some("https://app.example"), Some("internal:8080"), Some("app.example")));
        // Công cụ dòng lệnh không gửi các tiêu đề này
        assert!(!is_cross_site(&post, None, None, Some("app.example"), None));
        // Phương thức chỉ đọc luôn được phép
        assert!(!is_cross_site(&Method::GET, Some("cross-site"), Some("https://evil.example"), None, None));
        assert!(is_cross_site(&Method::DELETE, Some("cross-site"), None, None, None));
    }
}