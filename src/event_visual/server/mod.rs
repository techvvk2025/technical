//! Mã chỉ chạy trên server.

pub mod auth;
pub mod doc_lai;
pub mod don_file;
pub mod events;
pub mod mail;
pub mod mail_settings;
//pub mod baotri; bỏ coment vì chưa viết xong, nếu muốn viết thì bỏ comment
pub mod banquet;
pub mod matching;
pub mod parties;
pub mod stage_info;
pub mod summary;
pub mod tong_quan;
pub mod xuat_file;
use leptos::prelude::ServerFnError;
use sqlx::PgPool;
use std::fmt::Display;

/// Pool of the data group "tiec" (events, event_layouts, banquet_events, banquet_event_links, processed_mails): the
/// main database, or the database the group was moved to (Cài đặt › D). For READING; writes take `writer()`.
pub fn pool() -> PgPool {
    crate::server::databases::routing::pool("tiec")
}

/// Main database (accounts, `server_settings` with the mail settings, change log).
pub fn main_pool() -> PgPool {
    crate::server::db::pool().clone()
}

/// Permission to write the group "tiec"; refused while the group is being moved (read-only).
pub fn writer() -> Result<crate::server::databases::routing::Writer, ServerFnError> {
    crate::server::databases::routing::writer("tiec").map_err(ServerFnError::new)
}

/// Ghi log chi tiết, chỉ trả thông báo chung cho người dùng (không lộ chi tiết nội bộ).
pub fn internal(e: impl Display) -> ServerFnError {
    tracing::error!("lỗi nội bộ: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}
pub mod ccdc;
