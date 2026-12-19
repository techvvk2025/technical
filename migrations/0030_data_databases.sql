-- Quản trị › Nguồn dữ liệu › Cài đặt › C. Database: extra Postgres databases (only ADDS a table).
-- The main database is DATABASE_URL and is NOT a row here.
-- `url` is a SECRET (contains the password): it is never selected into any API response, never logged,
-- never written to the change log. Stored without encryption (decision 17/12/2026).
CREATE TABLE data_databases (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name         TEXT        NOT NULL,
    url          TEXT        NOT NULL,
    host         TEXT        NOT NULL,
    port         INTEGER     NOT NULL DEFAULT 5432,
    db_name      TEXT        NOT NULL,
    provider     TEXT        NOT NULL,
    added_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    added_by     UUID        REFERENCES users (id) ON DELETE SET NULL,
    last_ok_at   TIMESTAMPTZ,
    last_error   TEXT,
    error_since  TIMESTAMPTZ,
    used_bytes   BIGINT,
    limit_bytes  BIGINT,
    scanned_at   TIMESTAMPTZ,
    CONSTRAINT data_databases_name_check CHECK (btrim(name) <> '')
);
-- Same server + same database name = the same database (the Neon "-pooler" host is folded by the server code).
CREATE UNIQUE INDEX data_databases_target_uq ON data_databases (lower(host), port, lower(db_name));
CREATE UNIQUE INDEX data_databases_name_uq ON data_databases (lower(btrim(name)));
