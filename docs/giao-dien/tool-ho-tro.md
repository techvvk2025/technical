# Tool hỗ trợ (dự án tương lai — CHƯA VIẾT CODE)

> **Bản vẽ làm bình thường; chưa viết code phần này.** Code chỉ bắt đầu khi mọi phần đang làm tới nay đã chốt xong và người dùng ra lệnh bắt đầu. File này chỉ lưu các ý đã chốt (17/12/2026).

## Đã chốt

- **Thẻ "Tool hỗ trợ"** nằm ở trang chủ, như thẻ ứng dụng, và có mục ở menu trái. Chỉ ai được cấp quyền mới thấy.
- **Tool hỗ trợ chứa nhiều tool.** Mỗi tool là một **mục con trong menu trái** dưới Tool hỗ trợ. Hiện chỉ có mục "Mã QR thiết bị".
- **3 con số trên thẻ:**
  - Lượt quét hôm nay
  - Báo hỏng qua QR (tháng)
  - Ghi bảo trì qua QR (tháng)
- **Mục "Mã QR thiết bị":**
  - danh sách thiết bị kèm mã QR, lọc theo Loại / Nhóm / Vị trí (lọc có điều kiện);
  - in tem QR cho nhiều thiết bị (mã QR + mã thiết bị + tên);
  - tải ảnh QR của từng thiết bị.
- **Quét mã QR** mở thẳng trang của thiết bị đó:
  - **Phải đăng nhập.** Chưa đăng nhập thì hiện trang đăng nhập, xong vào thẳng trang thiết bị.
  - **Xem:** thông tin thiết bị, lịch bảo trì (lần tới, các lần đã làm), lịch sử sửa chữa.
  - **Nút Báo hỏng:** tạo phiếu yêu cầu sửa chữa (MR) cho đúng thiết bị. Chỉ hiện khi có quyền dùng MAINTENANCE REQUIRED.
  - **Nút Ghi bảo trì:** ghi đã bảo trì xong. Chỉ hiện khi có quyền dùng Bảo trì.

## Đề xuất khung (chưa duyệt)

1. Trang chủ máy tính + menu (sửa khung `Main`, `Nav`): thêm thẻ Tool hỗ trợ, mục menu Tool hỗ trợ › Mã QR thiết bị.
2. `ToolHoTro_MaQR` (máy tính): danh sách mã QR, bộ lọc, ô tick, In tem, Tải ảnh QR.
3. `ToolHoTro_InTem` (máy tính): xem trước trang tem.
4. `MQuetQR_ThietBi` (điện thoại): trang mở ra khi quét.
5. `MQuetQR_BaoHong` (điện thoại): form báo hỏng, điền sẵn thiết bị.
6. `MQuetQR_GhiBaoTri` (điện thoại): form ghi bảo trì, điền sẵn thiết bị.
7. `MQuetQR_DangNhap` (điện thoại): quét khi chưa đăng nhập.
8. Trang chủ điện thoại + `MToolHoTro_MaQR`.

Số liệu mẫu: dùng thiết bị mẫu có sẵn trong khung Bảo trì / Sửa chữa cho khớp.
