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
   - Câu hỏi và phương án: xem tin nhắn 21/12/2026, ghi lại khi người dùng chọn.

## Còn mở từ trước

- Nút thu gọn cho bảng Sảnh / các khung thẻ Cài đặt (2a / 2b / 2c): người dùng chưa trả lời.
