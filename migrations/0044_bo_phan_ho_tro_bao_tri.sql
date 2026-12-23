-- Bộ phận có người được chọn ở ô "Người hỗ trợ" của form Bảo trì thiết bị. NULL = theo Bộ phận kỹ thuật.
ALTER TABLE facility_repair_settings ADD COLUMN support_department_id UUID REFERENCES departments (id) ON DELETE SET NULL;
