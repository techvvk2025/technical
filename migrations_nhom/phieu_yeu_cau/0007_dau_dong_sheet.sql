-- Google Sheet không có cột MÃ YÊU CẦU (người dùng chọn 1c, 22/12/2026: không thêm cột nào): app nhận dòng theo nội dung.
-- Mỗi phiếu giữ mọi "dấu" (thời điểm, bộ phận, người yêu cầu, hạng mục, mô tả) mà dòng của nó từng có trên Sheet.
ALTER TABLE facility_repairs ADD COLUMN sheet_keys TEXT[] NOT NULL DEFAULT '{}';
