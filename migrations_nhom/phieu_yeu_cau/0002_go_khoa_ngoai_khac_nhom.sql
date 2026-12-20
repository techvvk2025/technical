-- Phần 2 (B1 a, người dùng chọn 20/12/2026): gỡ khóa ngoại từ bảng của nhóm Phiếu yêu cầu (mã `phieu_yeu_cau`) tới bảng của NHÓM KHÁC
-- (thiết bị, tài khoản, bộ phận, nguồn Sheet), để nhóm chuyển được sang database khác. App tự kiểm ID khi ghi (bản sao
-- tra cứu thiết bị, tài khoản ở database chính). Khóa ngoại giữa các bảng TRONG nhóm giữ nguyên (B2 a).
DO $$
DECLARE
    k record;
    own text[] := ARRAY['facility_repairs', 'facility_repair_parts', 'facility_repair_photos', 'facility_repair_events', 'repair_areas', 'repair_categories'];
BEGIN
    FOR k IN
        SELECT c.conname, s.relname AS src
        FROM pg_constraint c
        JOIN pg_class s ON s.oid = c.conrelid
        JOIN pg_class r ON r.oid = c.confrelid
        WHERE c.contype = 'f'
          AND s.relnamespace = current_schema()::regnamespace
          AND s.relname = ANY(own)
          AND NOT (r.relname = ANY(own))
    LOOP
        EXECUTE format('ALTER TABLE %I DROP CONSTRAINT %I', k.src, k.conname);
    END LOOP;
END $$;
