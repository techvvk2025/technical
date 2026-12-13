-- Sửa chữa cơ sở: hàng đợi yêu cầu sửa thiết bị. "Nhận sửa" được LƯU (ai nhận, lúc nào) và chỉ một người nhận được.
CREATE TABLE facility_repairs (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    equipment_id UUID        NOT NULL REFERENCES equipment (id),
    description  TEXT        NOT NULL,
    -- USABLE = vẫn dùng được, STOPPED = ngưng hoạt động
    severity     TEXT        NOT NULL DEFAULT 'USABLE',
    -- OPEN = đang hỏng (chờ nhận), IN_PROGRESS = đang sửa, DONE = đã xong
    status       TEXT        NOT NULL DEFAULT 'OPEN',
    reported_by  UUID        NOT NULL REFERENCES users (id),
    reported_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    claimed_by   UUID        REFERENCES users (id),
    claimed_at   TIMESTAMPTZ,
    done_by      UUID        REFERENCES users (id),
    done_at      TIMESTAMPTZ,
    resolution   TEXT,
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT facility_repairs_description_check CHECK (btrim(description) <> '' AND char_length(description) <= 1000),
    CONSTRAINT facility_repairs_severity_check CHECK (severity IN ('USABLE', 'STOPPED')),
    CONSTRAINT facility_repairs_status_check CHECK (status IN ('OPEN', 'IN_PROGRESS', 'DONE')),
    CONSTRAINT facility_repairs_resolution_check CHECK (resolution IS NULL OR char_length(resolution) <= 1000),
    CONSTRAINT facility_repairs_claim_check CHECK (
        (status = 'OPEN' AND claimed_by IS NULL AND claimed_at IS NULL)
        OR (status = 'IN_PROGRESS' AND claimed_by IS NOT NULL AND claimed_at IS NOT NULL)
        OR (status = 'DONE' AND done_by IS NOT NULL AND done_at IS NOT NULL)
    )
);

-- Mỗi thiết bị chỉ có một yêu cầu đang xử lý (chưa xong): báo trùng sẽ bị từ chối
CREATE UNIQUE INDEX facility_repairs_one_active_key ON facility_repairs (equipment_id) WHERE status <> 'DONE';
CREATE INDEX facility_repairs_status_idx ON facility_repairs (status, reported_at);
CREATE INDEX facility_repairs_done_idx ON facility_repairs (done_at DESC) WHERE status = 'DONE';
CREATE INDEX facility_repairs_claimed_idx ON facility_repairs (claimed_by) WHERE claimed_by IS NOT NULL;

CREATE TRIGGER facility_repairs_set_updated_at
    BEFORE UPDATE ON facility_repairs
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Dòng thời gian của từng yêu cầu: chỉ thêm
CREATE TABLE facility_repair_events (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    repair_id  UUID        NOT NULL REFERENCES facility_repairs (id) ON DELETE CASCADE,
    user_id    UUID        NOT NULL REFERENCES users (id),
    kind       TEXT        NOT NULL,
    note       TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT facility_repair_events_kind_check CHECK (kind IN ('REPORT', 'CLAIM', 'RELEASE', 'NOTE', 'DONE')),
    CONSTRAINT facility_repair_events_note_check CHECK (note IS NULL OR char_length(note) <= 1000)
);

CREATE INDEX facility_repair_events_repair_idx ON facility_repair_events (repair_id, created_at);
