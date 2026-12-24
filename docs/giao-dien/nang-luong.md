# Năng Lượng — ghi chú giao diện

Trạng thái: **đã chốt giao diện (người dùng xác nhận 16/12/2026, msg 20945)** — được viết code. Chỉ còn chờ ghi chú G5: cách tính **Điều kiện kiểm tra** và **tên cột Chỉ số điện tòa nhà**; hai phần này chưa viết code.

> 🔒 **CHỐT code Năng Lượng (23/12/2026):** Tổng quan, 4 trang số liệu, thẻ Trang chủ, Xuất Excel / CSV, đồng bộ từ Sheet (một chiều, app chỉ đọc), Nguồn dữ liệu, Cài đặt ứng dụng theo bản vẽ đã chốt 16/12/2026 · `src/nang_luong/` (tên cột khai một chỗ ở `cot.rs`), `src/home/card_nang_luong.rs`, commit f77e290

> 🔒 **CHỐT nút Ẩn ▴ / Hiện ▾ (người dùng nhắc 23/12/2026, theo câu "dạng bảng đều thu gọn hết" 21/12/2026):** 4 biểu đồ ở Tổng quan và bảng số liệu của 4 trang có nút Ẩn / Hiện; mở trang thì thu gọn, không nhớ lần trước; 6 ô số luôn hiện · `src/components/ui/nut_an_hien.rs`, `src/nang_luong/giao_dien/`

**Để trống, chờ bổ sung (người dùng 23/12/2026: "phần nào chưa có thì để trống. chờ bổ sung"):**

- Điều kiện kiểm tra, bảng số liệu bất thường, thanh tô đỏ, dòng trong ô "Cần xử lý hôm nay": chưa viết code.
- Chỉ số điện tòa nhà: menu, trang và nhóm nguồn đã có, bên trong ghi "Chờ bổ sung"; không dựng cột tạm.

**Điểm tự chọn (chờ duyệt, 23/12/2026):**

1. ~~Kỳ đang chạy chỉ so với cùng số ngày của kỳ kia~~ → **người dùng bỏ 23/12/2026**: so **tổng kỳ này với tổng cả kỳ kia**, tên kỳ luôn ghi năm ("tháng 11/2026"). Không ghi chú gì khi kỳ chưa hết (người dùng bỏ dòng ghi chú 23/12/2026).
2. App lấy tổng có sẵn trong Sheet, không tự tính lại. Thiếu ô tổng thì cảnh báo, ngày đó không vào Tổng quan.
3. Dòng có ngày nhưng chưa gõ chỉ số đồng hồ: bỏ qua, không báo lỗi. Ngày sau hôm nay: báo lỗi, không lấy.
4. Một ngày có 2 dòng trong Sheet: lấy dòng dưới, có cảnh báo. Có ở 2 nguồn cùng loại: lấy dòng đồng bộ sau.
5. Dòng đã xóa trên Sheet thì lần đồng bộ sau cũng xóa khỏi app. Mất hơn một nửa số ngày (đang có từ 20 ngày) thì dừng, Admin phải tick xác nhận.
6. Thiếu một cột bắt buộc là dừng, không ghi gì, báo tên cột. Mọi cột ở mục "Tên cột" đều bắt buộc, trừ CHỈ SỐ CỦ / CŨ (không đọc).
7. Biểu đồ khi chọn quý: 3 thanh cho 3 tháng. Ô chọn kỳ chỉ có Tháng / Quý nên chưa có biểu đồ theo năm.
8. File Excel ghi ô số thật (cộng được); xuất theo kỳ đang xem; phải có cả quyền Xuất file và quyền xem trang đó.
9. Kỳ này hoặc kỳ kia thiếu ngày số liệu thì ghi rõ số ngày thiếu cạnh phần trăm. Thẻ Trang chủ làm tròn, không có số lẻ.
10. Quyền mặc định: cả ba vai trò đều xem được; chỉnh ở Cài đặt ứng dụng › Năng Lượng. Đồng bộ chỉ Admin.
11. Nút Ẩn / Hiện: đổi kỳ thì khung đang mở vẫn mở; dòng tiêu đề bảng ghi kỳ và số ngày có số liệu.

## Đã chốt (15/12/2026)

- Ứng dụng mới tên **Năng Lượng**.
- Menu: mục NĂNG LƯỢNG đặt sau HỒ SƠ, trước QUẢN TRỊ.
- 6 mục con: Tổng quan · Điện · Nước thủy cục · Điện W Cafe · Nước thải · Chỉ số điện tòa nhà.
  - 5 mục sau ứng với 5 file Google Sheet cùng tên: ĐIỆN, NƯỚC THỦY CỤC, ĐIỆN W CAFE, NƯỚC THẢI, CHỈ SỐ ĐIỆN TÒA NHÀ.
  - Thứ tự 5 trang (chốt 16/12/2026): Điện · Nước thủy cục · Điện W Cafe · Nước thải · Chỉ số điện tòa nhà. Dùng thứ tự này ở menu, Nguồn dữ liệu, Cài đặt ứng dụng, Xuất.
