-- "Thêm lần bảo trì" mở cho Người theo dõi (người dùng yêu cầu 20/12/2026, nhắc lại 23/12/2026, read.md L041).
-- Chỉ thêm vai trò; công tắc, bộ phận và ngoại lệ từng người đã đặt giữ nguyên.
UPDATE feature_settings
SET allowed_roles = array_append(allowed_roles, 'VIEWER'), updated_at = now()
WHERE feature_key = 'maintenance.history_add' AND NOT 'VIEWER' = ANY (allowed_roles);
