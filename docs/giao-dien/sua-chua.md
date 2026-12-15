# Giao diện màn hình chức năng Sửa chữa — "MAINTENANCE REQUIRED" (đã chốt)

Tài liệu này ghi lại giao diện các màn hình chức năng của ứng dụng Sửa chữa đã được chốt trên bản vẽ (canvas).
Đây là căn cứ để viết code giao diện sau này. **Hiện mới chốt giao diện hiển thị.** Việc nối code làm ở bước sau.
Khi viết code cho phần nào phải hỏi kỹ phần đó, và mỗi phần code phải được duyệt trước.

Bản vẽ gốc nằm ở `docs/giao-dien/ban-mau/`: các file `.dc.html` chép từ canvas, chỉ để tham khảo, cần trình xem canvas mới hiển thị đúng.
Quy tắc chung (bộ lọc cùng dòng tiêu đề, bỏ chữ giải thích, ngày dd/mm/yyyy, chọn thiết bị chỉ trong danh sách, quy tắc điện thoại) giống `bao-tri.md` mục 1.

## 1. Tên ứng dụng và menu

- **"MAINTENANCE REQUIRED" là tên tạm** của ứng dụng Sửa chữa (thay cho "Phiếu sửa chữa"). Tên này sẽ đổi lại sau.
- Đã đổi ở các chỗ sau:
  - menu;
  - thẻ ở trang chủ (máy tính và điện thoại);
  - nút ứng dụng và tab trên điện thoại;
  - tiêu đề trang.
- Menu: Tổng quan · MAINTENANCE REQUIRED.
- **Đã bỏ mục "Tạo phiếu"** khỏi menu. Thay bằng nút "+ Tạo yêu cầu sửa chữa" trong trang danh sách.

## 2. Màn hình máy tính

### Danh sách MAINTENANCE REQUIRED (`src/sua_chua/page.rs`)

- **Dòng tiêu đề:** "MAINTENANCE REQUIRED" · ô tìm kiếm + Tìm · Hạng mục · **Tháng/Quý (mới)** · **Năm (mới)**.
- **Đã bỏ** nút "+ Báo sửa" ở dòng tiêu đề. Thay bằng nút "+ Tạo yêu cầu sửa chữa" ở dòng tab.
- **Tab:**
  - Chờ xử lý (N) · Đang sửa (N) · Đang chờ (N) · Đã đóng (N).
  - "+ Tạo yêu cầu sửa chữa" nằm cuối dòng tab, bên phải.
- **Mỗi phiếu là một thẻ**, gồm:
  - mức độ, trạng thái, mã, nhãn quá hạn / sắp quá hạn;
  - tên đối tượng và ID thiết bị;
  - vị trí · hạng mục;
  - mô tả;
  - bộ phận · người báo · giờ báo · số lượng · số ảnh;
  - nút Nhận sửa và Chi tiết.
- **Phân trang.**

### Báo sửa chữa (form tạo yêu cầu)

- **Thứ tự các ô:**
  1. Bộ phận yêu cầu / Người yêu cầu (chỉ xem).
  2. Hạng mục sửa chữa \*.
  3. Thiết bị trong danh sách (ô chọn có gợi ý, không bắt buộc).
  4. Đối tượng cần sửa.
  5. **Vị trí \***.
  6. Mô tả chi tiết tình trạng \*.
  7. Số lượng \* / Đơn vị.
  8. Mức độ yêu cầu (Cấp thiết · Kế hoạch tuần (mặc định) · Kế hoạch tháng).
  9. Hình ảnh tình trạng (tối đa 4 ảnh).
- **Nút:** Hủy / Gửi yêu cầu.
- **Tên form giữ "Báo sửa chữa".**
- **Đã bỏ ô "Khu vực".** Ô "Vị trí cụ thể" đổi tên thành "Vị trí".

### Chi tiết yêu cầu sửa chữa