- Trang chủ có thêm thẻ Năng Lượng (thành 5 thẻ). Nội dung thẻ: xem mục "Thẻ Năng Lượng ở Trang chủ (đã chốt)".

## Tên cột theo Google Sheet (người dùng gửi 15/12/2026)

- **ĐIỆN:** NGÀY · SỰ KIỆN · CHỈ SỐ THẤP ĐIỂM · CHỈ SỐ BÌNH THƯỜNG · CHỈ SỐ CAO ĐIỂM · CHỈ SỐ TIÊU THỤ THẤP ĐIỂM · CHỈ SỐ TIÊU THỤ BÌNH THƯỜNG · CHỈ SỐ TIÊU THỤ CAO ĐIỂM · TỔNG KW · TỔNG TIỀN THẤP ĐIỂM · TỔNG TIỀN BÌNH THƯỜNG · TỔNG TIỀN CAO ĐIỂM · TỔNG TIỀN · SỐ LINE SẢNH · USER NHẬP
  - Trong sheet, 3 cột "CHỈ SỐ TIÊU THỤ …" có xuống dòng trong tên cột.
- **NƯỚC THỦY CỤC:** NGÀY · CHỈ SỐ CỦ · CHỈ SỐ MỚI · TỔNG/M3 · ĐƠN GIÁ · THÀNH TIỀN · USER NHẬP
- **ĐIỆN W CAFE:** NGÀY · CHỈ SỐ ĐIỆN CHIẾU SÁNG · TỔNG CHIẾU SÁNG (Kw) · CHỈ SỐ ĐIỆN ODU 3F1 · TỔNG ODU 3F1 (Kw) · CHỈ SỐ ĐIỆN ODU 3F2 · TỔNG ODU 3F2 (Kw) · TỔNG W-CAFE (Kw) · USER NHẬP
- **NƯỚC THẢI:** NGÀY · CHỈ SỐ CŨ · CHỈ SỐ MỚI · TỔNG/M3 · USER NHẬP
- **CHỈ SỐ ĐIỆN TÒA NHÀ:** làm sau.

## Đã chốt thêm (15/12/2026)

- ~~Nhập chỉ số trên Google Sheet; app chỉ đọc và hiện (không có form nhập).~~ Thay ngày 24/12/2026, xem ngay dưới.

> **Nhập, sửa số liệu trong app (người dùng 24/12/2026: "năng lượng cũng chưa có dòng thêm sửa"), nhánh `nang-luong-nhap`, chờ người dùng xem ảnh.** Điểm tự chọn:
> 1. Nút **+ Thêm ngày** cạnh nút Xuất, nút **Sửa** ở từng ngày; quyền "Nhập, sửa số liệu", mặc định Người quản trị trở lên.
> 2. Chỉ nhập các ô gõ tay: chỉ số đồng hồ (bắt buộc), Sự kiện và Số line sảnh (Điện). Tổng, tiền do công thức trên Sheet tính; User nhập là tên người đang đăng nhập; đơn giá lấy theo dòng trên.
> 3. Ngày mới tự ghi lên Sheet; sửa thì chờ duyệt ở "Chờ duyệt ghi Sheet" (cùng luật Bảo trì). Số trong app chỉ đổi sau khi Sheet đã đổi; trong lúc chờ hiện ở khung "Chưa lên Google Sheet".
> 4. Sheet điền sẵn ngày thì điền vào dòng đó; chưa có thì thêm dòng dưới cùng, chép công thức dòng trên. Ngày nằm giữa mà Sheet thiếu dòng thì báo, không tự chèn (công thức dòng dưới sẽ lệch).
> 5. Dưới ô chỉ số hiện số ngày gần nhất; nhỏ hơn thì nhắc màu đỏ, vẫn cho lưu. Chưa có nút xóa ngày.
> 6. Email của khóa Google phải là Người chỉnh sửa của 4 file.
- Cột "CHỈ SỐ CỦ" / "CHỈ SỐ CŨ": người dùng trả lời "SAU NÀY BỎ CỘT NÀY".
- Mục "Chỉ số điện tòa nhà" hiện trên menu; trang đã vẽ khung tạm `NangLuong_ChiSoDienToaNha` (tên cột thật chờ người dùng gửi, G5).
- Tổng quan gồm: ô số theo kỳ lọc · so với kỳ trước · biểu đồ theo kỳ lọc (năm → tháng, tháng → ngày; xem mục "Biểu đồ"). Kỳ mặc định và cách đổi kỳ theo `tong-quan.md` (A12, J13).
- 6 ô số có 2 dòng so sánh (14px): so với kỳ trước; so với cùng kỳ năm trước.

