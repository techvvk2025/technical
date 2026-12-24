-- "Xem thử như…" (người dùng yêu cầu 23/12/2026): phiên của Admin đang xem như tài khoản nào. NULL = xem bình thường.
-- Trong lúc xem thử, `session::lookup` trả tài khoản này và máy chủ chặn mọi thao tác ghi (src/server/auth/xem_thu.rs).
ALTER TABLE sessions ADD COLUMN xem_thu_id UUID REFERENCES users (id) ON DELETE SET NULL;
