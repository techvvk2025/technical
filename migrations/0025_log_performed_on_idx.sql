-- Speeds up "earliest year with data" (period select, api/period.rs) and the date-range read of
-- auto_plan::load_devices (WHERE performed_on BETWEEN ..). Add-only (migration rules).
CREATE INDEX IF NOT EXISTS maintenance_log_entries_performed_idx ON maintenance_log_entries (performed_on);
