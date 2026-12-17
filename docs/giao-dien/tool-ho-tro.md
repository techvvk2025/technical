# Tool hỗ trợ (dự án tương lai — CHƯA VIẾT CODE)

> **Bản vẽ làm bình thường; chưa viết code phần này.** Code chỉ bắt đầu khi mọi phần đang làm tới nay đã chốt xong và người dùng ra lệnh bắt đầu. File này chỉ lưu các ý đã chốt (17/12/2026).

## Đã chốt

- **Không có thẻ ở trang chủ.** Tool hỗ trợ chỉ nằm ở menu trái. Chỉ ai được cấp quyền mới thấy.
- **Chỉ có trên máy tính.** Điện thoại không hiện mục Tool hỗ trợ (cả menu lẫn các trang tạo mẫu, danh sách mã, in tem, lịch sử), vì khi làm cần so nhiều nội dung.
- **Tool hỗ trợ chứa nhiều tool.** Mỗi tool là một **mục con trong menu trái** dưới Tool hỗ trợ. Hiện chỉ có mục "Mã QR thiết bị".
- **Mẫu QR:** nội dung không cố định. Người dùng tự tạo nhiều mẫu QR khác nhau. Mỗi mẫu được làm theo các bước:
  1. **Chọn nguồn ngay trong Tool hỗ trợ** (không qua Quản trị): database → bảng chính, rồi chọn cột làm mã (VD: Mã thiết bị).
  2. **Ghép thêm bảng** theo cột mã, nếu cần. VD: thiết bị + lịch sử bảo trì + lịch sử sửa chữa, ghép theo Mã thiết bị.
  3. **Tick cột muốn hiện khi quét,** riêng từng bảng: vài cột hoặc hết. VD: bảng có 10 cột, chọn 3 hay cả 10 đều được.
  4. **Tick nút muốn hiện trên trang quét:** Báo hỏng (tạo phiếu MR), Ghi bảo trì. Nút chỉ hiện khi người quét có quyền dùng ứng dụng đó (MAINTENANCE REQUIRED / Bảo trì).
- **Mục "Mã QR thiết bị":**
  - danh sách mã QR theo mẫu, lọc có điều kiện;
  - in tem QR cho nhiều mã (mã QR + mã + tên);
  - tải ảnh QR của từng mã.
- **Quét mã QR** mở thẳng trang của mã đó, hiện các cột và nút mà mẫu đã chọn.
  - **Phải đăng nhập.** Chưa đăng nhập thì hiện trang đăng nhập, xong vào thẳng trang của mã.
- **Lưu lịch sử,** không đưa số ra trang chủ:
  - lịch sử quét: ai quét, lúc nào, mã nào, mẫu nào;
  - lịch sử tạo / sửa / xóa mẫu;
  - lịch sử in tem, tải ảnh QR.
