-- Dữ liệu chung đợt 3: nguồn "Hai chiều" ghi ngược lên Google Sheet qua hàng chờ sẵn có của Bảo trì.
-- `khoa` của Dữ liệu chung = "<nguồn>|<khóa cột>|<mã>" vì một mã có thể nằm ở nhiều nguồn và phân biệt chữ hoa, chữ thường.
ALTER TABLE sheet_cho_ghi DROP CONSTRAINT sheet_cho_ghi_kind_check;
ALTER TABLE sheet_cho_ghi ADD CONSTRAINT sheet_cho_ghi_kind_check CHECK (kind IN ('equipment', 'maintenance_log', 'common_data'));
CREATE INDEX sheet_cho_ghi_dlc ON sheet_cho_ghi (source_id) WHERE kind = 'common_data' AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT');
