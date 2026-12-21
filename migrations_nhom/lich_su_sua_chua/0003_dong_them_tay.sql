-- Bản cập nhật số 3 của nhóm Lịch sử sửa chữa (mã `lich_su_sua_chua`): "Thêm lần sửa chữa" (người dùng chọn 1b 2a 3a 4a).
-- `origin` cho biết dòng từ đâu: 'sheet' = đồng bộ từ Google Sheet (mọi dòng có sẵn), 'manual' = thêm tay trong app.
-- Dòng thêm tay chỉ lưu trong app, không ghi lên Google Sheet; dấu vân tay của nó là 'manual:<uuid>' nên lần đồng bộ
-- Sheet (chỉ thêm / sửa theo dấu vân tay, không xóa) không bao giờ đụng tới. Chỉ dòng 'manual' xóa được trong app.
-- `created_by` = người thêm (tài khoản ở database chính; không có khóa ngoại vì nhóm có thể ở database khác).
ALTER TABLE repair_log_entries ADD COLUMN IF NOT EXISTS origin TEXT NOT NULL DEFAULT 'sheet';
ALTER TABLE repair_log_entries ADD COLUMN IF NOT EXISTS created_by UUID;
ALTER TABLE repair_log_entries DROP CONSTRAINT IF EXISTS repair_log_entries_origin_check;
ALTER TABLE repair_log_entries ADD CONSTRAINT repair_log_entries_origin_check CHECK (origin IN ('sheet', 'manual'));
