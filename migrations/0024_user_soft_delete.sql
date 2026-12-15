-- TASK-152: xóa tài khoản = xóa mềm. Dòng users được giữ để lịch sử (khóa ngoại, nhật ký chỉ-thêm) vẫn trỏ đúng người.
ALTER TABLE users
    ADD COLUMN deleted_at       TIMESTAMPTZ,
    ADD COLUMN deleted_username TEXT,
    -- Tài khoản đã xóa không bao giờ được hoạt động lại (chặn cả bản code cũ "mở khóa")
    ADD CONSTRAINT users_deleted_inactive CHECK (deleted_at IS NULL OR NOT is_active);
