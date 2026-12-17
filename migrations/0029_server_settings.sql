-- TASK-218: settings of the servers the app talks to (one row per kind; today only 'mail'). Only ADDS a table.
-- `secret` is the mailbox password: never selected into any API response, never logged, never put in the change log.
CREATE TABLE server_settings (
    kind               TEXT        PRIMARY KEY,
    config             JSONB       NOT NULL,
    secret             TEXT,
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_by         UUID        REFERENCES users (id) ON DELETE SET NULL,
    last_check_at      TIMESTAMPTZ,
    last_check_ok      BOOLEAN,
    last_check_message TEXT,
    CONSTRAINT server_settings_kind_check CHECK (kind IN ('mail'))
);
