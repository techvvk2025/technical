-- App Hồ sơ kỹ thuật: nơi lấy dữ liệu (Google Sheet + thư mục Drive) và nhật ký thêm/gia hạn file.
-- ID Sheet/thư mục do quản trị viên nhập trong Cài đặt → Nguồn dữ liệu; KHÔNG ghi sẵn trong mã nguồn.
CREATE TABLE ho_so_settings (
    id          BOOLEAN     PRIMARY KEY DEFAULT TRUE,
    sheet_id    TEXT        NOT NULL DEFAULT '',
    tab_name    TEXT        NOT NULL DEFAULT 'DANH MỤC HỒ SƠ',
    folder_id   TEXT        NOT NULL DEFAULT '',
    soon_days   INTEGER     NOT NULL DEFAULT 60,
    updated_by  UUID        REFERENCES users (id) ON DELETE SET NULL,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ho_so_settings_single CHECK (id),
    CONSTRAINT ho_so_settings_sheet_check  CHECK (sheet_id = '' OR sheet_id ~ '^[A-Za-z0-9_-]{20,100}$'),
    CONSTRAINT ho_so_settings_folder_check CHECK (folder_id = '' OR folder_id ~ '^[A-Za-z0-9_-]{10,100}$'),
    CONSTRAINT ho_so_settings_tab_check    CHECK (btrim(tab_name) <> '' AND length(tab_name) <= 100),
    CONSTRAINT ho_so_settings_soon_check   CHECK (soon_days BETWEEN 1 AND 365)
);
INSERT INTO ho_so_settings (id) VALUES (TRUE);

-- Nhật ký: ai thêm/gia hạn file nào, lúc nào. Chỉ được thêm mới (dùng lại hàm chặn sửa/xóa của nhật ký tải dữ liệu).
CREATE TABLE ho_so_log (
    id            UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id       UUID,
    username      TEXT        NOT NULL,
    action        TEXT        NOT NULL,
    kind          TEXT        NOT NULL,
    item          TEXT        NOT NULL,
    file_name     TEXT        NOT NULL,
    drive_file_id TEXT        NOT NULL,
    sheet_row     INTEGER     NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ho_so_log_action_check CHECK (action IN ('renew', 'new_item'))
);
CREATE INDEX ho_so_log_created_idx ON ho_so_log (created_at DESC);
CREATE TRIGGER ho_so_log_append_only
    BEFORE UPDATE OR DELETE ON ho_so_log
    FOR EACH ROW EXECUTE FUNCTION forbid_log_changes();
