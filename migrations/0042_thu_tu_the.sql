-- Thứ tự thẻ (Trang chủ, menu) của từng người, đổi ở Quản trị › Tài khoản của tôi. NULL = thứ tự mặc định trong code
-- (`CARD_KEYS`, src/components/nav.rs).
ALTER TABLE users ADD COLUMN thu_tu_the TEXT[];
