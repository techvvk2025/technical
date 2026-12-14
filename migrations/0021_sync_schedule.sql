-- Đồng bộ định kỳ: Admin đặt chu kỳ cho từng nguồn Google Sheet (NULL = tắt, chỉ đồng bộ khi bấm nút).
-- Bộ lập lịch nền của máy chủ đọc các cột này; kết quả lần chạy gần nhất được ghi lại để hiện cho Admin.
ALTER TABLE sheet_sources
    ADD COLUMN sync_interval_minutes INTEGER,
    ADD COLUMN last_sync_at          TIMESTAMPTZ,
    ADD COLUMN last_sync_ok          BOOLEAN,
    ADD COLUMN last_sync_message     TEXT,
    ADD COLUMN last_sync_auto        BOOLEAN NOT NULL DEFAULT false,
    ADD CONSTRAINT sheet_sources_interval_check CHECK (sync_interval_minutes IS NULL OR sync_interval_minutes BETWEEN 5 AND 10080);

CREATE INDEX sheet_sources_due_idx ON sheet_sources (last_sync_at) WHERE is_active AND sync_interval_minutes IS NOT NULL;
