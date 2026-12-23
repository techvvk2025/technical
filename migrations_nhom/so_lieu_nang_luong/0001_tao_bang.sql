-- Bản cập nhật số 1 của nhóm "Số liệu năng lượng" (mã nhóm `so_lieu_nang_luong`, app Năng Lượng). Nhóm mới: file này TẠO BẢNG.
-- Mỗi dòng = một ngày của một file Google Sheet. `so` giữ các cột số theo đúng thứ tự khai ở src/nang_luong/cot.rs
-- (NULL = ô trống hoặc không phải số). Không khóa ngoại tới sheet_sources vì có thể khác database.
CREATE TABLE IF NOT EXISTS nang_luong_ngay (
    id         UUID               PRIMARY KEY DEFAULT gen_random_uuid(),
    source_id  UUID               NOT NULL,
    loai       TEXT               NOT NULL,
    ngay       DATE               NOT NULL,
    su_kien    TEXT               NOT NULL DEFAULT '',
    nguoi_nhap TEXT               NOT NULL DEFAULT '',
    so         DOUBLE PRECISION[] NOT NULL,
    ghi_luc    TIMESTAMPTZ        NOT NULL DEFAULT now(),
    CONSTRAINT nang_luong_ngay_moi_ngay_mot_dong UNIQUE (source_id, loai, ngay)
);
CREATE INDEX IF NOT EXISTS nang_luong_ngay_loai_ngay_idx ON nang_luong_ngay (loai, ngay);
