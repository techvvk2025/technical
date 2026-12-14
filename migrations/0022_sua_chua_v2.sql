-- Sửa chữa v2: yêu cầu không nhất thiết gắn thiết bị (cửa, bàn...), hạng mục và khu vực do Admin quản lý, bộ phận/người yêu cầu,
-- mức độ Cấp thiết / Kế hoạch tuần / Kế hoạch tháng, bước Kỹ thuật xác nhận, kết quả chi tiết (thiếu vật tư, chờ nhà thầu,
-- không thực hiện, đề xuất hủy), ảnh đính kèm (Google Drive), danh sách vật tư cần mua và cài đặt Google Sheet/Drive riêng.

-- ======================= Hạng mục và khu vực =======================
CREATE TABLE repair_categories (
    id                UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name              TEXT        NOT NULL,
    -- true = bắt buộc nhập vị trí (khu vực và chi tiết) với hạng mục này, kể cả khi có chọn thiết bị
    requires_location BOOLEAN     NOT NULL DEFAULT false,
    sort_order        INTEGER     NOT NULL DEFAULT 0,
    is_active         BOOLEAN     NOT NULL DEFAULT true,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT repair_categories_name_check CHECK (btrim(name) <> '' AND char_length(name) <= 60)
);
CREATE UNIQUE INDEX repair_categories_name_uq ON repair_categories (lower(name));
CREATE TRIGGER repair_categories_set_updated_at BEFORE UPDATE ON repair_categories FOR EACH ROW EXECUTE FUNCTION set_updated_at();
INSERT INTO repair_categories (name, requires_location, sort_order) VALUES
    ('Thiết bị điện', false, 10), ('Thiết bị lạnh', false, 20), ('Thiết bị khác', false, 30),
    ('Cơ sở vật chất', true, 40), ('Nội thất', true, 50), ('Khác', true, 90);

CREATE TABLE repair_areas (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name       TEXT        NOT NULL,
    sort_order INTEGER     NOT NULL DEFAULT 0,
    is_active  BOOLEAN     NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT repair_areas_name_check CHECK (btrim(name) <> '' AND char_length(name) <= 80)
);
CREATE UNIQUE INDEX repair_areas_name_uq ON repair_areas (lower(name));
-- Khởi tạo danh sách khu vực từ vị trí đã có của thiết bị (Admin chỉnh thêm sau trong Cài đặt)
INSERT INTO repair_areas (name)
    SELECT DISTINCT btrim(location) FROM equipment
    WHERE location IS NOT NULL AND btrim(location) <> '' AND char_length(btrim(location)) <= 80
    ON CONFLICT DO NOTHING;

-- ======================= Thiết bị ngưng sử dụng (sau khi duyệt hủy) =======================
ALTER TABLE equipment
    ADD COLUMN out_of_service_at     TIMESTAMPTZ,
    ADD COLUMN out_of_service_reason TEXT;

-- ======================= Yêu cầu sửa chữa =======================
CREATE SEQUENCE facility_repair_code_seq;

ALTER TABLE facility_repairs
    ALTER COLUMN equipment_id DROP NOT NULL,
    ALTER COLUMN reported_by  DROP NOT NULL,
    ADD COLUMN code               TEXT,
    ADD COLUMN category_id        UUID REFERENCES repair_categories (id),
    ADD COLUMN department_id      UUID REFERENCES departments (id) ON DELETE SET NULL,
    ADD COLUMN department_name    TEXT NOT NULL DEFAULT '',
    ADD COLUMN requester_name     TEXT NOT NULL DEFAULT '',
    ADD COLUMN target_name        TEXT NOT NULL DEFAULT '',
    ADD COLUMN area               TEXT NOT NULL DEFAULT '',
    ADD COLUMN location_detail    TEXT NOT NULL DEFAULT '',
    ADD COLUMN quantity           INTEGER NOT NULL DEFAULT 1,
    ADD COLUMN unit               TEXT NOT NULL DEFAULT 'cái',
    -- URGENT = Cấp thiết, WEEKLY = Kế hoạch tuần, MONTHLY = Kế hoạch tháng
    ADD COLUMN priority           TEXT NOT NULL DEFAULT 'WEEKLY',
    -- Kỹ thuật xác nhận thông tin: ACCEPTED, NEED_INFO (cần bổ sung); từ chối thì status = REJECTED
    ADD COLUMN confirm_status     TEXT,
    ADD COLUMN confirmed_by       UUID REFERENCES users (id),
    ADD COLUMN confirmed_at       TIMESTAMPTZ,
    ADD COLUMN confirm_note       TEXT,
    -- Lý do không thực hiện / đề xuất hủy / từ chối
    ADD COLUMN reason             TEXT,
    ADD COLUMN parts_eta          DATE,
    ADD COLUMN scrap_decided_by   UUID REFERENCES users (id),
    ADD COLUMN scrap_decided_at   TIMESTAMPTZ,
    -- Ghi Google Sheet: true = có thay đổi chưa ghi lên Sheet
    ADD COLUMN sheet_dirty        BOOLEAN NOT NULL DEFAULT true,
    ADD COLUMN sheet_synced_at    TIMESTAMPTZ,
    -- Vân tay của dòng nhập từ Sheet cũ (Google Form): nhập lại không nhân đôi
    ADD COLUMN import_fingerprint TEXT,
    -- Đường dẫn ảnh/tệp có sẵn trong dòng Sheet cũ (Google Form): chỉ để hiện lại, không tải về
    ADD COLUMN legacy_links       TEXT;

