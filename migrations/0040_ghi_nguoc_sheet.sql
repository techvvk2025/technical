-- Ghi ngược lên Google Sheet (Bảo trì): hàng chờ. Dòng mới tự ghi (CHO_GHI); sửa, xóa chờ Admin duyệt từng dòng (CHO_DUYET),
-- Sheet đã đổi khác thì XUNG_DOT. Không thêm cột nào trên Sheet: nhận dòng theo ID thiết bị hoặc dấu vân tay nội dung.
CREATE TABLE sheet_cho_ghi (
    id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    -- NULL = lúc tạo có nhiều nguồn cùng loại đang bật, chưa biết ghi vào file nào
    source_id   UUID        REFERENCES sheet_sources (id) ON DELETE CASCADE,
    kind        TEXT        NOT NULL CHECK (kind IN ('equipment', 'maintenance_log')),
    viec        TEXT        NOT NULL CHECK (viec IN ('THEM', 'SUA', 'XOA')),
    ma          TEXT        NOT NULL,
    -- SUA: tên trường; lịch sử bảo trì: dấu vân tay của dòng; thêm thiết bị: rỗng
    khoa        TEXT        NOT NULL DEFAULT '',
    cu          TEXT        NOT NULL DEFAULT '',
    moi         TEXT        NOT NULL DEFAULT '',
    -- Giá trị đang có trên Sheet khi xung đột
    tren_sheet  TEXT        NOT NULL DEFAULT '',
    -- XOA: cả dòng đã xóa trong app, để trả lại khi Admin bỏ thay đổi
    du_lieu     JSONB,
    -- XOA: số dòng giống hệt trên Sheet ngay trước lúc xóa, để làm lại không xóa thêm dòng nữa
    so_ban      INT,
    trang_thai  TEXT        NOT NULL CHECK (trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT', 'DA_GHI', 'BO')),
    loi         TEXT        NOT NULL DEFAULT '',
    nguoi       UUID        REFERENCES users (id) ON DELETE SET NULL,
    luc         TIMESTAMPTZ NOT NULL DEFAULT now(),
    nguoi_duyet UUID        REFERENCES users (id) ON DELETE SET NULL,
    xong_luc    TIMESTAMPTZ
);
CREATE UNIQUE INDEX sheet_cho_ghi_dang_cho ON sheet_cho_ghi (kind, viec, upper(ma), khoa)
    WHERE trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT');
CREATE INDEX sheet_cho_ghi_da_ghi ON sheet_cho_ghi (khoa) WHERE kind = 'maintenance_log' AND viec = 'THEM' AND trang_thai = 'DA_GHI';
