-- Ảnh thiết bị (Bảo trì › Danh sách thiết bị, Chi tiết thiết bị). Chỉ THÊM bảng mới. (0050, 0051 thuộc nhánh xem-thu, tool-qr.)
-- Nối bằng mã thiết bị, không khóa ngoại: bảng thiết bị có thể nằm ở database khác.
CREATE TABLE anh_thiet_bi (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ma       TEXT        NOT NULL,
    du_lieu  BYTEA       NOT NULL CHECK (octet_length(du_lieu) BETWEEN 1 AND 2097152),
    nguoi_id UUID        REFERENCES users (id) ON DELETE SET NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- Đổi hoặc bỏ ảnh chỉ đánh dấu, không xóa
    bo_luc   TIMESTAMPTZ
);
-- Mỗi thiết bị một ảnh đang dùng
CREATE UNIQUE INDEX anh_thiet_bi_ma_idx ON anh_thiet_bi (upper(ma)) WHERE bo_luc IS NULL;

-- Bong bóng thông báo khi app có tính năng mới (người dùng chốt 24/12/2026: "luôn tạo bong bóng thông báo").
-- Mỗi bản có tính năng mới thêm dòng ở file migration của mình; `luc` là lúc bản đó chạy lần đầu.
CREATE TABLE bong_bong_tin (
    id       BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    ung_dung TEXT        NOT NULL,
    noi_dung TEXT        NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now()
);
INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: rê chuột vào thiết bị để xem ảnh, bấm cả dòng để mở chi tiết.'),
    ('events', 'Mới: mở Lịch tiệc là vào Tổng quan trước.');
