use axum::http::{header, HeaderMap};

use super::session::SESSION_DAYS;

pub const COOKIE_NAME: &str = "md_session";

fn is_valid_token(token: &str) -> bool {
    token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Lấy chuỗi phiên từ header Cookie của yêu cầu.
pub fn session_token(headers: &HeaderMap) -> Option<String> {
    for value in headers.get_all(header::COOKIE) {
        let Ok(text) = value.to_str() else { continue };
        for part in text.split(';') {
            if let Some((name, val)) = part.trim().split_once('=') {
                if name == COOKIE_NAME && is_valid_token(val) {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

/// Secure flag: always, except when the request Host is this machine (plain http on localhost) - TASK-219.
fn secure_flag(host: Option<&str>) -> &'static str {
    if crate::server::security::is_loopback_host(host) {
        ""
    } else {
        "; Secure"
    }
}

pub fn session_cookie(token: &str, host: Option<&str>) -> String {
    format!(
        "{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}{}",
        SESSION_DAYS * 86_400,
        secure_flag(host)
    )
}

pub fn clear_cookie(host: Option<&str>) -> String {
    format!("{COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}", secure_flag(host))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn headers(cookie: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
        h
    }

    #[test]
    fn finds_session_among_other_cookies() {
        let token = "a".repeat(64);
        let h = headers(&format!("theme=dark; {COOKIE_NAME}={token}; other=1"));
        assert_eq!(session_token(&h), Some(token));
    }

    #[test]
    fn rejects_malformed_tokens() {
        assert_eq!(session_token(&headers(&format!("{COOKIE_NAME}=abc"))), None);
        assert_eq!(session_token(&headers(&format!("{COOKIE_NAME}={}", "z".repeat(64)))), None);
        assert_eq!(session_token(&HeaderMap::new()), None);
    }

    #[test]
    fn cookie_is_http_only() {
        let c = session_cookie(&"a".repeat(64), Some("app.example"));
        assert!(c.contains("HttpOnly") && c.contains("SameSite=Lax") && c.contains("Path=/"));
        assert!(clear_cookie(Some("app.example")).contains("Max-Age=0"));
    }

    #[test]
    fn secure_flag_follows_the_host() {
        let t = "a".repeat(64);
        for h in [Some("tech-gop-new-55hr.onrender.com"), Some("127.0.0.1.evil.com"), None] {
            assert!(session_cookie(&t, h).ends_with("; Secure"), "{h:?}");
            assert!(clear_cookie(h).ends_with("; Secure"), "{h:?}");
        }
        for h in ["localhost:3000", "127.0.0.1:3000", "[::1]:3000"] {
            assert!(!session_cookie(&t, Some(h)).contains("Secure"), "{h}");
            assert!(!clear_cookie(Some(h)).contains("Secure"), "{h}");
        }
    }
}