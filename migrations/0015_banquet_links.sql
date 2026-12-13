-- Cặp ghim thủ công giữa một tiệc Banquet và một phiếu BEO (do quản trị viên xác nhận / đổi phiếu).
-- Tiệc Banquet nhận diện bằng khóa văn bản (ngày|giờ|sảnh|tên) vì bảng banquet_events bị nạp lại mỗi lần đồng bộ.
-- Không có cặp ghim thì hệ thống tự ghép theo điểm khớp (trên 80%), xem src/event_visual/server/matching.rs.
CREATE TABLE banquet_event_links (
    banquet_key TEXT PRIMARY KEY,
    event_id    BIGINT NOT NULL UNIQUE REFERENCES events(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
