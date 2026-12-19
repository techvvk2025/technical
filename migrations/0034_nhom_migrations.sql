-- Mục D, khung 1: bản cập nhật cấu trúc theo nhóm dữ liệu (thư mục migrations_nhom/<mã nhóm>/NNNN_ten.sql).
-- Mỗi database (chính và phụ) ghi các bản cập nhật nhóm đã chạy trên nó vào bảng này; database phụ được app tạo bảng
-- khi cần (cùng câu lệnh, src/server/databases/group_migrations.rs `TABLE_SQL`). Từ bản 0034, migrations/ chỉ dùng cho
-- phần điều khiển: không nhắc tới bảng của nhóm có thư mục trong migrations_nhom/ (test kiểm).
CREATE TABLE IF NOT EXISTS _nhom_migrations (
    nhom     TEXT        NOT NULL,
    version  BIGINT      NOT NULL,
    ten      TEXT        NOT NULL,
    checksum TEXT        NOT NULL,
    chay_luc TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (nhom, version)
);