-- Dữ liệu đã có (v1: luôn gắn thiết bị)
UPDATE facility_repairs r SET
    category_id     = (SELECT id FROM repair_categories WHERE name = 'Thiết bị khác'),
    department_id   = u.department_id,
    department_name = COALESCE((SELECT name FROM departments d WHERE d.id = u.department_id), ''),
    requester_name  = COALESCE(u.full_name, ''),
    target_name     = e.name,
    area            = COALESCE(e.location, ''),
    priority        = CASE WHEN r.severity = 'STOPPED' THEN 'URGENT' ELSE 'WEEKLY' END
FROM equipment e, users u
WHERE e.id = r.equipment_id AND u.id = r.reported_by;

UPDATE facility_repairs r SET code = x.c
FROM (
    SELECT id, 'SC-' || to_char(reported_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY') || '-' || lpad(row_number() OVER (ORDER BY reported_at, id)::text, 6, '0') AS c
    FROM facility_repairs
) x WHERE x.id = r.id;
SELECT setval('facility_repair_code_seq', GREATEST((SELECT count(*) FROM facility_repairs), 1));

ALTER TABLE facility_repairs
    ALTER COLUMN code SET NOT NULL,
    ALTER COLUMN code SET DEFAULT ('SC-' || to_char(now() AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY') || '-' || lpad(nextval('facility_repair_code_seq')::text, 6, '0'));
CREATE UNIQUE INDEX facility_repairs_code_key ON facility_repairs (code);
CREATE UNIQUE INDEX facility_repairs_import_key ON facility_repairs (import_fingerprint) WHERE import_fingerprint IS NOT NULL;

ALTER TABLE facility_repairs DROP CONSTRAINT facility_repairs_status_check;
ALTER TABLE facility_repairs DROP CONSTRAINT facility_repairs_claim_check;
ALTER TABLE facility_repairs
    ADD CONSTRAINT facility_repairs_status_check CHECK (status IN
        ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED')),
    ADD CONSTRAINT facility_repairs_claim_check CHECK (
        (status = 'OPEN' AND claimed_by IS NULL AND claimed_at IS NULL)
        OR (status IN ('IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP') AND claimed_by IS NOT NULL AND claimed_at IS NOT NULL)
        OR (status IN ('DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED') AND done_by IS NOT NULL AND done_at IS NOT NULL)
    ),
    ADD CONSTRAINT facility_repairs_priority_check CHECK (priority IN ('URGENT', 'WEEKLY', 'MONTHLY')),
    ADD CONSTRAINT facility_repairs_confirm_check CHECK (confirm_status IS NULL OR confirm_status IN ('ACCEPTED', 'NEED_INFO')),
    ADD CONSTRAINT facility_repairs_quantity_check CHECK (quantity BETWEEN 1 AND 100000),
    ADD CONSTRAINT facility_repairs_text_check CHECK (
        char_length(department_name) <= 60 AND char_length(requester_name) <= 120 AND char_length(target_name) <= 120
        AND char_length(area) <= 80 AND char_length(location_detail) <= 200 AND char_length(unit) <= 20
        AND (reason IS NULL OR char_length(reason) <= 1000) AND (confirm_note IS NULL OR char_length(confirm_note) <= 1000)
    );

-- Chỉ một yêu cầu ĐANG XỬ LÝ cho mỗi thiết bị (yêu cầu không gắn thiết bị thì không giới hạn)
DROP INDEX facility_repairs_one_active_key;
CREATE UNIQUE INDEX facility_repairs_one_active_key ON facility_repairs (equipment_id)
    WHERE equipment_id IS NOT NULL AND status IN ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP');
DROP INDEX facility_repairs_done_idx;
CREATE INDEX facility_repairs_done_idx ON facility_repairs (done_at DESC) WHERE status IN ('DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED');
CREATE INDEX facility_repairs_dept_idx ON facility_repairs (department_id, reported_at DESC);
CREATE INDEX facility_repairs_dirty_idx ON facility_repairs (updated_at) WHERE sheet_dirty;

ALTER TABLE facility_repair_events DROP CONSTRAINT facility_repair_events_kind_check;
ALTER TABLE facility_repair_events ADD CONSTRAINT facility_repair_events_kind_check CHECK (kind IN
    ('REPORT', 'CLAIM', 'RELEASE', 'NOTE', 'DONE', 'CONFIRM', 'NEED_INFO', 'REJECT', 'PARTS', 'VENDOR', 'NOT_DONE',
     'SCRAP_PROPOSE', 'SCRAP_APPROVE', 'SCRAP_DENY', 'PHOTO', 'IMPORT'));

-- ======================= Vật tư / thiết bị cần mua =======================
CREATE TABLE facility_repair_parts (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    repair_id  UUID        NOT NULL REFERENCES facility_repairs (id) ON DELETE CASCADE,
    kind       TEXT        NOT NULL DEFAULT 'VAT_TU',
    name       TEXT        NOT NULL,
    quantity   INTEGER     NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT facility_repair_parts_kind_check CHECK (kind IN ('VAT_TU', 'THIET_BI')),
    CONSTRAINT facility_repair_parts_name_check CHECK (btrim(name) <> '' AND char_length(name) <= 120),
    CONSTRAINT facility_repair_parts_qty_check  CHECK (quantity BETWEEN 1 AND 100000)
);
CREATE INDEX facility_repair_parts_repair_idx ON facility_repair_parts (repair_id);

-- ======================= Ảnh =======================
-- drive_file_id có giá trị = đã nằm trên Google Drive; chưa có thì ảnh tạm giữ trong pending_data cho tới khi tải lên được.
CREATE TABLE facility_repair_photos (
    id            UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    repair_id     UUID        NOT NULL REFERENCES facility_repairs (id) ON DELETE CASCADE,
    stage         TEXT        NOT NULL,
    file_name     TEXT        NOT NULL,
    mime          TEXT        NOT NULL,
    size_bytes    INTEGER     NOT NULL,
    drive_file_id TEXT,
    pending_data  BYTEA,
    uploaded_by   UUID        REFERENCES users (id),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT facility_repair_photos_stage_check CHECK (stage IN ('REQUEST', 'RESULT')),
    CONSTRAINT facility_repair_photos_where_check CHECK (drive_file_id IS NOT NULL OR pending_data IS NOT NULL),
    CONSTRAINT facility_repair_photos_size_check  CHECK (size_bytes BETWEEN 1 AND 10485760)
);
CREATE INDEX facility_repair_photos_repair_idx ON facility_repair_photos (repair_id, created_at);
CREATE INDEX facility_repair_photos_pending_idx ON facility_repair_photos (created_at) WHERE drive_file_id IS NULL;

-- ======================= Cài đặt Google Sheet / Drive riêng của mục Sửa chữa =======================
CREATE TABLE facility_repair_settings (
    id                    BOOLEAN     PRIMARY KEY DEFAULT true,
    sheet_id              TEXT        NOT NULL DEFAULT '',
    tab_name              TEXT        NOT NULL DEFAULT '',
    header_row            INTEGER     NOT NULL DEFAULT 1,
    folder_id             TEXT        NOT NULL DEFAULT '',
    -- Chu kỳ làm mới Sheet (đọc dòng mới nhập ngoài app, ghi lại dòng đã đổi); NULL = chỉ ghi khi có thay đổi
    sync_interval_minutes INTEGER,
    last_attempt_at       TIMESTAMPTZ,
    last_sync_at          TIMESTAMPTZ,
    last_sync_ok          BOOLEAN,
    last_sync_message     TEXT,
    last_sync_auto        BOOLEAN     NOT NULL DEFAULT false,
    updated_by            UUID        REFERENCES users (id),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT facility_repair_settings_single CHECK (id),
    CONSTRAINT facility_repair_settings_sheet_check CHECK (sheet_id = '' OR sheet_id ~ '^[A-Za-z0-9_-]{20,100}$'),
    CONSTRAINT facility_repair_settings_folder_check CHECK (folder_id = '' OR folder_id ~ '^[A-Za-z0-9_-]{10,100}$'),
    CONSTRAINT facility_repair_settings_tab_check CHECK (char_length(tab_name) <= 100),
    CONSTRAINT facility_repair_settings_header_check CHECK (header_row BETWEEN 1 AND 50),
    CONSTRAINT facility_repair_settings_interval_check CHECK (sync_interval_minutes IS NULL OR sync_interval_minutes BETWEEN 5 AND 10080)
);
INSERT INTO facility_repair_settings (id) VALUES (true);

-- ======================= Chỉ mục tìm thiết bị khi báo hỏng (làm được thì làm) =======================
-- Nếu máy chủ database không cho bật pg_trgm thì bỏ qua: tìm kiếm vẫn chạy, chỉ chậm khi số thiết bị rất lớn.
DO $$
BEGIN
    CREATE EXTENSION IF NOT EXISTS pg_trgm;
    CREATE INDEX IF NOT EXISTS equipment_search_trgm_idx ON equipment USING gin
        ((coalesce(code, '') || ' ' || coalesce(name, '') || ' ' || coalesce(device_code, '')) gin_trgm_ops)
        WHERE deleted_at IS NULL;
EXCEPTION WHEN OTHERS THEN
    RAISE NOTICE 'Bỏ qua chỉ mục trigram: %', SQLERRM;
END $$;