- **Tên cửa sổ = tên hạng mục** của phiếu (ví dụ "Âm thanh"), không phải chữ "Chi tiết yêu cầu sửa chữa".
- **Thứ tự nội dung:**
  1. Mức độ · mã · trạng thái · tên đối tượng.
  2. Thông tin (3 cột): Hạng mục, Vị trí, Số lượng, Bộ phận · người yêu cầu, Báo lúc, Người nhận sửa, Kết thúc lúc.
  3. Thiết bị trong danh sách: bảo trì gần nhất, sửa chữa gần nhất, link "Lịch sử sửa chữa của thiết bị này".
  4. Mô tả tình trạng.
  5. Hình ảnh tình trạng + Thêm ảnh tình trạng.
  6. Ghi chú của kỹ thuật khi xác nhận.
  7. Kết quả / phản hồi của kỹ thuật, kèm vật tư (Dự kiến có: dd/mm/yyyy).
  8. Hình ảnh kết quả + Thêm ảnh kết quả.
  9. Dòng thời gian.
- **Hàng nút cuối cửa sổ, theo quyền và trạng thái** (S5 trong bản đánh giá; quyền lấy theo `allowed()` ở `src/sua_chua/logic.rs`):
  - Chờ xử lý, người có quyền xử lý: Xác nhận thông tin · Cần bổ sung · Từ chối (trái) — Nhận sửa · Đóng (phải). Khung `ChiTietPhieu_ChoXuLy`.
  - Đang sửa / Thiếu vật tư / Chờ nhà thầu, người đã nhận hoặc Admin: ⋯ (trong có "Trả lại hàng đợi") — Ghi kết quả · Đóng. "Ghi kết quả" mở cửa sổ Kết quả sửa chữa. Khung `ChiTietPhieu`, `MChiTietPhieu`.
  - Đề xuất hủy, Admin: Từ chối hủy · Duyệt hủy thiết bị · Đóng. Khung `ChiTietPhieu_DeXuatHuy`.
  - Người không có thao tác nào: chỉ "Đóng".
- **Ô lý do chỉ hiện khi bấm** Từ chối, Cần bổ sung hoặc Từ chối hủy (code bắt buộc ghi chú ở 3 việc này). Ô có nút Hủy và nút gửi (ví dụ "Gửi từ chối").
- **Đã bỏ** nút "Lưu ghi chú" và ô Ghi chú / lý do luôn hiện.
- **Đã bỏ** mục "Liên kết ảnh trong Sheet cũ".
- Điện thoại: mới vẽ trạng thái Đang sửa (`MChiTietPhieu`); 2 trạng thái còn lại dùng cùng cách, vẽ sau khi chốt bản máy tính.

### Kết quả sửa chữa (6 bản vẽ, mỗi bản chọn một kết quả)

Ô "Kết quả \*" có 6 lựa chọn, xếp lưới 2 cột:

| Lựa chọn | Tên trong code hiện tại | Các ô hiện thêm |
|---|---|---|
| Hoạt động bình thường | Hoạt động bình thường (DONE) | Cách xử lý \* · Hình ảnh kết quả \* (cả hai bắt buộc) |
| **Đang theo dõi** (mới) | chưa có | **Thời hạn theo dõi \*** (nút gợi ý 3 / 7 / 14 / 30 ngày + ô ngày dd/mm/yyyy) · Ghi chú · Hình ảnh · hết hạn thì tự đóng phiếu, không báo lại |
| Thiếu vật tư | Thiếu vật tư (WAITING_PARTS) | Vật tư / thiết bị cần mua \* (Loại · Tên · Số lượng · ×) · + Thêm dòng; **"Dự kiến có vật tư" là ô riêng, nằm ngoài khung vật tư**; Ghi chú · Hình ảnh |
| **Chờ nhà thầu phản hồi** | Chờ nhà thầu ngoài (WAITING_VENDOR) | Ghi chú (đã bỏ chữ "Nhà thầu") · Hình ảnh |
| **Không nhận phiếu này** | Không thực hiện (NOT_DONE) | Lý do \* · Hình ảnh |
| Hư hỏng, không sửa được, đề xuất hủy | (PROPOSE_SCRAP) | Lý do đề xuất hủy \* · Hình ảnh |

