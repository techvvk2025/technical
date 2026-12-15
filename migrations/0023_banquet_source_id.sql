-- TASK-148: each Banquet source only replaces its own rows.
-- NULL = row written before this version (or by an older app version): source unknown, replaced by the next Banquet sync.
ALTER TABLE banquet_events ADD COLUMN IF NOT EXISTS source_id UUID;
CREATE INDEX IF NOT EXISTS banquet_events_source_idx ON banquet_events (source_id);
