-- Cài đặt › C. Database: thời gian chờ kết nối (giây) do người dùng sửa, từng database (⋯ → Sửa thời gian chờ).
-- Database thêm vào: cột mới trong data_databases. Database chính: một dòng kind = 'main_database' trong server_settings
-- (config = {"timeout_secs": N}). Chỉ thêm cột và nới điều kiện kind; không đổi dữ liệu có sẵn.
ALTER TABLE data_databases
    ADD COLUMN timeout_secs INTEGER NOT NULL DEFAULT 15,
    ADD CONSTRAINT data_databases_timeout_check CHECK (timeout_secs BETWEEN 5 AND 120);

ALTER TABLE server_settings
    DROP CONSTRAINT server_settings_kind_check,
    ADD CONSTRAINT server_settings_kind_check CHECK (kind IN ('mail', 'main_database'));
