# Giao diện Quản trị (đang chốt từng màn hình)

Tài liệu này ghi lại giao diện các màn hình Quản trị đã chốt trên bản vẽ (canvas).
**Hiện mới chốt giao diện hiển thị.** Việc nối code làm ở bước sau. Khi viết code cho phần nào phải hỏi kỹ phần đó, và mỗi phần code phải được duyệt trước.

- Bản vẽ gốc nằm ở `docs/giao-dien/ban-mau/` (các file `.dc.html`, cần trình xem canvas mới hiển thị đúng).
- Quy tắc chung giống `bao-tri.md` mục 1: bỏ chữ giải thích, nút và ô lọc cùng hàng tiêu đề (không đủ chỗ thì xuống hàng ngay dưới), ngày dd/mm/yyyy, chữ in hoa trong code đổi thành chữ thường.
- Code hiện tại: `src/pages/settings.rs`, `src/components/settings_*.rs`, menu ở `src/components/nav.rs` (`SETTINGS_TABS`).
- Tên người, bộ phận và nội dung trong bản vẽ là dữ liệu giả.

## 1. Chung

- **Chỉ tài khoản Admin thấy Quản trị.** Ngoài Admin, không tài khoản nào thấy mục Quản trị hay bất kỳ màn hình nào trong đó.
- **Không hiện ở trang Tổng quan / trang chủ.** Mọi thẻ của Quản trị chỉ xuất hiện trong mục Quản trị.
- **Menu Quản trị:** Tài khoản của tôi · Người dùng · Bộ phận · Nhật ký thay đổi · Nguồn dữ liệu · Ứng dụng.
  - **Đã bỏ "Nhật ký tải dữ liệu"** (code đang có tab `exports`). Khi viết code cần hỏi kỹ: chỉ ẩn tab hay bỏ luôn việc ghi nhật ký tải (`export_logs`).
  - **Đã bỏ "Nhật ký đăng nhập"** (code đang có tab `logins`). Khi viết code cần hỏi kỹ: chỉ ẩn tab hay bỏ luôn việc ghi nhật ký đăng nhập (code dùng nhật ký này để khóa đăng nhập tạm khi sai mật khẩu nhiều lần — [Chưa xác minh], cần kiểm tra code).
  - [Chưa xác minh] Trong code, "Tài khoản của tôi" hiện cho mọi vai trò (người không phải Admin cũng xem được thẻ tài khoản của mình). Cần hỏi kỹ khi viết code: mục này còn nằm trong Quản trị hay chuyển ra chỗ khác cho người không phải Admin.
- Nút lọc kiểu "chữ + số" (số nằm sau chữ) thay cho các dòng tóm tắt.

## 2. Màn hình máy tính

### Người dùng (`/settings?tab=users`)

- **Hàng tiêu đề:** "Người dùng" · ô tìm theo tên · ô chọn Vai trò · ô chọn Bộ phận · nút "+ Thêm tài khoản".
- **Nút lọc:** Hoạt động · Đã khóa · Chờ đổi mật khẩu · Chưa từng đăng nhập · Tổng tài khoản.
- **Bảng:** Họ tên (nhãn "Bạn" ở hàng của chính mình) · Tên đăng nhập · Vai trò · Bộ phận (★ = trưởng bộ phận, "Chưa phân") · Trạng thái (Hoạt động / Đã khóa, "Khóa đăng nhập N phút") · Đăng nhập gần nhất ("Chưa đăng nhập", "Chờ đổi mật khẩu").
- **Thao tác mỗi hàng:** nút "Sửa" và nút "⋯" mở danh sách: Mở khóa đăng nhập (khi đang bị khóa tạm) · Đặt lại mật khẩu · Khóa tài khoản · Xóa tài khoản. Hàng của chính mình chỉ có "Sửa".
- **Khác code:** dòng tóm tắt đổi thành nút lọc; ô tìm, ô Vai trò, ô Bộ phận là phần mới ([Suy luận] code chưa có); 4 nút riêng gom vào "⋯".

### Bộ phận (`/settings?tab=departments`)

- **Hàng tiêu đề:** "Bộ phận" · ô tìm · nút "+ Thêm bộ phận".
- **Nút lọc:** Đang dùng · Ngừng · Tất cả. Cùng hàng có nút "N người chưa phân bộ phận ›" (mở trang Người dùng).
- **Bảng:** Bộ phận (chấm màu; bộ phận ngừng: tên xám + nhãn "Ngừng dùng") · Mã · Trưởng bộ phận (★ tên, hoặc nhãn "Chưa có trưởng") · Thành viên.
- **Thao tác mỗi hàng:** Sửa · Ngừng / Bật lại · Xóa (chỉ khi không còn thành viên).
- **Khác code:** bỏ chữ "(ngừng dùng)" ghép vào tên, "⚠ Chưa có trưởng" thành nhãn, dải thông báo người chưa phân bộ phận rút thành một nút.

### Nhật ký thay đổi (`/settings?tab=audit`)

- **Hàng tiêu đề:** "Nhật ký thay đổi" · ô tìm trong nội dung · nút "Xóa bộ lọc".
- **Hàng lọc:** Người thực hiện (có "Hệ thống / dòng lệnh") · Đối tượng · Hành động · từ ngày – đến ngày (dd/mm/yyyy).
- **Bảng:** Thời gian · Người thực hiện · Đối tượng · Hành động (nhãn màu Thêm / Sửa / Ẩn / xóa / Nhập) · Nội dung, có "Xem chi tiết" mở ô Trước / Sau.
- **Phân trang:** "1–20 / 356" · ‹ Trước · Trang 1 / 18 · Sau ›.
- **Khác code:** bỏ nút "Tìm" (tìm khi bấm Enter), bỏ nhãn trên từng ô lọc, rút gọn dòng "Hiển thị … bản ghi".

## 3. Chưa vẽ

- Tài khoản của tôi, Nguồn dữ liệu (gồm quét mail BEO và ghép Banquet ↔ BEO của Lịch tiệc), Ứng dụng.
- Các cửa sổ: thêm / sửa tài khoản, mật khẩu tạm, đặt lại mật khẩu, khóa / xóa tài khoản, thêm / sửa bộ phận.
- Bản điện thoại.
