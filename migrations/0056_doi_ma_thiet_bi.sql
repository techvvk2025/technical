-- Tool hỗ trợ › Đổi ID thiết bị (người dùng chốt 24/12/2026: 1a 2a 3a). Chỉ THÊM bảng mới.
-- Không khóa ngoại tới danh sách thiết bị: bảng đó có thể nằm ở database khác.

-- Mọi ID mà một thiết bị từng có (chữ in hoa). `nay` = ID đang dùng. `goc` = ID đầu tiên: dấu nhận dạng dòng lịch sử
-- đọc từ Google Sheet luôn tính theo ID này, nên dòng ghi ID cũ hay ID mới đều là một dòng, không bị lặp.
CREATE TABLE ma_thiet_bi (
    ma          TEXT PRIMARY KEY,
    thiet_bi_id UUID NOT NULL,
    nay         TEXT NOT NULL,
    goc         TEXT NOT NULL
);
CREATE INDEX ma_thiet_bi_tb_idx ON ma_thiet_bi (thiet_bi_id);

-- Mỗi lần đổi. `xong` = false: đổi dở (máy chủ dừng giữa chừng), làm tiếp được.
CREATE TABLE doi_ma_lan (
    id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    nguoi_id    UUID        REFERENCES users (id) ON DELETE SET NULL,
    nguoi       TEXT        NOT NULL,
    tra_lai_cua UUID        REFERENCES doi_ma_lan (id),
    xong        BOOLEAN     NOT NULL DEFAULT false,
    luc         TIMESTAMPTZ NOT NULL DEFAULT now()
);
-- Mỗi lúc chỉ có một lần đang đổi dở
CREATE UNIQUE INDEX doi_ma_lan_do_dang_idx ON doi_ma_lan (xong) WHERE NOT xong;
CREATE TABLE doi_ma_dong (
    lan_id      UUID    NOT NULL REFERENCES doi_ma_lan (id) ON DELETE CASCADE,
    stt         INTEGER NOT NULL,
    thiet_bi_id UUID    NOT NULL,
    ma_cu       TEXT    NOT NULL,
    ma_moi      TEXT    NOT NULL,
    ten_cu      TEXT    NOT NULL,
    ten_moi     TEXT    NOT NULL,
    PRIMARY KEY (lan_id, stt)
);
CREATE INDEX doi_ma_dong_tb_idx ON doi_ma_dong (thiet_bi_id);

-- Bảng đang soạn của từng người. Ô rỗng = giữ nguyên.
CREATE TABLE doi_ma_nhap (
    nguoi_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    thiet_bi_id UUID NOT NULL,
    ma_moi      TEXT NOT NULL DEFAULT '',
    ten_moi     TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (nguoi_id, thiet_bi_id)
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: đổi ID, tên thiết bị hàng loạt ở Tool hỗ trợ. Đường dẫn và tem QR ghi ID cũ vẫn mở đúng thiết bị.');
