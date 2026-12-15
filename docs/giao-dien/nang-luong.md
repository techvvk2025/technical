# Năng Lượng — ghi chú giao diện

Trạng thái: đang hỏi, chưa vẽ.

## Đã chốt (15/12/2026)

- Ứng dụng mới tên **Năng Lượng**.
- Menu: mục NĂNG LƯỢNG đặt sau HỒ SƠ, trước QUẢN TRỊ.
- 6 mục con: Tổng quan · Nước thủy cục · Nước thải · Điện W Cafe · Điện · Chỉ số điện tòa nhà.
  - 5 mục sau ứng với 5 file Google Sheet cùng tên: NƯỚC THỦY CỤC, NƯỚC THẢI, ĐIỆN W CAFE, ĐIỆN, CHỈ SỐ ĐIỆN TÒA NHÀ.
- Trang chủ có thêm thẻ Năng Lượng (thành 5 thẻ). Nội dung thẻ: chưa chốt.

## Tên cột theo Google Sheet (người dùng gửi 15/12/2026)

- **ĐIỆN:** NGÀY · SỰ KIỆN · CHỈ SỐ THẤP ĐIỂM · CHỈ SỐ BÌNH THƯỜNG · CHỈ SỐ CAO ĐIỂM · CHỈ SỐ TIÊU THỤ THẤP ĐIỂM · CHỈ SỐ TIÊU THỤ BÌNH THƯỜNG · CHỈ SỐ TIÊU THỤ CAO ĐIỂM · TỔNG KW · TỔNG TIỀN THẤP ĐIỂM · TỔNG TIỀN BÌNH THƯỜNG · TỔNG TIỀN CAO ĐIỂM · TỔNG TIỀN · SỐ LINE SẢNH · USER NHẬP
  - Trong sheet, 3 cột "CHỈ SỐ TIÊU THỤ …" có xuống dòng trong tên cột.
- **NƯỚC THỦY CỤC:** NGÀY · CHỈ SỐ CỦ · CHỈ SỐ MỚI · TỔNG/M3 · ĐƠN GIÁ · THÀNH TIỀN · USER NHẬP
- **ĐIỆN W CAFE:** NGÀY · CHỈ SỐ ĐIỆN CHIẾU SÁNG · TỔNG CHIẾU SÁNG (Kw) · CHỈ SỐ ĐIỆN ODU 3F1 · TỔNG ODU 3F1 (Kw) · CHỈ SỐ ĐIỆN ODU 3F2 · TỔNG ODU 3F2 (Kw) · TỔNG W-CAFE (Kw) · USER NHẬP
- **NƯỚC THẢI:** NGÀY · CHỈ SỐ CŨ · CHỈ SỐ MỚI · TỔNG/M3 · USER NHẬP
- **CHỈ SỐ ĐIỆN TÒA NHÀ:** làm sau.

## Đã chốt thêm (15/12/2026)

- Nhập chỉ số trên Google Sheet; app chỉ đọc và hiện (không có form nhập).
- Cột "CHỈ SỐ CỦ" / "CHỈ SỐ CŨ": người dùng trả lời "SAU NÀY BỎ CỘT NÀY".
- Mục "Chỉ số điện tòa nhà" hiện trên menu; trang chưa vẽ.
- Tổng quan gồm: ô số theo kỳ lọc · so với kỳ trước · biểu đồ theo tháng.
- 6 ô số có 2 dòng so sánh (14px): so với kỳ trước; so với cùng kỳ năm trước.
- Thông báo số liệu bất thường: nằm giữa 6 ô số và biểu đồ; chỉ hiện khi có dòng tiêu thụ bất thường trong kỳ đang lọc. Bảng: Ngày · File · Lỗi · User nhập; bấm tên file mở trang file đó. Khung `NangLuong` (không có lỗi) và `NangLuong_BatThuong` (có lỗi).
- Ngưỡng cao/thấp bất thường: thẻ cài đặt nằm trong Quản trị, chỉ Admin thấy; tài khoản khác không vào được.
  - Ngưỡng đặt riêng cho từng số đo (Điện · Điện W Cafe · Nước thủy cục · Nước thải).
  - Cách tính: nhiều cách, nhiều nguồn; người dùng sẽ tự viết mô tả. Chưa vẽ thẻ này cho đến khi có mô tả.

## Trang dữ liệu (Nước thủy cục, Nước thải, Điện W Cafe, Điện (khung rộng 2000px để thấy đủ 15 cột; trên màn hình nhỏ bảng cuộn ngang). Điện)

- Hàng tiêu đề: tên trang, ô chọn Tháng/Quý, ô chọn Năm. Không có nút Xuất, không có form nhập.
- Bỏ cột chỉ số cũ (CHỈ SỐ CỦ / CHỈ SỐ CŨ).
- Mỗi ngày một dòng (đã xác nhận). Trong app dòng mới nhất nằm trên cùng; trong sheet dòng mới luôn ở dưới cùng.
- Đã chốt khung: Tổng quan, Nước thủy cục, Nước thải, Điện W Cafe, Điện (khung rộng 2000px để thấy đủ 15 cột; trên màn hình nhỏ bảng cuộn ngang).

## Thẻ Năng Lượng ở Trang chủ (đã chốt)

- Máy tính: 4 thẻ cũ giữ một hàng; thẻ Năng Lượng nằm riêng hàng 2, rộng hết bề ngang.
- Phạm vi: tháng này. 3 số: Điện (TỔNG KW) · W Cafe (TỔNG W-CAFE) · Nước (TỔNG/M3 nước thủy cục).
- Ghi chú 2 dòng, cỡ chữ 14px: so với tháng trước; so với cùng kỳ năm trước. Tăng màu cam đỏ ▲, giảm màu xanh ▼.
