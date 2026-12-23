-- Tách quyền theo trang và form phụ, thêm quyền Xuất file (docs/giao-dien/quan-tri.md, "Cài đặt ứng dụng"): MAINTENANCE
-- REQUIRED thêm Tổng quan; Lịch tiệc và Hồ sơ đủ trang, form phụ. Chỉ thêm dòng: chép công tắc, vai trò, bộ phận và ngoại
-- lệ của quyền cũ; dòng đã có thì giữ nguyên (ON CONFLICT DO NOTHING).
INSERT INTO feature_settings (feature_key, enabled, allowed_roles, allowed_departments, updated_by, updated_at)
SELECT m.new_key, s.enabled, s.allowed_roles, s.allowed_departments, s.updated_by, now()
FROM feature_settings s
JOIN (VALUES ('suachua.view', 'suachua.overview'),
             ('events.week', 'events.overview'),
             ('events.week', 'events.month'),
             ('events.week', 'events.export'),
             ('events.match', 'events.match_pick'),
             ('events.ccdc', 'events.ccdc_edit'),
             ('hoso.view', 'hoso.overview'),
             ('hoso.view', 'hoso.detail'),
             ('hoso.view', 'hoso.guide'),
             ('hoso.view', 'hoso.export'),
             ('hoso.add', 'hoso.add_new'),
             ('hoso.add', 'hoso.guide_add')) AS m(old_key, new_key)
  ON s.feature_key = m.old_key
ON CONFLICT (feature_key) DO NOTHING;

INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason, updated_by, updated_at)
SELECT m.new_key, o.user_id, o.mode, o.reason, o.updated_by, now()
FROM feature_user_overrides o
JOIN (VALUES ('suachua.view', 'suachua.overview'),
             ('events.week', 'events.overview'),
             ('events.week', 'events.month'),
             ('events.week', 'events.export'),
             ('events.match', 'events.match_pick'),
             ('events.ccdc', 'events.ccdc_edit'),
             ('hoso.view', 'hoso.overview'),
             ('hoso.view', 'hoso.detail'),
             ('hoso.view', 'hoso.guide'),
             ('hoso.view', 'hoso.export'),
             ('hoso.add', 'hoso.add_new'),
             ('hoso.add', 'hoso.guide_add')) AS m(old_key, new_key)
  ON o.feature_key = m.old_key
ON CONFLICT (feature_key, user_id) DO NOTHING;

-- "Xem phiếu BEO / layout" và "Tải phiếu BEO / layout" thay quyền xuất PDF cũ. Quyền cũ không có dòng trong Cài đặt ứng
-- dụng nên app vẫn bỏ qua công tắc, vai trò, ngoại lệ đã lưu và chỉ dùng giới hạn bộ phận: chép đúng phần đang có hiệu lực.
INSERT INTO feature_settings (feature_key, enabled, allowed_roles, allowed_departments, updated_by, updated_at)
SELECT m.new_key, true, '{ADMIN,EDITOR,VIEWER}', s.allowed_departments, s.updated_by, now()
FROM feature_settings s
CROSS JOIN (VALUES ('events.beo'), ('events.beo_download')) AS m(new_key)
WHERE s.feature_key = 'events.pdf'
ON CONFLICT (feature_key) DO NOTHING;
