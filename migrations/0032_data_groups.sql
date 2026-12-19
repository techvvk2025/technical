-- Cài đặt › D. Cài đặt database cho dữ liệu: tên nhóm dữ liệu người dùng đổi (nút ✎).
-- Danh mục nhóm (mã, tên gốc, bảng) nằm trong code: `GROUPS` ở src/api/databases.rs. Bảng này chỉ giữ nhóm ĐÃ ĐỔI TÊN;
-- "Về tên gốc" xóa dòng. Chỉ thêm bảng mới.
CREATE TABLE data_groups (
    code       TEXT        PRIMARY KEY,
    name       TEXT        NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_by UUID        REFERENCES users (id) ON DELETE SET NULL,
    CONSTRAINT data_groups_name_check CHECK (btrim(name) <> '')
);
CREATE UNIQUE INDEX data_groups_name_uq ON data_groups (lower(btrim(name)));
