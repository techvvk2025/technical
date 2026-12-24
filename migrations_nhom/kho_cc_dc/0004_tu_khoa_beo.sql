-- Bản cập nhật số 4 của nhóm "Kho CC-DC cho sự kiện": từ khóa BEO của nhóm thiết bị (người dùng chốt 4a, 24/12/2026;
-- docs/giao-dien/task-ccdc-cai-dat.md, ý 2b). Rỗng = nhóm không có từ khóa, tính như cũ. Chỉ THÊM cột.
ALTER TABLE ccdc_nhom ADD COLUMN IF NOT EXISTS tu_khoa TEXT[] NOT NULL DEFAULT '{}';
