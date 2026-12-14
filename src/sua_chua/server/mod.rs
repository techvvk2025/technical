//! Mã chỉ chạy trên server của app Sửa chữa.

pub mod auth;
pub mod google;
pub mod http;
pub mod repo;
pub mod service;
pub mod store;
pub mod sync;
#[cfg(test)]
mod fake;
#[cfg(test)]
mod tests;
