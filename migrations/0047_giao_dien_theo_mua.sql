-- Giao diện theo mùa (người dùng yêu cầu 23/12/2026): Admin chỉnh ở Quản trị › Cài đặt ứng dụng. Chưa có dòng = dùng mặc
-- định trong code (`SEASONS`, src/api/mua.rs). Dòng `chung` chỉ dùng cột `bat`: công tắc cho cả app. Khóa `rieng_…` = ngày lễ Admin tự thêm.
CREATE TABLE mua_trang_tri (
    khoa      TEXT        PRIMARY KEY,
    ten       TEXT        NOT NULL DEFAULT '',
    hang_nam  BOOLEAN     NOT NULL DEFAULT true,
    hinh      TEXT        NOT NULL DEFAULT '',
    bat       BOOLEAN     NOT NULL,
    tu        TEXT        NOT NULL DEFAULT '',
    den       TEXT        NOT NULL DEFAULT '',
    cau       TEXT        NOT NULL DEFAULT '',
    nguoi_sua UUID        REFERENCES users (id) ON DELETE SET NULL,
    sua_luc   TIMESTAMPTZ NOT NULL DEFAULT now()
);
-- Mỗi người tự tắt ở Tài khoản của tôi
ALTER TABLE users ADD COLUMN tat_mua BOOLEAN NOT NULL DEFAULT false;
