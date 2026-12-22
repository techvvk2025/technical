-- Hạng mục sửa chữa (D5, docs/giao-dien/quan-tri.md thẻ Hạng mục sửa chữa): nguồn gợi ý của ô "Tên hạng mục / Thiết bị" trong
-- form Báo sửa chữa ('' = không gợi ý, EQUIPMENT = Danh sách thiết bị) và cờ "Đúng tên" (phải chọn một mục trong nguồn).
ALTER TABLE repair_categories
    ADD COLUMN source     TEXT    NOT NULL DEFAULT '',
    ADD COLUMN exact_name BOOLEAN NOT NULL DEFAULT false,
    ADD CONSTRAINT repair_categories_source_check CHECK (source IN ('', 'EQUIPMENT')),
    ADD CONSTRAINT repair_categories_exact_check CHECK (NOT exact_name OR source <> '');
-- Trước đây mọi hạng mục đều gợi ý thiết bị: hạng mục đang có giữ nguyên gợi ý đó, Admin đổi lại ở Nguồn dữ liệu.
UPDATE repair_categories SET source = 'EQUIPMENT';
