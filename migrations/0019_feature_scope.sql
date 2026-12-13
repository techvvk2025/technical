-- Phân quyền theo bộ phận và ngoại lệ theo người cho từng tính năng.
--  * allowed_departments: NULL = mọi bộ phận; danh sách = chỉ các bộ phận này (người chưa có bộ phận không bị lọc theo cột này).
--  * feature_user_overrides: ngoại lệ theo người, SHOW = luôn hiện, HIDE = luôn ẩn, bắt buộc có lý do.
ALTER TABLE feature_settings ADD COLUMN allowed_departments UUID[];

CREATE TABLE feature_user_overrides (
    feature_key TEXT        NOT NULL,
    user_id     UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    mode        TEXT        NOT NULL,
    reason      TEXT        NOT NULL,
    updated_by  UUID        REFERENCES users (id) ON DELETE SET NULL,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (feature_key, user_id),
    CONSTRAINT feature_user_overrides_mode_check CHECK (mode IN ('SHOW', 'HIDE')),
    CONSTRAINT feature_user_overrides_reason_check CHECK (char_length(btrim(reason)) BETWEEN 1 AND 200)
);

CREATE INDEX feature_user_overrides_user_idx ON feature_user_overrides (user_id);
