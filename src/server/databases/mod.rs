//! Quản trị › Nguồn dữ liệu › Cài đặt › C. Database (đợt 1 của mục C, D).
//!
//! Extra Postgres databases kept in `data_databases` (migration 0030). The main database is `DATABASE_URL` and is
//! never a row. A database URL is a SECRET (it holds the password): it is only read in `store.rs`, never returned to a
//! browser, never logged, never written to the change log.
//!
//! - `url.rs`   : read and check a `postgresql://…` address, provider name, "same database" test (pure, tested).
//! - `probe.rs` : connect once and read version, used size and (when the server tells) the size limit.
//! - `store.rs` : list / add / rename / delete / check, change log.
//! - `groups.rs`: names and sizes of the data groups (section D).
//! - `routing.rs`: which database each group lives on; pool for reading, write gate (đợt 3).
//! - `transfer.rs`: "Chuyển dữ liệu", old copy, restart recovery (đợt 4).
//! - `group_migrations.rs`: structure updates per group (`migrations_nhom/`, khung 1).
//! - `checks.rs`: dữ liệu lệch (B8), lần tự chạy bị bỏ qua (E3) để báo ở mục D.
//! - `lookup.rs`: bản sao tra cứu thiết bị, tên người từ database chính (Phần 2, khung 2.1).

pub mod checks;
pub mod group_migrations;
pub mod groups;
pub mod lookup;
pub mod probe;
pub mod routing;
pub mod store;
pub mod transfer;
pub mod url;

#[cfg(test)]
mod phan2_tests;
