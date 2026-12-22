-- MAINTENANCE REQUIRED: bộ phận kỹ thuật (chọn ở Cài đặt ứng dụng › MAINTENANCE REQUIRED). NULL = chưa chọn: mọi Người
-- quản trị được coi là kỹ thuật như trước. Người dùng chốt 22/12/2026 (docs/giao-dien/sua-chua.md mục 4, câu 5).
ALTER TABLE facility_repair_settings ADD COLUMN technical_department_id UUID REFERENCES departments (id);
