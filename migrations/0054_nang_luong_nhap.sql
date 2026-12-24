-- Năng Lượng: nhập, sửa số liệu trong app rồi ghi lên Google Sheet qua hàng chờ chung.
ALTER TABLE sheet_cho_ghi DROP CONSTRAINT sheet_cho_ghi_kind_check;
ALTER TABLE sheet_cho_ghi ADD CONSTRAINT sheet_cho_ghi_kind_check
    CHECK (kind IN ('equipment', 'maintenance_log', 'common_data', 'energy_dien', 'energy_nuoc_cap', 'energy_w_cafe', 'energy_nuoc_thai'));

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('nangluong', 'Mới: thêm ngày, sửa số liệu ngay trong app.'),
    ('maintenance', 'Mới: nút Sửa ở từng dòng thiết bị, ô Mã QR ở Chi tiết thiết bị.');
