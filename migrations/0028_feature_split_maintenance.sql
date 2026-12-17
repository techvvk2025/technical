-- Split maintenance write permissions per sub-form (TASK-151). Insert-only: copies the stored settings and per-person
-- exceptions of the merged keys to the new keys, so nobody gains or loses access. Re-running is harmless (ON CONFLICT DO
-- NOTHING keeps whatever the Admin changed afterwards). Runs before ensure_defaults, so the new keys have no row yet.
-- equipment_edit  -> equipment_add, equipment_update, equipment_hide
-- equipment_view  -> equipment_detail
-- history_edit    -> history_add, history_delete
INSERT INTO feature_settings (feature_key, enabled, allowed_roles, allowed_departments, updated_by, updated_at)
SELECT m.new_key, s.enabled, s.allowed_roles, s.allowed_departments, s.updated_by, now()
FROM feature_settings s
JOIN (VALUES ('maintenance.equipment_edit', 'maintenance.equipment_add'),
             ('maintenance.equipment_edit', 'maintenance.equipment_update'),
             ('maintenance.equipment_edit', 'maintenance.equipment_hide'),
             ('maintenance.equipment_view', 'maintenance.equipment_detail'),
             ('maintenance.history_edit', 'maintenance.history_add'),
             ('maintenance.history_edit', 'maintenance.history_delete')) AS m(old_key, new_key)
  ON s.feature_key = m.old_key
ON CONFLICT (feature_key) DO NOTHING;

INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason, updated_by, updated_at)
SELECT m.new_key, o.user_id, o.mode, o.reason, o.updated_by, now()
FROM feature_user_overrides o
JOIN (VALUES ('maintenance.equipment_edit', 'maintenance.equipment_add'),
             ('maintenance.equipment_edit', 'maintenance.equipment_update'),
             ('maintenance.equipment_edit', 'maintenance.equipment_hide'),
             ('maintenance.equipment_view', 'maintenance.equipment_detail'),
             ('maintenance.history_edit', 'maintenance.history_add'),
             ('maintenance.history_edit', 'maintenance.history_delete')) AS m(old_key, new_key)
  ON o.feature_key = m.old_key
ON CONFLICT (feature_key, user_id) DO NOTHING;
