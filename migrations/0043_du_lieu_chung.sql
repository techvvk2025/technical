-- Dữ liệu chung, đợt 1: danh sách do Admin đặt và nguồn Google Sheet của từng danh sách. Các mục (dòng dữ liệu) nằm ở
-- migrations_nhom/bang_dung_chung.
ALTER TABLE sheet_sources DROP CONSTRAINT sheet_sources_kind_check;
ALTER TABLE sheet_sources
    ADD CONSTRAINT sheet_sources_kind_check CHECK (kind IN ('equipment', 'maintenance_log', 'repair_log', 'banquet',
        'energy_dien', 'energy_nuoc_cap', 'energy_w_cafe', 'energy_nuoc_thai', 'common_data'));

-- `cot_them`: cột riêng của danh sách [{key, ten, kieu, bat_buoc, tim, bo}]; `bo` = đã bỏ khỏi danh sách (giữ khóa, không dùng lại).
-- `tim_goc`: khóa các cột gốc "Dùng để tìm".
CREATE TABLE dlc_danh_sach (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ten      TEXT        NOT NULL CHECK (btrim(ten) <> '' AND length(ten) <= 60),
    cot_them JSONB       NOT NULL DEFAULT '[]',
    tim_goc  TEXT[]      NOT NULL,
    tao_luc  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX dlc_danh_sach_ten_key ON dlc_danh_sach (lower(ten));

-- `ghep`: {khóa cột của danh sách: tiêu đề cột trong Sheet}.
CREATE TABLE dlc_nguon (
    source_id    UUID    PRIMARY KEY REFERENCES sheet_sources (id) ON DELETE CASCADE,
    danh_sach_id UUID    NOT NULL REFERENCES dlc_danh_sach (id),
    ghep         JSONB   NOT NULL,
    hai_chieu    BOOLEAN NOT NULL DEFAULT false
);
CREATE INDEX dlc_nguon_danh_sach_idx ON dlc_nguon (danh_sach_id);
