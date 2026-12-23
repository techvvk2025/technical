-- Hồ sơ / Hướng dẫn vận hành: bấm Lưu là xong ngay, file nằm tạm ở đây tới khi bộ lập lịch đưa lên Google Drive và ghi Sheet.
-- Lên Drive xong thì xóa nội dung file khỏi database (tep = NULL).
CREATE TABLE ho_so_cho_ghi (
    id            UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    phan          TEXT        NOT NULL CHECK (phan IN ('HO_SO', 'HUONG_DAN')),
    -- Các ô của form
    yeu_cau       JSONB       NOT NULL,
    ten           TEXT        NOT NULL,
    ten_file      TEXT        NOT NULL,
    tep           BYTEA,
    -- Đã lên Drive nhưng chưa ghi được Sheet: lần sau không tải lên nữa
    drive_id      TEXT,
    drive_ten     TEXT,
    trang_thai    TEXT        NOT NULL DEFAULT 'CHO' CHECK (trang_thai IN ('CHO', 'XONG', 'BO')),
    loi           TEXT        NOT NULL DEFAULT '',
    so_lan        INT         NOT NULL DEFAULT 0,
    -- NULL = đã thử đủ số lần, chờ người bấm Thử lại
    lan_sau       TIMESTAMPTZ DEFAULT now(),
    nguoi         UUID        REFERENCES users (id) ON DELETE SET NULL,
    ten_dang_nhap TEXT        NOT NULL DEFAULT '',
    luc           TIMESTAMPTZ NOT NULL DEFAULT now(),
    xong_luc      TIMESTAMPTZ
);
CREATE INDEX ho_so_cho_ghi_dang_cho ON ho_so_cho_ghi (lan_sau) WHERE trang_thai = 'CHO';
