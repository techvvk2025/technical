-- Bản cập nhật số 5 của nhóm Phiếu yêu cầu (sua-chua.md mục 2 và "Người dùng chốt 22/12/2026"). Dữ liệu cũ không đổi.
-- - facility_repair_parts.have: ô "Đã có" ở cửa sổ Thêm vật tư.
-- - vendor_reply, vendor_date: cửa sổ Cập nhật nhà thầu (trên Sheet ghi chung vào cột phản hồi kỹ thuật, không thêm cột Sheet).
-- - assigned_by: người giao phiếu cho người theo dõi (claimed_by = người được giao). Trống = tự nhận sửa.
-- - Trạng thái PENDING_APPROVAL = "Chờ duyệt · <kết quả>": kết quả của người được giao nằm ở pending_result tới khi được duyệt.
-- - facility_repair_photos: loại ảnh UPDATE (ảnh kèm lần cập nhật vật tư / nhà thầu / lỗi mới), event_id = dòng thời gian chứa ảnh.
-- - Dòng thời gian: ASSIGN, PENDING, APPROVE, RETURN, PARTS_OK, VENDOR_OK, REOPEN (lỗi mới khi đang theo dõi); ghi chú tối đa 2000 ký tự.
-- Cột trỏ tới tài khoản không có khóa ngoại (B1 a); event_id không có khóa ngoại để chuyển database không phụ thuộc thứ tự bảng.
ALTER TABLE facility_repair_parts ADD COLUMN have BOOLEAN NOT NULL DEFAULT false;

ALTER TABLE facility_repairs
    ADD COLUMN vendor_reply   TEXT,
    ADD COLUMN vendor_date    DATE,
    ADD COLUMN assigned_by    UUID,
    ADD COLUMN pending_result JSONB,
    ADD COLUMN pending_by     UUID;

ALTER TABLE facility_repairs DROP CONSTRAINT facility_repairs_status_check;
ALTER TABLE facility_repairs DROP CONSTRAINT facility_repairs_claim_check;
ALTER TABLE facility_repairs
    ADD CONSTRAINT facility_repairs_status_check CHECK (status IN
        ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'MONITORING', 'PENDING_APPROVAL', 'DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED')),
    ADD CONSTRAINT facility_repairs_claim_check CHECK (
        (status = 'OPEN' AND claimed_by IS NULL AND claimed_at IS NULL)
        OR (status IN ('IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'MONITORING', 'PENDING_APPROVAL')
            AND claimed_by IS NOT NULL AND claimed_at IS NOT NULL)
        OR (status IN ('DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED') AND done_by IS NOT NULL AND done_at IS NOT NULL)
    ),
    ADD CONSTRAINT facility_repairs_pending_check CHECK (status <> 'PENDING_APPROVAL' OR (pending_result IS NOT NULL AND pending_by IS NOT NULL)),
    ADD CONSTRAINT facility_repairs_vendor_check CHECK (vendor_reply IS NULL OR char_length(vendor_reply) <= 1000);

DROP INDEX facility_repairs_one_active_key;
CREATE UNIQUE INDEX facility_repairs_one_active_key ON facility_repairs (equipment_id)
    WHERE equipment_id IS NOT NULL
      AND status IN ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'MONITORING', 'PENDING_APPROVAL');

ALTER TABLE facility_repair_photos ADD COLUMN event_id UUID;
ALTER TABLE facility_repair_photos DROP CONSTRAINT facility_repair_photos_stage_check;
ALTER TABLE facility_repair_photos
    ADD CONSTRAINT facility_repair_photos_stage_check CHECK (stage IN ('REQUEST', 'RESULT', 'UPDATE')),
    ADD CONSTRAINT facility_repair_photos_event_check CHECK ((stage = 'UPDATE') = (event_id IS NOT NULL));

ALTER TABLE facility_repair_events DROP CONSTRAINT facility_repair_events_note_check;
ALTER TABLE facility_repair_events ADD CONSTRAINT facility_repair_events_note_check CHECK (note IS NULL OR char_length(note) <= 2000);
ALTER TABLE facility_repair_events DROP CONSTRAINT facility_repair_events_kind_check;
ALTER TABLE facility_repair_events ADD CONSTRAINT facility_repair_events_kind_check CHECK (kind IN
    ('REPORT', 'CLAIM', 'RELEASE', 'NOTE', 'DONE', 'CONFIRM', 'NEED_INFO', 'REJECT', 'PARTS', 'VENDOR', 'NOT_DONE',
     'SCRAP_PROPOSE', 'SCRAP_APPROVE', 'SCRAP_DENY', 'PHOTO', 'IMPORT', 'SUPPLEMENT', 'MONITOR', 'AUTO_DONE',
     'ASSIGN', 'PENDING', 'APPROVE', 'RETURN', 'PARTS_OK', 'VENDOR_OK', 'REOPEN'));
