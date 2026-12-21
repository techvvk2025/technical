-- Bản cập nhật số 3 của nhóm Tiệc: chữ của ô 14 "Thực đơn", ô 16 "Thức uống", ô 18 "Sắp xếp", ô 20 "Hình thức phục vụ"
-- của phiếu BEO (CHECKS-CC-DC, cách tính theo món / thức uống / bàn, task-ccdc-cai-dat.md 21/12/2026).
-- NULL = phiếu quét trước bản này (quét lại mail thì có chữ).
ALTER TABLE events ADD COLUMN IF NOT EXISTS menu_text TEXT;
ALTER TABLE events ADD COLUMN IF NOT EXISTS drinks_text TEXT;
ALTER TABLE events ADD COLUMN IF NOT EXISTS arrangement_text TEXT;
ALTER TABLE events ADD COLUMN IF NOT EXISTS service_text TEXT;
