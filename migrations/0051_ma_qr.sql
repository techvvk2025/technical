-- Tool hỗ trợ › Tạo mã QR code. Chỉ THÊM bảng mới. (0050 thuộc nhánh xem-thu.)

-- Mẫu QR: nguồn mã + các form mở ra khi quét. `ma_ngan` nằm trong mã đã in nên không đổi. Xóa chỉ là đánh dấu.
CREATE TABLE qr_mau (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ma_ngan  TEXT        NOT NULL UNIQUE,
    ten      TEXT        NOT NULL,
    cau_hinh JSONB       NOT NULL,
    -- Tên các cột dùng để lọc danh sách mã (tối đa 3), app tự chọn khi đọc nguồn
    cot_loc  TEXT[]      NOT NULL DEFAULT '{}',
    ban      INTEGER     NOT NULL DEFAULT 1,
    da_xoa   BOOLEAN     NOT NULL DEFAULT false,
    nguoi    TEXT        NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now(),
    doc_luc  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX qr_mau_ten_idx ON qr_mau (lower(ten)) WHERE NOT da_xoa;

-- Mỗi lần lưu, khôi phục, xóa là một bản, giữ đủ cài đặt lúc đó
CREATE TABLE qr_ban (
    mau_id   UUID        NOT NULL REFERENCES qr_mau (id) ON DELETE CASCADE,
    ban      INTEGER     NOT NULL,
    ten      TEXT        NOT NULL,
    cau_hinh JSONB       NOT NULL,
    viec     TEXT        NOT NULL CHECK (viec IN ('tao', 'sao', 'sua', 'khoi_phuc', 'xoa')),
    tu_ban   TEXT        NOT NULL DEFAULT '',
    nguoi    TEXT        NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (mau_id, ban)
);
CREATE INDEX qr_ban_luc_idx ON qr_ban (luc DESC);

-- Danh sách mã đọc từ nguồn lần gần nhất: chỉ giữ mã, tên và các cột lọc
CREATE TABLE qr_ma (
    mau_id UUID    NOT NULL REFERENCES qr_mau (id) ON DELETE CASCADE,
    ma     TEXT    NOT NULL,
    ten    TEXT    NOT NULL,
    loc    TEXT[]  NOT NULL DEFAULT '{}',
    stt    INTEGER NOT NULL,
    PRIMARY KEY (mau_id, ma)
);

CREATE TABLE qr_quet (
    id       BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    mau_id   UUID        NOT NULL REFERENCES qr_mau (id) ON DELETE CASCADE,
    ma       TEXT        NOT NULL,
    ten      TEXT        NOT NULL,
    nguoi_id UUID        REFERENCES users (id) ON DELETE SET NULL,
    nguoi    TEXT        NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX qr_quet_luc_idx ON qr_quet (luc DESC);

-- Mỗi lần in tem, tải PDF, tải ảnh. Chỉ ghi khi mọi mã đã đọc lại đúng
CREATE TABLE qr_in (
    id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    mau_id  UUID        NOT NULL REFERENCES qr_mau (id) ON DELETE CASCADE,
    viec    TEXT        NOT NULL CHECK (viec IN ('in', 'pdf', 'anh')),
    ma      TEXT[]      NOT NULL,
    cai_dat TEXT        NOT NULL DEFAULT '',
    nguoi   TEXT        NOT NULL,
    luc     TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX qr_in_luc_idx ON qr_in (luc DESC);
