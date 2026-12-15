# Năng Lượng — ghi chú giao diện

Trạng thái: **chỉ đang viết giao diện (bản mẫu trên canvas + tài liệu này). Chưa viết code ứng dụng.** Code viết riêng sau, khi người dùng đồng ý và xác nhận rõ cách tính.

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
- Ngưỡng cao/thấp bất thường: đổi tên thành **Điều kiện kiểm tra**; xem mục "Quản trị › Nguồn dữ liệu › Năng Lượng" bên dưới.

## Trang dữ liệu (Nước thủy cục, Nước thải, Điện W Cafe, Điện (khung rộng 2000px để thấy đủ 15 cột; trên màn hình nhỏ bảng cuộn ngang). Điện)

- Hàng tiêu đề: tên trang, ô chọn Tháng/Quý, ô chọn Năm. Không có nút Xuất, không có form nhập.
- Bỏ cột chỉ số cũ (CHỈ SỐ CỦ / CHỈ SỐ CŨ).
- Mỗi ngày một dòng (đã xác nhận). Trong app dòng mới nhất nằm trên cùng; trong sheet dòng mới luôn ở dưới cùng.
- Đã chốt khung: Tổng quan, Nước thủy cục, Nước thải, Điện W Cafe, Điện (khung rộng 2000px để thấy đủ 15 cột; trên màn hình nhỏ bảng cuộn ngang).

## Thẻ Năng Lượng ở Trang chủ (đã chốt)

- Máy tính: 4 thẻ cũ giữ một hàng; thẻ Năng Lượng nằm riêng hàng 2, rộng hết bề ngang.
- Phạm vi: tháng này. 3 số: Điện (TỔNG KW) · W Cafe (TỔNG W-CAFE) · Nước (TỔNG/M3 nước thủy cục).
- Ghi chú 2 dòng, cỡ chữ 14px: so với tháng trước; so với cùng kỳ năm trước. Tăng màu cam đỏ ▲, giảm màu xanh ▼.

## Quản trị › Nguồn dữ liệu › Năng Lượng (đã chốt khung 15/12/2026)

Khung: `NguonDuLieu_NangLuong.dc.html`.

- Thêm thẻ **Năng Lượng** vào hàng thẻ Nguồn dữ liệu, sau Hồ sơ. Đã thêm vào cả 9 khung Nguồn dữ liệu cũ (4 khung chính + 5 khung mở rộng).
- Kiểm tra file giống thẻ Bảo trì: mỗi file một nhóm (Nước thủy cục · Nước thải · Điện W Cafe · Điện · Chỉ số điện tòa nhà = chưa có nguồn). Mỗi dòng có ID, vùng đọc, hàng tiêu đề, nhãn kiểm tra cột, trạng thái, tự đồng bộ, lần gần nhất, nút Kiểm tra kết nối · Đồng bộ · ⋯.
- Không có dòng "Ghi lên sheet" (app chỉ đọc).
- Khung mở rộng `NguonDuLieu_NangLuong_MoRong.dc.html`: lỗi từng dòng (Nước thủy cục), thiếu cột (Điện W Cafe), hướng dẫn cài đặt (Chỉ số điện tòa nhà; chia sẻ quyền Người xem). Lỗi mẫu là tạm.
- Số cột bắt buộc vẽ tạm (không tính cột chỉ số cũ): Nước thủy cục 6 · Nước thải 4 · Điện W Cafe 9 · Điện 15.
- Khung lỗi hệ thống: dòng "Ảnh hưởng" ghi riêng ảnh hưởng của từng nguồn (Bảo trì · MAINTENANCE REQUIRED · Lịch tiệc · Hồ sơ · Năng Lượng 4 nguồn), không ghi chung chung.
- **Điều kiện kiểm tra** nằm dưới cùng của thẻ Năng Lượng:
  1. Điều kiện 1 · Lịch tháng: dùng lịch tháng xác định ngày có sự kiện và tổng số line sảnh; kỳ chọn vượt quá dữ liệu lịch tháng thì bỏ qua điều kiện này.
  2. Điều kiện 2 · Trung bình theo loại ngày (Có sự kiện / Không sự kiện / Setup), loại ngày lấy từ sheet ĐIỆN.
  3. Ngưỡng từng số đo (Điện · Điện W Cafe · Nước thủy cục · Nước thải): cao / thấp bất thường.
- **Chỉ là khung giao diện.** Số liệu, mức % và kiểu ô nhập là tạm. Cách tính do người dùng viết; code viết riêng sau khi người dùng xác nhận rõ cách tính.

## Trả lời thêm (15/12/2026)

- Đơn vị điện viết là **Kw** (theo sheet), dùng thống nhất ở Tổng quan, Trang chủ, trang Điện, Điều kiện kiểm tra.
- **SỰ KIỆN / SỐ LINE SẢNH** (sheet ĐIỆN): dùng để tính ngày có tiệc; tiệc càng nhiều line thì số điện càng lớn.
- **CHỈ SỐ ĐIỆN TÒA NHÀ**: trang chứa các đồng hồ con; số này luôn nhỏ hơn số Kw ở sheet ĐIỆN.

## Nội dung TẠM (15/12/2026 — chỉ là ghi chú giao diện, chưa có code; sẽ thay khi người dùng viết cách tính)

Mọi mục dưới đây là **tạm**, chỉ để code có giá trị mặc định và không lỗi. Người dùng bổ sung sau.

### Điều kiện kiểm tra (tạm)

- Điều kiện 1 · Lịch tháng: mặc định bật. Kỳ chọn nằm ngoài khoảng dữ liệu lịch tháng → bỏ qua, không báo lỗi.
- Điều kiện 2 · Loại ngày (từ cột SỰ KIỆN, sheet ĐIỆN):
  - ô trống → Không sự kiện;
  - có chữ "setup" (không phân biệt hoa thường) → Setup;
  - còn lại → Có sự kiện.
- Trung bình theo loại ngày: tính trên toàn bộ dữ liệu đã đồng bộ.
- Ngưỡng mặc định cho cả 4 số đo: cao bất thường khi > 150%, thấp bất thường khi < 50% trung bình cùng loại ngày.
- Chống lỗi:
  - loại ngày có dưới 5 ngày mẫu, hoặc trung bình = 0 → không kiểm tra dòng đó (không chia cho 0);
  - ô số trống hoặc không phải số → bỏ qua dòng, không tính vào trung bình.

### Chỉ số điện tòa nhà (tạm)

- Khung `NangLuong_ChiSoDienToaNha.dc.html`, có nhãn "Dữ liệu tạm".
- Cột tạm: NGÀY · ĐỒNG HỒ CON 1 (Kw) · ĐỒNG HỒ CON 2 (Kw) · ĐỒNG HỒ CON 3 (Kw) · TỔNG ĐỒNG HỒ CON (Kw) · USER NHẬP. Tên và số cột thật chờ người dùng gửi.
- Nguồn dữ liệu: vẫn "Chưa có nguồn".
