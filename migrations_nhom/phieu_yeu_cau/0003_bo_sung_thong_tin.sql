-- Bản cập nhật số 3 của nhóm Phiếu yêu cầu: bỏ bước "Xác nhận thông tin" (sua-chua.md mục 4). "Cần bổ sung thông tin"
-- thành một lựa chọn trong Kết quả sửa chữa; người báo gửi lại form "Bổ sung thông tin" thì dòng thời gian ghi loại
-- SUPPLEMENT. Dữ liệu cũ không đổi (sự kiện CONFIRM, REJECT, cột confirm_status giữ nguyên).
ALTER TABLE facility_repair_events DROP CONSTRAINT facility_repair_events_kind_check;
ALTER TABLE facility_repair_events ADD CONSTRAINT facility_repair_events_kind_check CHECK (kind IN
    ('REPORT', 'CLAIM', 'RELEASE', 'NOTE', 'DONE', 'CONFIRM', 'NEED_INFO', 'REJECT', 'PARTS', 'VENDOR', 'NOT_DONE',
     'SCRAP_PROPOSE', 'SCRAP_APPROVE', 'SCRAP_DENY', 'PHOTO', 'IMPORT', 'SUPPLEMENT'));