> 🔒 **CHỐT cách so sánh (người dùng 23/12/2026):** tổng kỳ này so với tổng cả kỳ kia; tên kỳ ghi đủ tháng và năm · `src/nang_luong/logic.rs` (`o_so`, `ten_ky`), dùng chung cho Tổng quan và thẻ Trang chủ

- Thông báo số liệu bất thường: nằm giữa 6 ô số và biểu đồ; chỉ hiện khi có dòng tiêu thụ bất thường trong kỳ đang lọc. Bảng: Ngày · File · Lỗi · User nhập; bấm tên file mở trang file đó. Khung `NangLuong` (không có lỗi) và `NangLuong_BatThuong` (có lỗi).
- Ngưỡng cao/thấp bất thường: đổi tên thành **Điều kiện kiểm tra**; xem mục "Quản trị › Nguồn dữ liệu › Năng Lượng" bên dưới.

## Trên điện thoại (16/12/2026)

- Trang chủ điện thoại có thẻ Năng Lượng sau thẻ Hồ sơ (3 số + 2 dòng so sánh).
- Khung `MobileNangLuong` (Tổng quan) theo kiểu Bảo trì điện thoại; thanh dưới có 6 mục.
- Khung `MNangLuong_Dien` làm mẫu trang dữ liệu: mỗi ngày một thẻ (ngày · sự kiện · số line · Tổng Kw · Tổng tiền · bảng nhỏ Thấp điểm / Bình thường / Cao điểm · User nhập). Nước thủy cục, Điện W Cafe, Nước thải theo chuẩn điện thoại, không vẽ riêng.

## Trang dữ liệu (Điện, Nước thủy cục, Điện W Cafe, Nước thải)

- Hàng tiêu đề: tên trang, ô chọn Tháng/Quý, ô chọn Năm, nút **Xuất (Excel · CSV)** (đổi 16/12/2026, theo quyền Xuất file của ô Năng Lượng). Thêm ngày, Sửa: xem mục 24/12/2026 ở trên.
- Bỏ cột chỉ số cũ (CHỈ SỐ CỦ / CHỈ SỐ CŨ).
- Mỗi ngày một dòng (đã xác nhận). Trong app dòng mới nhất nằm trên cùng; trong sheet dòng mới luôn ở dưới cùng.
- Đã chốt khung: Tổng quan, Điện, Nước thủy cục, Điện W Cafe, Nước thải (khung rộng 2000px để thấy đủ 15 cột; trên màn hình nhỏ bảng cuộn ngang).

## Biểu đồ (đã chốt 16/12/2026, áp dụng cho mọi biểu đồ số liệu tương tự)

- Trục theo kỳ đang lọc: chọn **năm** thì trục là **tháng**; chọn **tháng** thì trục là **ngày**; chọn quý thì trục là 3 tháng của quý.
- Mỗi cột / thanh phải **ghi số** (ví dụ 3.379 Kw). Không vẽ cột trống không có số.
- Năng Lượng dùng **thanh ngang** trên cả máy tính và điện thoại: mỗi dòng gồm ngày (hoặc tháng) · thanh · số.
  - Hôm nay tô đậm; ngày có số bất thường tô đỏ (thanh và số).
  - Ngày chưa tới gom một dòng: "15/12 – 31/12: chưa có số liệu".
- Bảo trì giữ biểu đồ hoàn thành theo tuần khi chọn tháng (đã có số dưới cột).

## Số liệu mẫu (đồng bộ 16/12/2026)

- Hôm nay = 14/12/2026. Bỏ dòng 15/12 ở các trang dữ liệu.
- 6 ô số Tổng quan và thẻ trang chủ = tổng ngày 1–14/12 của các trang dữ liệu: Điện 46.675 Kw · Tổng tiền 102.478.500 đ · Nước thủy cục 795 m³ / 12.481.500 đ · Nước thải 647 m³ · W Cafe 2.006 Kw. Các % so sánh vẫn là số mẫu.
- Cột SỰ KIỆN và SỐ LINE SẢNH (sheet ĐIỆN) khớp với Lịch tiệc tháng 12 (ngày 7/12 không có tiệc).
- Khung `NangLuong_BatThuong` là cảnh có 3 dòng lỗi; ô số và biểu đồ của khung này tính cả số lỗi.
- Số liệu mẫu chỉ để vẽ; mọi phép tính làm ở phần code.

## Thẻ Năng Lượng ở Trang chủ (đã chốt)

