//! Mã chỉ chạy trên server của Hồ sơ kỹ thuật.

pub mod auth;
pub mod google;
pub mod http;
pub mod service;
pub mod store;
#[cfg(test)]
mod fake;
