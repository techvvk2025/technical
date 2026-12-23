-- Bản cập nhật số 1 của nhóm "Bảng dùng chung" (mã nhóm `bang_dung_chung`, Dữ liệu chung). Nhóm mới: file này TẠO BẢNG.
-- Mỗi dòng = một mục, luôn nhớ nguồn và mã. `them` giữ giá trị các cột riêng của danh sách {khóa: chữ}.
-- `tim` = chữ không dấu, chữ thường của các cột "Dùng để tìm". `ngung` = không còn trên Sheet (đánh dấu, không xóa).
-- Không khóa ngoại tới dlc_danh_sach, sheet_sources vì có thể khác database.
CREATE TABLE IF NOT EXISTS dlc_muc (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    danh_sach_id UUID        NOT NULL,
    source_id    UUID        NOT NULL,
    ma           TEXT        NOT NULL,
    ma_cty       TEXT,
    ngay         DATE,
    du_an        TEXT,
    hang_muc     TEXT,
    loai         TEXT,
    ten          TEXT        NOT NULL,
    model        TEXT,
    vi_tri       TEXT,
    them         JSONB       NOT NULL DEFAULT '{}',
    tim          TEXT        NOT NULL DEFAULT '',
    ngung        BOOLEAN     NOT NULL DEFAULT false,
    tao_luc      TIMESTAMPTZ NOT NULL DEFAULT now(),
    sua_luc      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT dlc_muc_moi_nguon_mot_ma UNIQUE (source_id, ma)
);
CREATE INDEX IF NOT EXISTS dlc_muc_danh_sach_ma_idx ON dlc_muc (danh_sach_id, ma, id);

-- Chỉ mục tìm chữ ở giữa (danh sách lớn). Database không cho cài pg_trgm thì bỏ qua: vẫn tìm được, chỉ chậm hơn.
DO $$
BEGIN
    CREATE EXTENSION IF NOT EXISTS pg_trgm;
    CREATE INDEX IF NOT EXISTS dlc_muc_tim_idx ON dlc_muc USING gin (tim gin_trgm_ops);
EXCEPTION WHEN OTHERS THEN
    RAISE NOTICE 'dlc_muc: không tạo được chỉ mục tìm kiếm (%)', SQLERRM;
END $$;
