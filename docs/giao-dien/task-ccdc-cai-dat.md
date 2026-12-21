# Task: CHECKS-CC-DC – thẻ Cài đặt (ghi nhận yêu cầu)

Trạng thái: **đang ghi nhận yêu cầu, chưa viết code.** Người dùng báo "xong" thì mới viết code (người dùng yêu cầu 21/12/2026).
Quy định chung của trang: `docs/giao-dien/lich-tiec.md` (CHECKS-CC-DC). Lỗi liên quan: `read.md` L025.

## Yêu cầu đã chốt

1. **Mã bộ phận "KT" viết cứng (L025) — chọn a (21/12/2026):** bản cập nhật mới tự đổi `bo_phan` của 4 dòng tấm sân khấu / catwalk từ "KT" sang mã của bộ phận có tên "Kỹ thuật" (so tên bỏ dấu, không phân biệt hoa thường). Không tìm thấy đúng một bộ phận như vậy thì không đổi và báo ở mục D. Gốc lỗi: `migrations_nhom/kho_cc_dc/0001_tao_bang.sql` dòng 66–71.
2. **Bảng Sảnh – số line (21/12/2026, chọn 1a):** giữ như hiện tại; sảnh có số line thay đổi (Felix, Nora nhỏ) lấy số line từ BEO, không nhập vào bảng. Không sửa code.

## Yêu cầu đang bàn (chờ người dùng chọn)

3. **Các bộ phận dùng chung loại sự kiện, khác nhau ở cách tính (21/12/2026).** Ví dụ của người dùng (cùng HAPPY WEDDING):
   - Kỹ thuật: cố định có âm thanh, ánh sáng hay không.
   - F&B: số bàn, ghế, ly phục vụ loại nào.
   - Bếp: số chén, dĩa cho từng món ăn, mỗi món cần loại riêng.
   - Phương án đưa ra (21/12/2026):
     - 3.1 Danh sách loại sự kiện: (a) một danh sách chung cho mọi bộ phận · (b) mỗi bộ phận tự gõ.
     - 3.2 Cách tính gắn vào: (a) từng thiết bị (cột "Cách tính" ở Danh mục) · (b) từng bộ phận.
     - 3.3 Các cách tính: (a) theo bảng tiêu chuẩn (số cố định theo loại sự kiện + line + khoảng khách) · (b) theo khách (số khách × hệ số) · (c) theo bàn (số bàn = khách ÷ số khách mỗi bàn, làm tròn lên; × hệ số) · (d) theo món (danh mục món → loại chén/dĩa, đọc ô 14 Thực đơn BEO) · (e) theo thức uống (từ khóa ô 16 Thức uống → loại ly). Hệ số b, c có thể khác theo loại sự kiện.
     - 3.4 Cần ảnh ô 14, ô 16 của 1–2 BEO (che tên khách); một món có dùng nhiều loại chén/dĩa không.
   - **Người dùng trả lời (21/12/2026): "tôi chọn hết. không bỏ qua".**
     - 3.3: chọn đủ a, b, c, d, e.
     - 3.1, 3.2: hai phương án a/b loại trừ nhau; Claude đề xuất cách hiểu gộp, chờ người dùng xác nhận: 3.1 = danh sách chung, bộ phận được thêm loại riêng của mình; 3.2 = mỗi bộ phận có cách tính mặc định, từng thiết bị đổi được.
     - 3.4: chưa có ảnh, chưa trả lời câu nhiều loại chén/dĩa.
     - **3.1 người dùng xác nhận "đúng" (21/12/2026):** một danh sách loại sự kiện chung cho mọi bộ phận; bộ phận được thêm loại riêng, loại riêng chỉ bộ phận đó thấy.
     - **3.2 người dùng xác nhận "đúng" (21/12/2026):** mỗi bộ phận có cách tính mặc định; từng thiết bị đổi được sang cách khác.

## Còn mở từ trước

- Nút thu gọn cho bảng Sảnh / các khung thẻ Cài đặt (2a / 2b / 2c): người dùng chưa trả lời.
