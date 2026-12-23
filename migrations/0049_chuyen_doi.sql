-- Tool hỗ trợ › Chuyển đổi dữ liệu (người dùng chốt 23/12/2026). Chỉ THÊM bảng mới.

-- Một lần làm việc của một người. 'nhap' = đang làm (mỗi người một), 'da_chay' = đã chạy, giữ lại cho lịch sử.
CREATE TABLE cd_phien (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    nguoi_id   UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    trang_thai TEXT        NOT NULL DEFAULT 'nhap' CHECK (trang_thai IN ('nhap', 'da_chay')),
    cau_hinh   JSONB       NOT NULL DEFAULT '{}',
    phien_ban  INTEGER     NOT NULL DEFAULT 0,
    tao_luc    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX cd_phien_nhap_idx ON cd_phien (nguoi_id) WHERE trang_thai = 'nhap';

-- Nội dung một nguồn lúc đọc: mọi dòng, kể cả các dòng trước tiêu đề. `tieu_de` = vị trí dòng tiêu đề, từ 0.
CREATE TABLE cd_nguon (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    phien_id UUID        NOT NULL REFERENCES cd_phien (id) ON DELETE CASCADE,
    loai     TEXT        NOT NULL CHECK (loai IN ('sheet', 'excel', 'db')),
    ten      TEXT        NOT NULL,
    dia_chi  JSONB       NOT NULL DEFAULT '{}',
    tieu_de  INTEGER     NOT NULL DEFAULT 0,
    luoi     JSONB       NOT NULL,
    doc_luc  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX cd_nguon_phien_idx ON cd_nguon (phien_id);

-- Bảng app tự sinh đúng theo cột của nguồn. `cot` = [{ten, kieu}]; mỗi dòng ở cd_bang_dong là các ô cùng thứ tự.
CREATE TABLE cd_bang (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ten      TEXT        NOT NULL,
    cot      JSONB       NOT NULL,
    cho_ghi  BOOLEAN     NOT NULL DEFAULT false,
    nguoi_id UUID        REFERENCES users (id) ON DELETE SET NULL,
    tao_luc  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX cd_bang_ten_idx ON cd_bang (lower(ten));
CREATE TABLE cd_bang_dong (
    bang_id UUID    NOT NULL REFERENCES cd_bang (id) ON DELETE CASCADE,
    stt     INTEGER NOT NULL,
    o       JSONB   NOT NULL,
    PRIMARY KEY (bang_id, stt)
);

-- Cách khớp cột đã lưu để dùng lại, theo TÊN cột.
CREATE TABLE cd_mau (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ten      TEXT        NOT NULL,
    noi_dung JSONB       NOT NULL,
    nguoi_id UUID        REFERENCES users (id) ON DELETE SET NULL,
    tao_luc  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX cd_mau_ten_idx ON cd_mau (lower(ten));

-- Lịch sử: mỗi lần bấm chạy một dòng, từng ô đã đổi ở cd_doi. Tên người chép lại để còn đọc được khi tài khoản đã xóa.
CREATE TABLE cd_lan (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    phien_id   UUID        REFERENCES cd_phien (id) ON DELETE SET NULL,
    nguoi_id   UUID        REFERENCES users (id) ON DELETE SET NULL,
    nguoi      TEXT        NOT NULL,
    viec       TEXT        NOT NULL CHECK (viec IN ('dien', 'bang_moi', 'file', 'tra_lai')),
    bang       TEXT[]      NOT NULL,
    cach       JSONB       NOT NULL DEFAULT '[]',
    them       INTEGER     NOT NULL DEFAULT 0,
    sua_chinh  INTEGER     NOT NULL DEFAULT 0,
    sua_phu    INTEGER     NOT NULL DEFAULT 0,
    chua_duoc  INTEGER     NOT NULL DEFAULT 0,
    xong       BOOLEAN     NOT NULL DEFAULT false,
    tra_lai_cua UUID       REFERENCES cd_lan (id),
    luc        TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX cd_lan_luc_idx ON cd_lan (luc DESC);
CREATE TABLE cd_doi (
    lan_id   UUID    NOT NULL REFERENCES cd_lan (id) ON DELETE CASCADE,
    stt      INTEGER NOT NULL,
    nguon_id UUID    NOT NULL,
    bang     TEXT    NOT NULL,
    dong     INTEGER NOT NULL,
    cot      INTEGER,
    ten_dong TEXT    NOT NULL,
    ten_cot  TEXT    NOT NULL,
    truoc    TEXT    NOT NULL,
    sau      TEXT    NOT NULL,
    ca_dong  JSONB,
    khoa     JSONB   NOT NULL DEFAULT '[]',
    do_dau   TEXT    NOT NULL,
    ket_qua  TEXT    NOT NULL DEFAULT 'Chưa ghi',
    PRIMARY KEY (lan_id, stt)
);
