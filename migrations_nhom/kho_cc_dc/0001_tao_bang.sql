-- Bản cập nhật số 1 của nhóm "Kho CC-DC cho sự kiện" (mã nhóm `kho_cc_dc`, app Lịch tiệc, thẻ CHECKS-CC-DC).
-- Nhóm mới: bảng chưa có trong migrations/ nên file này TẠO BẢNG (khác file 0001 của tiec, ho_so chỉ là chú thích).
-- Cột `an_id` là cột ẩn (khóa nối dữ liệu): chỉ có trong database của app, không ra Google Sheet, Excel, PDF.
-- `ma` là ID hiển thị theo quy tắc Dữ liệu chung (ví dụ KT-CH-LF-00001), do app tạo sau khi kiểm trùng; giao diện
-- không hiện ID. `bo_phan` là mã bộ phận (departments.code ở database chính, không khóa ngoại vì có thể khác database).

CREATE TABLE IF NOT EXISTS ccdc_thiet_bi (
    an_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ma            TEXT        NOT NULL UNIQUE,
    ten           TEXT        NOT NULL,
    bo_phan       TEXT        NOT NULL,
    -- A = đếm theo số lượng (1 ID cho cả loại), B = đếm theo từng cái
    kieu_dem      TEXT        NOT NULL DEFAULT 'B',
    -- tieu_chuan = số lấy từ Thông số tiêu chuẩn; còn lại = số tấm sân khấu / catwalk app tính từ BEO và layout
    nguon_so      TEXT        NOT NULL DEFAULT 'tieu_chuan',
    co_trong_kho  INTEGER     NOT NULL DEFAULT 0,
    cong_du_phong BOOLEAN     NOT NULL DEFAULT FALSE,
    hien          BOOLEAN     NOT NULL DEFAULT TRUE,
    stt           INTEGER     NOT NULL DEFAULT 0,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ccdc_thiet_bi_ten_check CHECK (btrim(ten) <> '' AND char_length(ten) <= 120),
    CONSTRAINT ccdc_thiet_bi_ma_check CHECK (ma ~ '^[A-Z0-9]{1,12}-[A-Z0-9]{1,8}-[A-Z0-9]{1,12}-[0-9]{5}$'),
    CONSTRAINT ccdc_thiet_bi_kieu_check CHECK (kieu_dem IN ('A', 'B')),
    CONSTRAINT ccdc_thiet_bi_nguon_check CHECK (nguon_so IN ('tieu_chuan', 'san_khau_lon', 'san_khau_nho', 'catwalk_lon', 'catwalk_nho')),
    CONSTRAINT ccdc_thiet_bi_kho_check CHECK (co_trong_kho >= 0)
);

CREATE TABLE IF NOT EXISTS ccdc_tieu_chuan (
    an_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    bo_phan      TEXT        NOT NULL,
    loai_su_kien TEXT        NOT NULL,
    so_line      INTEGER     NOT NULL,
    khach_tu     INTEGER     NOT NULL,
    khach_den    INTEGER     NOT NULL,
    du_phong     INTEGER     NOT NULL DEFAULT 0,
    stt          INTEGER     NOT NULL DEFAULT 0,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ccdc_tieu_chuan_loai_check CHECK (btrim(loai_su_kien) <> '' AND char_length(loai_su_kien) <= 120),
    CONSTRAINT ccdc_tieu_chuan_line_check CHECK (so_line BETWEEN 1 AND 20),
    CONSTRAINT ccdc_tieu_chuan_khach_check CHECK (khach_tu >= 0 AND khach_den >= khach_tu),
    CONSTRAINT ccdc_tieu_chuan_du_phong_check CHECK (du_phong BETWEEN 0 AND 100)
);

CREATE TABLE IF NOT EXISTS ccdc_tieu_chuan_so_luong (
    tieu_chuan_id UUID    NOT NULL REFERENCES ccdc_tieu_chuan (an_id) ON DELETE CASCADE,
    thiet_bi_id   UUID    NOT NULL REFERENCES ccdc_thiet_bi (an_id) ON DELETE RESTRICT,
    so_luong      INTEGER NOT NULL,
    PRIMARY KEY (tieu_chuan_id, thiet_bi_id),
    CONSTRAINT ccdc_so_luong_check CHECK (so_luong >= 0)
);

-- Bảng sảnh – số line (ô 14). GRAND FELIX = 9 line cố định trong code, không nằm trong bảng.
CREATE TABLE IF NOT EXISTS ccdc_sanh (
    an_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ten        TEXT        NOT NULL,
    so_line    INTEGER     NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ccdc_sanh_ten_check CHECK (btrim(ten) <> '' AND char_length(ten) <= 60),
    CONSTRAINT ccdc_sanh_line_check CHECK (so_line BETWEEN 1 AND 20)
);
CREATE UNIQUE INDEX IF NOT EXISTS ccdc_sanh_ten_uq ON ccdc_sanh (upper(btrim(ten)));

-- Bốn dòng tấm sân khấu / catwalk (7a: số tấm app đã tính từ BEO và layout), bộ phận Kỹ thuật (mã KT).
INSERT INTO ccdc_thiet_bi (ma, ten, bo_phan, nguon_so, stt) VALUES
    ('KT-CH-SKT-00001', 'Sân khấu · tấm 1,2×2,4', 'KT', 'san_khau_lon', 1),
    ('KT-CH-SKT-00002', 'Sân khấu · tấm 1,2×1,2', 'KT', 'san_khau_nho', 2),
    ('KT-CH-CT-00001', 'Catwalk · tấm 1,2×2,4', 'KT', 'catwalk_lon', 3),
    ('KT-CH-CT-00002', 'Catwalk · tấm 1,2×1,2', 'KT', 'catwalk_nho', 4)
ON CONFLICT (ma) DO NOTHING;
