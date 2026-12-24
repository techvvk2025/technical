//! Load errors (spec I4/J4, Tuấn msg 20922): only an Admin sees them; everyone else gets an empty area.
//! Use `errors_visible(user).await` inside the `Err` arm of a `Suspend`, then `LoadError`/`CardLoadError`.

use leptos::prelude::*;

use crate::api::auth::CurrentUser;
use crate::components::equipment_table::ErrorNotice;
use crate::components::ui::CardError;
use crate::state::UserContext;

/// Lỗi của hàm máy chủ thành câu tiếng Việt cho người dùng (dùng ở mọi trang, không hiện nguyên văn lỗi của trình duyệt).
pub fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        ServerFnError::Request(_) => "Mất kết nối với máy chủ. Kiểm tra mạng rồi bấm Thử lại.".to_string(),
        _ => "Máy chủ chưa trả lời được. Hãy tải lại trang.".to_string(),
    }
}

/// Who sees load errors: only an Admin. A failed or missing user counts as "not an Admin".
pub fn sees_errors(user: &Result<Option<CurrentUser>, ServerFnError>) -> bool {
    matches!(user, Ok(Some(u)) if u.is_admin())
}

/// For the `Err` arm inside an async `Suspend`: awaits the app-wide user Resource (already loaded by the shell).
/// Take `user = expect_context::<UserContext>()` in the component body, never inside the async block.
pub async fn errors_visible(user: UserContext) -> bool {
    sees_errors(&user.0.await)
}

/// Page/section load error: the `ErrorNotice` frame for an Admin, nothing for anyone else.
#[component]
pub fn LoadError(show: bool, title: &'static str, #[prop(into)] message: String) -> impl IntoView {
    show.then(|| view! { <ErrorNotice title=title message=message /> })
}

/// Card body error (home cards): `CardError` for an Admin, nothing for anyone else (the card frame stays).
#[component]
pub fn CardLoadError(show: bool, #[prop(optional, into)] message: Option<String>) -> impl IntoView {
    show.then(|| view! { <CardError message=message.unwrap_or_else(|| "Không tải được".to_string()) /> })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(role: &str) -> Result<Option<CurrentUser>, ServerFnError> {
        Ok(Some(CurrentUser {
            username: "u".into(),
            full_name: "U".into(),
            role: role.into(),
            must_change_password: false, card_order: Vec::new(), season_off: false, xem_thu: false,
        }))
    }

    #[test]
    fn network_errors_are_shown_in_vietnamese() {
        assert_eq!(err_text(&ServerFnError::new("Mã tiệc không hợp lệ.")), "Mã tiệc không hợp lệ.");
        for e in [ServerFnError::Request("TypeError: Load failed".into()), ServerFnError::Deserialization("expected value".into()), ServerFnError::Response("x".into())] {
            let t = err_text(&e);
            assert!(!t.contains("TypeError") && !t.contains("error") && !t.contains("expected"), "{t}");
        }
    }

    #[test]
    fn only_admin_sees_errors() {
        assert!(sees_errors(&user("ADMIN")));
        assert!(!sees_errors(&user("EDITOR")));
        assert!(!sees_errors(&user("VIEWER")));
        assert!(!sees_errors(&Ok(None)));
        assert!(!sees_errors(&Err(ServerFnError::new("x"))));
    }
}
