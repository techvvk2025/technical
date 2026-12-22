-- Tách quyền MAINTENANCE REQUIRED (QT14, docs/giao-dien/quan-tri.md): "Xử lý yêu cầu sửa chữa" (suachua.handle) thành
-- Nhận sửa + 7 dòng Kết quả; "Xem" thêm dòng Chi tiết. Chỉ thêm dòng: chép công tắc, vai trò, bộ phận và ngoại lệ của quyền
-- cũ; dòng đã có thì giữ nguyên (ON CONFLICT DO NOTHING).
-- 7 dòng Kết quả thêm Người theo dõi (add_viewer): trước đây người được giao phiếu vẫn ghi được mọi kết quả mà không cần
-- quyền này, chép y nguyên thì họ mất việc đang làm được.
INSERT INTO feature_settings (feature_key, enabled, allowed_roles, allowed_departments, updated_by, updated_at)
SELECT m.new_key, s.enabled,
       CASE WHEN m.add_viewer AND NOT 'VIEWER' = ANY(s.allowed_roles) THEN array_append(s.allowed_roles, 'VIEWER') ELSE s.allowed_roles END,
       s.allowed_departments, s.updated_by, now()
FROM feature_settings s
JOIN (VALUES ('suachua.view', 'suachua.detail', false),
             ('suachua.handle', 'suachua.claim', false),
             ('suachua.handle', 'suachua.result_done', true),
             ('suachua.handle', 'suachua.result_monitoring', true),
             ('suachua.handle', 'suachua.result_vendor', true),
             ('suachua.handle', 'suachua.result_parts', true),
             ('suachua.handle', 'suachua.result_need_info', true),
             ('suachua.handle', 'suachua.result_not_done', true),
             ('suachua.handle', 'suachua.result_scrap', true)) AS m(old_key, new_key, add_viewer)
  ON s.feature_key = m.old_key
ON CONFLICT (feature_key) DO NOTHING;

INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason, updated_by, updated_at)
SELECT m.new_key, o.user_id, o.mode, o.reason, o.updated_by, now()
FROM feature_user_overrides o
JOIN (VALUES ('suachua.view', 'suachua.detail', false),
             ('suachua.handle', 'suachua.claim', false),
             ('suachua.handle', 'suachua.result_done', true),
             ('suachua.handle', 'suachua.result_monitoring', true),
             ('suachua.handle', 'suachua.result_vendor', true),
             ('suachua.handle', 'suachua.result_parts', true),
             ('suachua.handle', 'suachua.result_need_info', true),
             ('suachua.handle', 'suachua.result_not_done', true),
             ('suachua.handle', 'suachua.result_scrap', true)) AS m(old_key, new_key, add_viewer)
  ON o.feature_key = m.old_key
ON CONFLICT (feature_key, user_id) DO NOTHING;
