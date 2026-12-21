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

## Ghi nhận từ 2 phiếu BEO mẫu người dùng gửi (21/12/2026)

Không lưu file BEO vào repo (có tên khách thật). Chỉ ghi cách trình bày:
- **Thực đơn (ô 14):** mỗi set ghi một dòng đầu kèm số khách, ví dụ "Set Menu Mặn - Portion (x473 KHÁCH)", "Set Menu Chay - Portion (x08 khách)", "SET MENU MẶN X 500". Các món cách nhau bằng dòng `**`; mỗi món có tên tiếng Anh và tiếng Việt; một dòng có thể gộp 2 món bằng " - " (ví dụ "Bò Hầm Xốt Tiêu - Bánh Mì"). Tên món khác nhau giữa các tiệc.
- **Thức uống (ô 16):** chữ tự do, ví dụ "Nước ngọt, nước tinh khiết, bia … lon 330ml trong 2,5h", "Phục vụ bằng lon. Khui lon tại bàn", "Phục vụ bia bằng jug".
- **Sắp xếp (ô 18):** có số bàn và số khách mỗi bàn, ví dụ "Set up 47 bàn tròn (44 bàn chính thức, 03 bàn dự phòng) - 11 khách/bàn", "Set up 50 bàn chính thức, 03 bàn dự phòng (bàn/10 khách)".
- **Hình thức phục vụ (ô 20):** ví dụ "Dinner - Portion" (chia phần từng khách), "Phục vụ chia món tại bàn".
- **Số khách:** khách đảm bảo có thể ghi kèm "(473 khách Mặn + 08 khách Chay)".
- **Người dùng chọn (21/12/2026):**
  - 4a: Bếp tính theo **bảng từ khóa món**; mỗi từ khóa gắn một hoặc nhiều dụng cụ và số lượng (ví dụ "Súp" → chén súp + muỗng + dĩa lót; "Chè", "Kem" → chén tráng miệng; "Bánh Mì" → dĩa bánh mì). Món trong thực đơn chứa từ khóa thì cộng dụng cụ tương ứng.
  - 5a: hình thức phục vụ (ô 20) ảnh hưởng cách tính: "Portion" tính theo khách; "chia món tại bàn" thì món chia tính theo bàn, chén cá nhân vẫn tính theo khách.
  - 6a: số bàn đọc từ ô 18 Sắp xếp, gồm cả bàn dự phòng (ví dụ 47 = 44 chính thức + 03 dự phòng).
  - 7a: phần Chay tính riêng theo số khách chay (ví dụ x08).

## Còn mở từ trước

- **Nút thu gọn (người dùng chọn 21/12/2026: "có. dạng bảng đều thu gọn hết", tức 2c):** mọi khung dạng bảng trong thẻ Cài đặt CHECKS-CC-DC (Danh mục thiết bị, Thông số tiêu chuẩn, Sảnh – số line, và các bảng mới của task này) có nút **Ẩn ▴ / Hiện ▾**; mở trang thì **thu gọn hết**.

## Yêu cầu áp toàn app: nút Lưu và nút đồng bộ (người dùng nêu 21/12/2026)

Hai mục này không riêng CHECKS-CC-DC, nhưng người dùng yêu cầu ghi vào task này.

- **Nút sáng/mờ (người dùng chọn 2b):** mọi nút **"Lưu"** trong toàn app chỉ **sáng khi có thay đổi** so với dữ liệu đã lưu. Chưa thay đổi gì thì nút **mờ**, giống các nút đang mờ hiện nay.
- **Nút đồng bộ (người dùng trả lời câu 1: "các nút có cơ chế đồng bộ"; câu 3: "c đồng bộ app, đồng bộ sheet"):** mọi nút có cơ chế đồng bộ đổi tên để rõ chiều:
  - **"Đồng bộ app"** = lấy dữ liệu từ Google Sheet vào app. *(Người dùng xác nhận "đúng" 21/12/2026.)*
  - **"Đồng bộ sheet"** = ghi dữ liệu từ app lên Google Sheet. *(Người dùng xác nhận "đúng" 21/12/2026.)*
  - Các nút tìm thấy trong code (21/12/2026), cần rà lại đủ khi viết code:
    - QUẢN TRỊ → Nguồn dữ liệu, nút "Đồng bộ" mỗi dòng nguồn và nút "Đồng bộ" trong hộp xem trước: chiều Sheet → app (`src/components/settings/nguon_du_lieu/hang_nguon.rs`, `src/components/sheet_sync_modal.rs`).
    - Cài đặt Sửa chữa, nút "Đồng bộ ngay": chạy **cả hai chiều** (ghi thay đổi lên Sheet, nhập dòng mới từ Sheet, tải ảnh lên Drive) (`src/sua_chua/settings.rs`). **Người dùng chọn 2a (21/12/2026):** tách thành 2 nút "Đồng bộ app" và "Đồng bộ sheet".
- **Mở rộng (người dùng nêu 21/12/2026): "tất cả các nút không tự sáng. chỉ sáng khi có nội dung mới, thay đổi".** Áp cho mọi nút, không chỉ nút Lưu: nút chỉ sáng khi có nội dung mới hoặc thay đổi; không có thì mờ.
  - Với nút đồng bộ, Claude hiểu: "Đồng bộ app" sáng khi Sheet có dữ liệu mới/khác so với app; "Đồng bộ sheet" sáng khi app có thay đổi chưa ghi lên Sheet. *(Người dùng xác nhận "đúng" 21/12/2026.)*
  - **Người dùng chọn 2c (21/12/2026):** thêm nút nhỏ **"Kiểm tra"** cạnh nút đồng bộ; bấm thì app mới đọc Sheet để so. Trước khi bấm, nút "Đồng bộ app" mờ. *(Claude tự hiểu: "Đồng bộ sheet" không cần bấm Kiểm tra vì app tự biết mình có thay đổi chưa ghi — chờ người dùng xác nhận.)*
