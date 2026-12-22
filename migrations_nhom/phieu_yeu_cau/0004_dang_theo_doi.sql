-- Bản cập nhật số 4 của nhóm Phiếu yêu cầu: kết quả "Đang theo dõi" (sua-chua.md mục 2 và 4).
-- - Trạng thái MONITORING: phiếu vẫn có người nhận, chỉ bộ phận kỹ thuật thấy; còn là phiếu đang xử lý của thiết bị.
-- - follow_until: hạn theo dõi (ngày, giờ Việt Nam). Qua hết ngày này app tự chuyển phiếu sang Hoàn thành (DONE), không báo lại.
-- - Dòng thời gian: MONITOR (ghi kết quả Đang theo dõi), AUTO_DONE (tự chuyển Hoàn thành; không có người làm nên user_id được trống).
-- Dữ liệu cũ không đổi.
ALTER TABLE facility_repairs ADD COLUMN follow_until DATE;

ALTER TABLE facility_repairs DROP CONSTRAINT facility_repairs_status_check;
ALTER TABLE facility_repairs DROP CONSTRAINT facility_repairs_claim_check;
ALTER TABLE facility_repairs
    ADD CONSTRAINT facility_repairs_status_check CHECK (status IN
        ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'MONITORING', 'DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED')),
    ADD CONSTRAINT facility_repairs_claim_check CHECK (
        (status = 'OPEN' AND claimed_by IS NULL AND claimed_at IS NULL)
        OR (status IN ('IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'MONITORING') AND claimed_by IS NOT NULL AND claimed_at IS NOT NULL)
        OR (status IN ('DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED') AND done_by IS NOT NULL AND done_at IS NOT NULL)
    ),
    ADD CONSTRAINT facility_repairs_follow_check CHECK (status <> 'MONITORING' OR follow_until IS NOT NULL);

DROP INDEX facility_repairs_one_active_key;
CREATE UNIQUE INDEX facility_repairs_one_active_key ON facility_repairs (equipment_id)
    WHERE equipment_id IS NOT NULL AND status IN ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'MONITORING');
CREATE INDEX facility_repairs_follow_idx ON facility_repairs (follow_until) WHERE status = 'MONITORING';

ALTER TABLE facility_repair_events ALTER COLUMN user_id DROP NOT NULL;
ALTER TABLE facility_repair_events DROP CONSTRAINT facility_repair_events_kind_check;
ALTER TABLE facility_repair_events ADD CONSTRAINT facility_repair_events_kind_check CHECK (kind IN
    ('REPORT', 'CLAIM', 'RELEASE', 'NOTE', 'DONE', 'CONFIRM', 'NEED_INFO', 'REJECT', 'PARTS', 'VENDOR', 'NOT_DONE',
     'SCRAP_PROPOSE', 'SCRAP_APPROVE', 'SCRAP_DENY', 'PHOTO', 'IMPORT', 'SUPPLEMENT', 'MONITOR', 'AUTO_DONE'));
