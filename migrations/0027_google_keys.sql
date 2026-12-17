-- TASK-215: Google service account keys stored in the main database (only ADDS tables).
-- key_json is a secret: it is never selected into any API response and never logged.
CREATE TABLE google_keys (
    id            UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name          TEXT        NOT NULL,
    client_email  TEXT        NOT NULL,
    key_json      TEXT        NOT NULL,
    is_default    BOOLEAN     NOT NULL DEFAULT false,
    version       INTEGER     NOT NULL DEFAULT 1,
    uploaded_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    uploaded_by   UUID        REFERENCES users (id) ON DELETE SET NULL,
    last_ok_at    TIMESTAMPTZ,
    last_error    TEXT,
    error_since   TIMESTAMPTZ,
    fail_count    INTEGER     NOT NULL DEFAULT 0,
    CONSTRAINT google_keys_name_check CHECK (btrim(name) <> '')
);
CREATE UNIQUE INDEX google_keys_email_uq   ON google_keys (lower(client_email));
-- At most one default key; "exactly one" is kept by the server logic (add/set/delete in one transaction).
CREATE UNIQUE INDEX google_keys_default_uq ON google_keys (is_default) WHERE is_default;

-- key_id NULL (or no row) = the app uses the default key.
CREATE TABLE app_google_keys (
    app        TEXT        PRIMARY KEY,
    key_id     UUID        REFERENCES google_keys (id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT app_google_keys_app_check CHECK (app IN ('maintenance', 'suachua', 'events', 'hoso', 'nangluong', 'common_data'))
);
