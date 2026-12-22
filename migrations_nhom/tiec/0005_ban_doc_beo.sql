-- Bản cập nhật số 5 của nhóm Tiệc: phiên bản code đã đọc phiếu BEO (`beo_parser::BAN_DOC`). 0 = phiếu lưu trước khi có
-- cột này. Lúc khởi động app đọc lại PDF đã lưu của các phiếu có số nhỏ hơn bản hiện tại
-- (`src/event_visual/server/doc_lai.rs`), nên không phải quét lại mail để có số khách và các ô BEO mới.
ALTER TABLE events ADD COLUMN IF NOT EXISTS beo_ban_doc INTEGER NOT NULL DEFAULT 0;
