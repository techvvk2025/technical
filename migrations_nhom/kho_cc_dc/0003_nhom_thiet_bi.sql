-- Bản cập nhật số 3 của nhóm "Kho CC-DC cho sự kiện" (ô 13 Nhóm thiết bị, người dùng chọn 1a 2b 3a 4a, 22/12/2026;
-- docs/giao-dien/task-ccdc-cai-dat.md mục cuối).
-- 1a: nhóm dùng chung Nhóm thiết bị của Danh sách thiết bị (bảng equipment_groups thuộc nhóm dữ liệu `thiet_bi`, có thể
--     ở database khác): `nhom_id` = equipment_groups.id, KHÔNG khóa ngoại.
-- 2b: mỗi nhóm có phần mã nhóm trong ID thiết bị (thay `CH` tạm); đổi ID chỉ khi admin xác nhận (app làm, không ở đây).
-- 3a: kiểu đếm A/B đặt theo nhóm. Thiết bị chưa có nhóm là kiểu B. Cột cũ `ccdc_thiet_bi.kieu_dem` không còn dùng.
-- Không cột nào ở đây ra Google Sheet, Excel, PDF.

CREATE TABLE IF NOT EXISTS ccdc_nhom (
    nhom_id    UUID        PRIMARY KEY,
    ma         TEXT        NOT NULL,
    kieu_dem   TEXT        NOT NULL DEFAULT 'B',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- `CH` dành cho thiết bị chưa có nhóm
    CONSTRAINT ccdc_nhom_ma_check CHECK (ma ~ '^[A-Z0-9]{1,8}$' AND ma <> 'CH'),
    CONSTRAINT ccdc_nhom_kieu_check CHECK (kieu_dem IN ('A', 'B'))
);
CREATE UNIQUE INDEX IF NOT EXISTS ccdc_nhom_ma_uq ON ccdc_nhom (ma);

ALTER TABLE ccdc_thiet_bi ADD COLUMN IF NOT EXISTS nhom_id UUID;
