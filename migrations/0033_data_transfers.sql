-- Cài đặt › D. Cài đặt database cho dữ liệu, đợt 3 + 4: nhóm dữ liệu nằm ở database nào, và các lần "Chuyển dữ liệu".
-- Danh mục nhóm (mã, bảng) nằm trong code: `GROUPS` ở src/api/databases.rs. Chỉ thêm bảng mới.

-- Nhóm KHÔNG có dòng ở đây = nằm ở database chính, không có bản cũ.
-- database_id NULL = database chính. old_kept = bản cũ còn giữ ở old_database_id (NULL = database chính) cho đến khi
-- người dùng bấm "Đã kiểm tra, xóa bản cũ". Database đang giữ một nhóm (hoặc bản cũ) không xóa được khỏi mục C.
CREATE TABLE data_group_locations (
    code            TEXT        PRIMARY KEY,
    database_id     UUID        REFERENCES data_databases (id) ON DELETE RESTRICT,
    old_kept        BOOLEAN     NOT NULL DEFAULT FALSE,
    old_database_id UUID        REFERENCES data_databases (id) ON DELETE RESTRICT,
    transfer_id     UUID,
    moved_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    moved_by        UUID        REFERENCES users (id) ON DELETE SET NULL,
    CONSTRAINT data_group_locations_old_check CHECK (old_kept OR old_database_id IS NULL)
);

-- Mỗi lần bấm "Bắt đầu chuyển" / "Thử lại" là một dòng. Việc chép chạy ở máy chủ; dòng này là tiến độ hộp
-- "Đang chuyển dữ liệu". Máy chủ khởi động lại khi còn dòng 'running' thì dòng đó thành 'failed' (nhóm vẫn ở database cũ).
-- from/to: NULL = database chính; tên database lúc chuyển giữ trong from_name/to_name. error_text không chứa địa chỉ database.
CREATE TABLE data_transfers (
    id               UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    -- thứ tự bấm (hai lần trong cùng một tích tắc vẫn phân biệt được lần sau)
    n                BIGINT      GENERATED ALWAYS AS IDENTITY,
    group_code       TEXT        NOT NULL,
    from_database_id UUID,
    to_database_id   UUID,
    from_name        TEXT        NOT NULL,
    to_name          TEXT        NOT NULL,
    status           TEXT        NOT NULL DEFAULT 'running',
    step             TEXT        NOT NULL DEFAULT 'copy',
    attempt          INTEGER     NOT NULL DEFAULT 1,
    rows_total       BIGINT      NOT NULL DEFAULT 0,
    rows_done        BIGINT      NOT NULL DEFAULT 0,
    bytes            BIGINT      NOT NULL DEFAULT 0,
    missing          JSONB       NOT NULL DEFAULT '[]',
    error_code       TEXT,
    error_text       TEXT,
    -- target_ready: database đích đã có bảng do lần chuyển này tạo / đã kiểm là trống (bản chép dở phải xóa khi lỗi);
    -- cleaned: bản chép dở đã xóa.
    target_ready     BOOLEAN     NOT NULL DEFAULT FALSE,
    cleaned          BOOLEAN     NOT NULL DEFAULT FALSE,
    started_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at      TIMESTAMPTZ,
    started_by       UUID        REFERENCES users (id) ON DELETE SET NULL,
    CONSTRAINT data_transfers_status_check CHECK (status IN ('running', 'done', 'failed')),
    CONSTRAINT data_transfers_step_check CHECK (step IN ('copy', 'verify', 'switch', 'end'))
);
-- Mỗi nhóm chỉ một lần chuyển đang chạy.
CREATE UNIQUE INDEX data_transfers_running_uq ON data_transfers (group_code) WHERE status = 'running';
CREATE INDEX data_transfers_group_idx ON data_transfers (group_code, n DESC);
