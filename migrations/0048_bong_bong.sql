-- Bong bóng thông báo (người dùng yêu cầu 23/12/2026): Admin chỉ định tài khoản nhận cho từng ứng dụng.
-- Có dòng = được nhận. Số trên bong bóng đếm từ dữ liệu sẵn có sau `xem_luc`, không lưu từng thông báo.
CREATE TABLE bong_bong_nhan (
    ung_dung TEXT        NOT NULL,
    user_id  UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    xem_luc  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, ung_dung)
);
