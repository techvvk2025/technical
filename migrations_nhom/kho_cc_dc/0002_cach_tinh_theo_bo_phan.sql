-- Bản cập nhật số 2 của nhóm "Kho CC-DC cho sự kiện" (task docs/giao-dien/task-ccdc-cai-dat.md, 21/12/2026):
-- cách tính theo bộ phận. Không cột nào ở đây ra Google Sheet, Excel, PDF; `an_id`, `thiet_bi_id`, `tu_khoa_id` là cột ẩn.
-- `bo_phan` là mã bộ phận (departments.code ở database chính, không khóa ngoại vì có thể khác database).

-- 3.1: danh sách loại sự kiện chung (bo_phan = '') + loại riêng của từng bộ phận (chỉ bộ phận đó thấy).
CREATE TABLE IF NOT EXISTS ccdc_loai_su_kien (
    an_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ten        TEXT        NOT NULL,
    bo_phan    TEXT        NOT NULL DEFAULT '',
    stt        INTEGER     NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ccdc_loai_su_kien_ten_check CHECK (btrim(ten) <> '' AND char_length(ten) <= 120)
);
CREATE UNIQUE INDEX IF NOT EXISTS ccdc_loai_su_kien_uq ON ccdc_loai_su_kien (bo_phan, lower(btrim(ten)));
-- Loại sự kiện đã nhập ở Thông số tiêu chuẩn thành loại chung (không phân biệt hoa thường).
INSERT INTO ccdc_loai_su_kien (ten, bo_phan, stt)
SELECT DISTINCT ON (lower(btrim(loai_su_kien))) btrim(loai_su_kien), '', 0
FROM ccdc_tieu_chuan
ORDER BY lower(btrim(loai_su_kien)), loai_su_kien
ON CONFLICT DO NOTHING;

-- 3.2: cách tính mặc định của bộ phận; từng thiết bị đổi được (NULL = theo mặc định của bộ phận).
-- tieu_chuan = bảng tiêu chuẩn · khach = theo khách · ban = theo bàn · mon = theo món · thuc_uong = theo thức uống.
CREATE TABLE IF NOT EXISTS ccdc_bo_phan_cach_tinh (
    bo_phan    TEXT        PRIMARY KEY,
    cach_tinh  TEXT        NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ccdc_bo_phan_cach_tinh_check CHECK (cach_tinh IN ('tieu_chuan', 'khach', 'ban', 'mon', 'thuc_uong'))
);
ALTER TABLE ccdc_thiet_bi ADD COLUMN IF NOT EXISTS cach_tinh TEXT;
ALTER TABLE ccdc_thiet_bi ADD CONSTRAINT ccdc_thiet_bi_cach_tinh_check
    CHECK (cach_tinh IS NULL OR cach_tinh IN ('tieu_chuan', 'khach', 'ban', 'mon', 'thuc_uong'));

-- 3.3 b, c: hệ số theo khách / theo bàn, khác được theo loại sự kiện (loai_su_kien = '' : mọi loại sự kiện).
CREATE TABLE IF NOT EXISTS ccdc_he_so (
    an_id        UUID             PRIMARY KEY DEFAULT gen_random_uuid(),
    thiet_bi_id  UUID             NOT NULL REFERENCES ccdc_thiet_bi (an_id) ON DELETE CASCADE,
    loai_su_kien TEXT             NOT NULL DEFAULT '',
    he_so        DOUBLE PRECISION NOT NULL,
    CONSTRAINT ccdc_he_so_check CHECK (he_so >= 0 AND he_so <= 1000)
);
CREATE UNIQUE INDEX IF NOT EXISTS ccdc_he_so_uq ON ccdc_he_so (thiet_bi_id, lower(btrim(loai_su_kien)));

-- 3.3 d, e (4a): bảng từ khóa món (ô 14 Thực đơn) và từ khóa thức uống (ô 16 Thức uống) của từng bộ phận.
-- Mỗi từ khóa gắn một hoặc nhiều dụng cụ và số lượng; theo_ban = món chia (5a: tính theo bàn khi "chia món tại bàn").
CREATE TABLE IF NOT EXISTS ccdc_tu_khoa (
    an_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    bo_phan    TEXT        NOT NULL,
    loai       TEXT        NOT NULL,
    tu_khoa    TEXT        NOT NULL,
    stt        INTEGER     NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ccdc_tu_khoa_loai_check CHECK (loai IN ('mon', 'thuc_uong')),
    CONSTRAINT ccdc_tu_khoa_chu_check CHECK (btrim(tu_khoa) <> '' AND char_length(tu_khoa) <= 80)
);
CREATE UNIQUE INDEX IF NOT EXISTS ccdc_tu_khoa_uq ON ccdc_tu_khoa (bo_phan, loai, lower(btrim(tu_khoa)));

CREATE TABLE IF NOT EXISTS ccdc_tu_khoa_dung_cu (
    tu_khoa_id  UUID    NOT NULL REFERENCES ccdc_tu_khoa (an_id) ON DELETE CASCADE,
    thiet_bi_id UUID    NOT NULL REFERENCES ccdc_thiet_bi (an_id) ON DELETE RESTRICT,
    so_luong    INTEGER NOT NULL,
    theo_ban    BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (tu_khoa_id, thiet_bi_id),
    CONSTRAINT ccdc_tu_khoa_dung_cu_check CHECK (so_luong >= 0 AND so_luong <= 1000)
);