- Máy tính: không còn rộng hết bề ngang (người dùng đổi 23/12/2026, xem `tong-quan.md` mục 2).
- Phạm vi: tháng này. 3 số: Điện (TỔNG KW) · W Cafe (TỔNG W-CAFE) · Nước (TỔNG/M3 nước thủy cục).
- Ghi chú 2 dòng, cỡ chữ 14px: so với tháng trước; so với cùng kỳ năm trước. Tăng màu cam đỏ ▲, giảm màu xanh ▼.

## Quản trị › Nguồn dữ liệu › Năng Lượng (đã chốt khung 15/12/2026)

Khung: `NguonDuLieu_NangLuong.dc.html`.

- Thêm thẻ **Năng Lượng** vào hàng thẻ Nguồn dữ liệu, sau Hồ sơ. Đã thêm vào cả 9 khung Nguồn dữ liệu cũ (4 khung chính + 5 khung mở rộng).
- Kiểm tra file giống thẻ Bảo trì: mỗi file một nhóm (Điện · Nước thủy cục · Điện W Cafe · Nước thải · Chỉ số điện tòa nhà = chưa có nguồn). Mỗi dòng có ID, vùng đọc, hàng tiêu đề, nhãn kiểm tra cột, trạng thái, tự đồng bộ, lần gần nhất, nút Kiểm tra kết nối · Đồng bộ · ⋯.
- Không có dòng "Ghi lên sheet" (24/12/2026: việc chờ ghi nằm ở "Chờ duyệt ghi Sheet").
- Khung mở rộng `NguonDuLieu_NangLuong_MoRong.dc.html`: lỗi từng dòng (Nước thủy cục), thiếu cột (Điện W Cafe), hướng dẫn cài đặt (Chỉ số điện tòa nhà; chia sẻ quyền Người xem). Lỗi mẫu là tạm.
- Số cột bắt buộc vẽ tạm (không tính cột chỉ số cũ): Điện 15 · Nước thủy cục 6 · Điện W Cafe 9 · Nước thải 4.
- Khung lỗi hệ thống: dòng "Ảnh hưởng" ghi riêng ảnh hưởng của từng nguồn (Bảo trì · MAINTENANCE REQUIRED · Lịch tiệc · Hồ sơ · Năng Lượng 4 nguồn), không ghi chung chung.
- **Điều kiện kiểm tra** nằm dưới cùng của thẻ Năng Lượng:
  1. Điều kiện 1 · Lịch tháng: dùng lịch tháng xác định ngày có sự kiện và tổng số line sảnh; kỳ chọn vượt quá dữ liệu lịch tháng thì bỏ qua điều kiện này.
  2. Điều kiện 2 · Trung bình theo loại ngày (Có sự kiện / Không sự kiện / Setup), loại ngày lấy từ sheet ĐIỆN.
  3. Điều kiện 3 · Đối chiếu Lịch tiệc (thêm 16/12/2026): so cột SỰ KIỆN và SỐ LINE SẢNH (sheet ĐIỆN) với Lịch tiệc cùng ngày. Lệch thì báo trong dòng "số liệu tiêu thụ bất thường" ở Tổng quan. Mỗi dòng có công tắc Kiểm tra và ô sửa được (câu điều kiện của SỰ KIỆN; số line lệch cho phép của SỐ LINE SẢNH, mặc định 0). Nội dung điều kiện do người dùng sửa sau.
  4. Ngưỡng từng số đo (Điện · Nước thủy cục · Điện W Cafe · Nước thải): cao / thấp bất thường.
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

- Điều kiện 3 · Đối chiếu Lịch tiệc (ghi lại để người dùng viết điều kiện báo lỗi; cách tính làm ở phần code):
  - Lịch tiệc có tiệc mà SỰ KIỆN trống, hoặc SỰ KIỆN có mà Lịch tiệc không có tiệc → báo bất thường.
  - SỐ LINE SẢNH lệch với tổng LINES các tiệc cùng ngày trong Lịch tiệc quá số cho phép → báo bất thường.
  - [Chưa xác minh] Cách tính "tổng line" của một ngày (cộng LINES các tiệc FELIX; tiệc NORA không có LINES) là cách vẽ số liệu mẫu, chưa phải quy tắc đã chốt.

### Chỉ số điện tòa nhà (tạm)

- Khung `NangLuong_ChiSoDienToaNha.dc.html`, có nhãn "Dữ liệu tạm".
- Cột tạm: NGÀY · ĐỒNG HỒ CON 1 (Kw) · ĐỒNG HỒ CON 2 (Kw) · ĐỒNG HỒ CON 3 (Kw) · TỔNG ĐỒNG HỒ CON (Kw) · USER NHẬP. Tên và số cột thật chờ người dùng gửi.
- Nguồn dữ liệu: vẫn "Chưa có nguồn".
