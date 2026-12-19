-- Bản cập nhật số 2 của nhóm Tiệc: ô 10 "Khách đảm bảo" và ô 11 "Khách dự phòng" của phiếu BEO (CHECKS-CC-DC).
-- Số khách dùng để tìm dòng Thông số tiêu chuẩn = khách đảm bảo + khách dự phòng. NULL = phiếu chưa ghi hoặc quét
-- trước bản này (quét lại mail thì có số).
ALTER TABLE events ADD COLUMN IF NOT EXISTS guests_guaranteed INTEGER;
ALTER TABLE events ADD COLUMN IF NOT EXISTS guests_reserve INTEGER;
