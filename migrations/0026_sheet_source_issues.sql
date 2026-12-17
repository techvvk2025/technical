-- Last sync/check problems per Google Sheet source (TASK-182). Additive only:
-- new columns have DEFAULT/NULL, new table; an older build ignores all of it.
ALTER TABLE sheet_sources
    ADD COLUMN fail_streak  INTEGER     NOT NULL DEFAULT 0,
    ADD COLUMN fail_since   TIMESTAMPTZ,
    ADD COLUMN header_match JSONB,
    ADD COLUMN sheet_gid    BIGINT;

CREATE TABLE sheet_source_issues (
    id         BIGSERIAL   PRIMARY KEY,
    source_id  UUID        NOT NULL REFERENCES sheet_sources (id) ON DELETE CASCADE,
    run_kind   TEXT        NOT NULL,
    run_auto   BOOLEAN     NOT NULL DEFAULT FALSE,
    run_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    level      TEXT        NOT NULL,
    row_no     INTEGER     NOT NULL DEFAULT 0,  -- 0 = whole source
    cell       TEXT,
    content    TEXT,
    message    TEXT        NOT NULL,
    code       TEXT        NOT NULL DEFAULT 'other',
    CONSTRAINT sheet_source_issues_run_kind_check CHECK (run_kind IN ('sync', 'check')),
    CONSTRAINT sheet_source_issues_level_check    CHECK (level IN ('ERROR', 'WARNING')),
    CONSTRAINT sheet_source_issues_content_check  CHECK (content IS NULL OR char_length(content) <= 200)
);
CREATE INDEX sheet_source_issues_source_idx ON sheet_source_issues (source_id, run_kind);
