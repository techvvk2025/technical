-- Bản cập nhật số 2 của nhóm "Bảng dùng chung": lịch sử (Dữ liệu chung đợt 2). Chỉ thêm bảng, cột; không đụng dữ liệu đang có.
-- dlc_lan = một lần có thay đổi (đồng bộ, gỡ nguồn). Tên nguồn, người chạy chép lại vì tài khoản, nguồn ở database chính.
CREATE TABLE IF NOT EXISTS dlc_lan (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    danh_sach_id UUID        NOT NULL,
    source_id    UUID        NOT NULL,
    nguon        TEXT        NOT NULL,
    nguoi        TEXT        NOT NULL DEFAULT '',
    tu_dong      BOOLEAN     NOT NULL DEFAULT false,
    ghi_chu      TEXT        NOT NULL DEFAULT '',
    them         INTEGER     NOT NULL DEFAULT 0,
    sua          INTEGER     NOT NULL DEFAULT 0,
    ngung        INTEGER     NOT NULL DEFAULT 0,
    loi          INTEGER     NOT NULL DEFAULT 0,
    luc          TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS dlc_lan_luc_idx ON dlc_lan (luc DESC);

-- dlc_cu = nội dung một mục NGAY TRƯỚC một lần thay đổi. Nội dung sau thay đổi = dòng kế tiếp của mục đó, hoặc mục hiện tại.
CREATE TABLE IF NOT EXISTS dlc_cu (
    muc_id UUID        NOT NULL,
    luc    TIMESTAMPTZ NOT NULL DEFAULT now(),
    lan_id UUID        NOT NULL,
    cu     JSONB       NOT NULL,
    ngung  BOOLEAN     NOT NULL,
    PRIMARY KEY (muc_id, luc)
);
CREATE INDEX IF NOT EXISTS dlc_cu_lan_idx ON dlc_cu (lan_id);

-- Lần đã tạo ra mục (trống = có từ trước khi có lịch sử)
ALTER TABLE dlc_muc ADD COLUMN IF NOT EXISTS lan_tao UUID;
CREATE INDEX IF NOT EXISTS dlc_muc_lan_tao_idx ON dlc_muc (lan_tao) WHERE lan_tao IS NOT NULL;