- Nút: Hủy / Lưu kết quả.
- **Đã bỏ chữ giải thích:**
  - "(không bắt buộc)";
  - "(bắt buộc: …)";
  - câu "Thiết bị chưa bị xóa hay ngưng ngay…" khi chọn Đề xuất hủy.

## 3. Điện thoại

Đã chốt:
- danh sách MAINTENANCE REQUIRED;
- Báo sửa chữa;
- Chi tiết yêu cầu sửa chữa;
- 6 bản Kết quả sửa chữa.

Cách trình bày:
- **Đầu trang và thanh dưới đáy** giống trang Tổng quan trên điện thoại. Thanh dưới có 2 tab: Tổng quan · MAINTENANCE REQUIRED.
- **Cửa sổ** hiện thành một thẻ trắng nằm giữa đầu trang và thanh dưới.
- **Chi tiết:**
  - thông tin chia 2 cột;
  - bảo trì gần nhất / sửa chữa gần nhất tách 2 dòng;
  - nút Đóng rộng hết chiều ngang.
- **Kết quả:**
  - 6 lựa chọn xếp 1 cột;
  - dòng vật tư thu nhỏ (Loại 88px · Tên co giãn · Số lượng 52px · ×);
  - 4 nút thời hạn theo dõi một hàng, ô ngày ở dòng dưới;
  - nút Hủy và Lưu kết quả rộng hết chiều ngang (Lưu rộng gấp đôi).

## 4. Khác biệt với code hiện tại (cần hỏi kỹ trước khi viết code)

- **Tên ứng dụng tạm "MAINTENANCE REQUIRED"**, menu bỏ "Tạo phiếu" (`src/components/nav.rs` hiện chưa có mục con cho Sửa chữa).
- **Bộ lọc mới:** Tháng/Quý và Năm cho danh sách.
- **Tab "Chờ xử lý":** code đang gọi nhóm này là "Mới" (gồm Mới, Đã xác nhận, Cần bổ sung).
- **Form Báo sửa chữa:**
  - bỏ ô Khu vực;
  - ô "Vị trí cụ thể" đổi tên thành "Vị trí";
  - code hiện có ô Khu vực bắt buộc theo điều kiện.
- **Chi tiết:**
  - tên cửa sổ lấy theo hạng mục;
  - bỏ nút "Lưu ghi chú"; "Trả lại hàng đợi" vào menu ⋯;
  - ô Ghi chú / lý do chỉ hiện sau khi bấm Từ chối, Cần bổ sung, Từ chối hủy (code đang hiện luôn, `src/sua_chua/page.rs`).
- **Kết quả sửa chữa:**
  - Thêm trạng thái **"Đang theo dõi"** và **thời hạn theo dõi**. Đã chốt: phiếu Đang theo dõi chỉ bộ phận kỹ thuật thấy, nên hết thời hạn thì **tự đóng phiếu, không báo lại**. Trạng thái khi tự đóng: chưa chốt (đề xuất "Hoàn thành").
  - "Hoạt động bình thường": bắt buộc ảnh kết quả và cách xử lý. Code hiện để không bắt buộc.
  - Đổi tên "Chờ nhà thầu ngoài" thành "Chờ nhà thầu phản hồi", "Không thực hiện" thành "Không nhận phiếu này". Nhãn trạng thái ở `src/sua_chua/logic.rs` cũng phải đổi theo.
  - Lựa chọn "Tiếp tục sửa" (code chỉ hiện khi phiếu đang chờ) chưa có trên bản vẽ.
