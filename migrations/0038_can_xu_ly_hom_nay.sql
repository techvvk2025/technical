-- Trang chủ, ô "Cần xử lý hôm nay": cài đặt dùng chung, chỉ Admin sửa (một dòng duy nhất). Chưa có dòng = dùng mặc định
-- trong code (`src/api/can_xu_ly.rs`). Người dùng chốt 23/12/2026 (docs/giao-dien/tong-quan.md mục 3).
CREATE TABLE home_todo_settings (
    id         SMALLINT    PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    row_count  INTEGER     NOT NULL CHECK (row_count BETWEEN 1 AND 50),
    by_app     BOOLEAN     NOT NULL,
    kinds      TEXT[]      NOT NULL,
    apps_off   TEXT[]      NOT NULL,
    updated_by UUID        REFERENCES users (id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
