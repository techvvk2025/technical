-- CHECKS-CC-DC (Lịch tiệc): "Người được sửa" Danh mục thiết bị và Thông số tiêu chuẩn của một bộ phận (9a).
-- Thuộc phần điều khiển (phân quyền) nên ở database chính, nhóm Hệ thống. Admin hoặc trưởng bộ phận chọn người trong
-- chính bộ phận đó; trưởng bộ phận luôn được sửa bộ phận mình (không cần dòng ở đây).
CREATE TABLE ccdc_nguoi_sua (
    user_id       UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    department_id UUID        NOT NULL REFERENCES departments (id) ON DELETE CASCADE,
    added_by      UUID        REFERENCES users (id) ON DELETE SET NULL,
    added_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, department_id)
);
