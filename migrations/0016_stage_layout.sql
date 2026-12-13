-- Sân khấu lệch và số tấm (LỊCH TIỆC).
-- - events.banner: mục "BIỂU NGỮ & PHÔNG MÀN" của phiếu BEO (nguyên văn, rỗng nếu phiếu không có).
-- - events.layout_code: dòng "Layout 4766_667" ở mục SẮP XẾP, đã chuẩn hóa "4766_667" (NULL nếu phiếu không ghi).
-- - event_layouts: file LAYOUT PDF đi kèm phiếu, CHỈ lưu khi phiếu lệch; kèm số đo đọc được từ bản vẽ.
ALTER TABLE events ADD COLUMN IF NOT EXISTS banner TEXT NOT NULL DEFAULT '';
ALTER TABLE events ADD COLUMN IF NOT EXISTS layout_code TEXT;

CREATE TABLE IF NOT EXISTS event_layouts (
    event_id   BIGINT PRIMARY KEY REFERENCES events(id) ON DELETE CASCADE,
    file_name  TEXT             NOT NULL,
    pdf        BYTEA            NOT NULL,
    stage_w    DOUBLE PRECISION,
    stage_l    DOUBLE PRECISION,
    catwalk_w  DOUBLE PRECISION,
    catwalk_l  DOUBLE PRECISION,
    gap_side   TEXT,
    gap_m      DOUBLE PRECISION,
    saved_at   TIMESTAMPTZ      NOT NULL DEFAULT now()
);
