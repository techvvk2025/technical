-- Bản cập nhật số 4 của nhóm Tiệc: chữ của ô O13 "CỤ THỂ" của phiếu BEO (số khách set Mặn / set Chay, ví dụ
-- "Set menu mặn - share (x400)"). CHECKS-CC-DC lấy số khách từng set ở đây trước, không có thì theo dòng đầu set
-- của ô O14 Thực đơn (docs/giao-dien/beo-o.md, O13, 21/12/2026).
-- NULL = phiếu quét trước bản này (quét lại mail thì có chữ).
ALTER TABLE events ADD COLUMN IF NOT EXISTS specifics_text TEXT;
