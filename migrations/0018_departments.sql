-- Bộ phận (phòng ban) và trưởng bộ phận. Mỗi người thuộc tối đa MỘT bộ phận (được để trống); mỗi bộ phận có thể có nhiều trưởng.
CREATE TABLE departments (
    id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT        NOT NULL,
    code        TEXT        NOT NULL,
    description TEXT        NOT NULL DEFAULT '',
    color       TEXT        NOT NULL DEFAULT '#38bdf8',
    is_active   BOOLEAN     NOT NULL DEFAULT TRUE,
    sort_order  INTEGER     NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT departments_name_check  CHECK (btrim(name) <> '' AND length(name) <= 60),
    CONSTRAINT departments_code_check  CHECK (code ~ '^[A-Z0-9_]{1,12}$'),
    CONSTRAINT departments_color_check CHECK (color ~ '^#[0-9a-fA-F]{6}$'),
    CONSTRAINT departments_desc_check  CHECK (length(description) <= 200)
);
-- Tên và mã không trùng (không phân biệt hoa thường)
CREATE UNIQUE INDEX departments_name_uq ON departments (lower(name));
CREATE UNIQUE INDEX departments_code_uq ON departments (upper(code));

-- Xóa bộ phận chỉ khi không còn thành viên: khóa ngoại RESTRICT chặn ở tầng cơ sở dữ liệu
ALTER TABLE users
    ADD COLUMN department_id      UUID    REFERENCES departments (id) ON DELETE RESTRICT,
    ADD COLUMN is_department_head BOOLEAN NOT NULL DEFAULT FALSE,
    -- Chỉ người đã có bộ phận mới được làm trưởng; trưởng bộ phận phải từ Người quản trị (EDITOR) trở lên
    ADD CONSTRAINT users_head_needs_department CHECK (NOT is_department_head OR department_id IS NOT NULL),
    ADD CONSTRAINT users_head_needs_role       CHECK (NOT is_department_head OR role IN ('ADMIN', 'EDITOR'));
CREATE INDEX users_department_idx ON users (department_id) WHERE department_id IS NOT NULL;
