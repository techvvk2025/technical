-- Năng Lượng: 4 loại nguồn Google Sheet mới (Điện, Nước thủy cục, Điện W Cafe, Nước thải). Bảng số liệu nằm ở
-- migrations_nhom/so_lieu_nang_luong. "Chỉ số điện tòa nhà" chưa chốt tên cột nên chưa có loại nguồn.
ALTER TABLE sheet_sources DROP CONSTRAINT sheet_sources_kind_check;
ALTER TABLE sheet_sources
    ADD CONSTRAINT sheet_sources_kind_check CHECK (kind IN ('equipment', 'maintenance_log', 'repair_log', 'banquet',
        'energy_dien', 'energy_nuoc_cap', 'energy_w_cafe', 'energy_nuoc_thai'));
