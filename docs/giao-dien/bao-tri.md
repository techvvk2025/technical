# Giao diện màn hình chức năng Bảo trì (đã chốt)

Tài liệu này ghi lại giao diện các màn hình chức năng của ứng dụng Bảo trì đã được chốt trên bản vẽ (canvas).
Đây là căn cứ để viết code giao diện sau này; mỗi phần code phải được duyệt trước. Code đã có (theo tên commit trên `main`): đổi tên menu 6 mục (TASK-117), Tổng quan (TASK-122), Danh sách thiết bị + form Thêm/Sửa/Ẩn + Chi tiết có trường Loại (TASK-123), ô ngày dd/mm/yyyy dùng chung (TASK-121). Phần còn lại ở mục 5.

Bản vẽ gốc nằm ở `docs/giao-dien/ban-mau/` (các file `.dc.html` chép từ canvas, chỉ để tham khảo; cần trình xem canvas mới hiển thị đúng).
Trang chủ và trang Tổng quan: xem `tong-quan.md`.

## 1. Quy tắc chung (áp dụng cho mọi màn hình sau này)

- **Tên cột theo dữ liệu thật trong Google Sheet:**
  - "Nhóm" (Nhóm thiết bị) = ÂM THANH, ÁNH SÁNG…
  - "Loại" = AMPLY, CÔNG SUẤT, LOA FULL, LOA SUB…
  - Chỉ đổi tên hiển thị. Cách tính toán trong code giữ nguyên.
- **Bộ lọc nằm cùng dòng với tiêu đề** (máy tính). Ô lọc vừa với chữ, nhãn nằm bên trái ô, không để khoảng trống thừa. Đẩy nội dung sát lên tiêu đề.
- **Bỏ chữ giải thích**: dòng mô tả dưới tiêu đề, dòng tóm tắt, dòng chú thích màu, phụ đề giải thích dưới tên thẻ.
- **Ngày hiển thị dạng ngày/tháng/năm** (dd/mm/yyyy).
- **Ô nhập ngày (B1, đã chốt):** gõ được dd/mm/yyyy, có nút mở lịch; dùng chung cho mọi form.
- **Ô chọn thiết bị trong form**: có gợi ý khi gõ, chỉ chọn được thiết bị có trong danh sách, không nhập tay. Tên thiết bị (và vị trí nếu cần) tự điền, không sửa được.
- **Số đánh dấu màu tím** trên bản vẽ chỉ để duyệt, không phải giao diện thật (tắt bằng tùy chọn `soDanhDau`).
- **Điện thoại**: bảng chuyển thành danh sách thẻ; ô lọc xếp lưới 2 cột ngay dưới tiêu đề, không có nhãn chữ (tên nằm trong lựa chọn đầu: "Tất cả loại"…); tiêu đề 20px; ô và nút cao 38px; thu gọn khoảng trắng.

## 2. Menu Bảo trì

Tổng quan · Danh sách thiết bị · Kế hoạch năm · Lịch bảo trì tháng · Lịch sử bảo trì · Lịch sử sửa chữa.

- **Đã bỏ "Nhập / Xuất"** khỏi menu (máy tính và thanh dưới điện thoại). Nút Xuất Excel/CSV ở từng trang vẫn giữ.
- Đổi tên so với code (`src/components/nav.rs`): Thiết bị → Danh sách thiết bị; Lịch tháng → Lịch bảo trì tháng; Lịch sử → Lịch sử bảo trì; Sửa chữa → Lịch sử sửa chữa.
- Đã chốt (B2): menu ghi "Kế hoạch năm", tiêu đề trang ghi "Kế hoạch bảo trì năm".

## 3. Từng màn hình (máy tính)

### Danh sách thiết bị (`src/pages/equipment.rs`)

> 🔒 **CHỐT ý (24/12/2026):** rê chuột vào dòng hiện ảnh thiết bị, bấm cả dòng mở chi tiết · nhánh `thiet-bi-anh`, `thiet_bi/{bang,xem_nhanh}.rs`, `chi_tiet/anh.rs`, `src/server/anh_thiet_bi.rs`, migration `0052`
>
> Điểm tự chọn (chờ duyệt): mỗi thiết bị một ảnh, thêm / đổi / bỏ ở trang Chi tiết (quyền Sửa thiết bị) · ảnh nén còn cạnh 1024 px, giữ trong database của app, không thêm cột vào Sheet · chờ 0,15 giây mới hiện · dòng chưa có ảnh thì không hiện gì · Ctrl + bấm mở tab mới · đang bôi chữ để chép thì không mở · điện thoại hiện ảnh nhỏ ngay trên thẻ · đổi, bỏ ảnh ghi vào Lịch sử thay đổi, ảnh cũ giữ trong database.

- Dòng tiêu đề: "Danh sách thiết bị" · lọc Nhóm thiết bị, Loại, Vị trí, Tần suất · Xóa bộ lọc · Xuất (Excel/CSV) · "+ Thêm thiết bị".
- Đã bỏ ô tìm kiếm.
- Dòng "1.500 thiết bị · 30 thiết bị mỗi trang". Bảng gọn (dòng thấp), 30 dòng mỗi trang.
- Cột: ID · Tên thiết bị · Nhóm · **Loại (mới)** · Vị trí · Mã tài sản · Tần suất.
- **Sắp xếp (D3, J3 — tính năng, giữ):** bấm tiêu đề cột để sắp xếp tăng / giảm; bấm mã thiết bị để mở Chi tiết. **Không** ghi dòng chữ hướng dẫn "Bấm tiêu đề cột để sắp xếp…" trên giao diện.
- Phân trang "Trang 1 / 50".

> **Sửa ngay trong danh sách, ô Mã QR (người dùng 24/12/2026: "thêm, sửa thiết bị trong danh sách … thêm ô mã QR vào trong này"), nhánh `thiet-bi-sua`, chờ người dùng xem ảnh.** Điểm tự chọn: nút Sửa ở cuối mỗi dòng (cả điện thoại), dùng lại form Sửa của trang Chi tiết, theo quyền "Sửa thiết bị" · ô Mã QR nằm cạnh Kế hoạch bảo trì, ai xem được Chi tiết đều thấy; thiết bị có ở nhiều mẫu thì lấy mẫu sửa gần nhất; nút Tải ảnh, In tem, Tạo mã QR theo quyền Tạo mã QR code.

### Thêm thiết bị / Sửa thiết bị / Ẩn thiết bị (`src/components/equipment_form.rs`, `src/pages/equipment_detail.rs`)

- Thêm: Mã thiết bị (ID) · Tên thiết bị · Nhóm thiết bị · **Loại (mới)** · Vị trí (không bắt buộc) · Mã tài sản (không bắt buộc) · Tần suất bảo trì · Hủy / Thêm thiết bị. Hai ô một hàng.
- **Loại (B4, đã chốt):** bắt buộc, chọn trong danh sách các Loại đã có; không gõ loại mới trong app. [Suy luận] Loại mới phải thêm trên Google Sheet trước rồi đồng bộ.
- **Ghi Sheet (B5, sửa theo E4):** thêm thiết bị trong app thì ghi dòng mới lên sheet Danh sách thiết bị; sửa thiết bị thì chờ Admin duyệt (xem cuối đoạn). Ghi lỗi: vẫn lưu trong app, đánh dấu "chờ ghi sheet", tự ghi lại ở lượt đồng bộ sau. Ẩn thiết bị không ghi sheet. **Đã kiểm (F4):** ứng dụng hiện **chỉ đọc** Google Sheet (quyền `spreadsheets.readonly`, `src/server/sheets.rs:71`). **Cập nhật theo quy tắc ghi ngược (E4, `quan-tri.md` mục 1):** thêm thiết bị thì ghi dòng mới; sửa thiết bị thì chờ Admin duyệt từng dòng rồi mới ghi.
- Sửa: như Thêm nhưng không có ô ID (có dòng "Thiết bị A0004" ở đầu), nút "Lưu thay đổi".
- Ẩn: "Ẩn thiết bị này?" · ô thông tin thiết bị (ID, tên, nhóm · loại · vị trí) · câu giải thích từ code · Hủy / Ẩn thiết bị.

### Chi tiết thiết bị (`src/pages/equipment_detail.rs`)

- "← Danh sách thiết bị" · ID, tên, nhãn Nhóm + Loại · nút Sửa, Ẩn thiết bị.
- Thanh Sửa chữa: tình trạng · Báo hỏng · Lịch sử sửa chữa.
- Thông tin (Nhóm, Loại, Vị trí, Mã tài sản, Tần suất) · Kế hoạch bảo trì (gần nhất, kỳ tiếp theo, ô T1–T12).
- Lịch sử bảo trì (Ngày · Hình thức · Nội dung · Người thực hiện) · Lịch sử thay đổi.
- Bỏ phụ đề giải thích và chú thích màu.

### Kế hoạch bảo trì năm (`src/pages/annual.rs`)

- Dòng tiêu đề: "Kế hoạch bảo trì năm" · lọc **Loại** (thay ô Tháng), Nhóm thiết bị · Xóa bộ lọc · Năm · Xuất.
- Nút trạng thái: "Tổng thiết bị trong bộ lọc (N)" · "Tổng kế hoạch (N)" · Quá hạn · Hoàn thành.
- **Đã bỏ** dòng tóm tắt năm và dòng chú thích màu.
- Cột: ID · Tên thiết bị · Loại · Nhóm · Gần nhất · T1–T12 (bỏ cột Tần suất trên trang này).

### Lịch bảo trì tháng (`src/pages/monthly.rs`)

- Dòng tiêu đề: "Lịch bảo trì tháng" · Loại, Nhóm thiết bị · Xóa bộ lọc · ‹ Tháng 12/2026 › · Bảng / Lịch · Xuất.
- Bỏ ô lọc Tháng (đã có nút chọn tháng). Nút trạng thái như Kế hoạch năm.
- Chế độ Bảng: ID · Tên · Loại · Nhóm · Tuần 49–53 (kèm khoảng ngày).
- Chế độ Lịch: mỗi tuần một thẻ (số tuần, khoảng ngày, dải T2–CN, số thiết bị, các ô "mã · tên" 3 cột).

### Lịch sử bảo trì (`src/pages/history.rs`)

- Dòng tiêu đề: "Lịch sử bảo trì" · Loại, Nhóm thiết bị, Tháng · Xóa bộ lọc · Năm · Xuất · "+ Thêm lần bảo trì".
- **Đã bỏ** ô lọc Nguồn dữ liệu và cột Nguồn; bỏ dòng tóm tắt và câu giải thích "Kỳ kế tiếp".
- Cột: Ngày · ID · Tên thiết bị · Loại · Nhóm · Hình thức · Nội dung · Người thực hiện · Kỳ kế tiếp · Xóa.

### Form "Bảo trì thiết bị" và "Xóa lần bảo trì" (`src/components/history_forms.rs`)

- Bảo trì thiết bị (đổi tên từ "Thêm lần bảo trì"): Thiết bị (ID, chọn có gợi ý) · **Tên thiết bị (mới, tự điền)** · Ngày bảo trì (dd/mm/yyyy) · Hình thức · Nội dung bảo trì · Người thực hiện · Người hỗ trợ · Ghi chú · Hủy / Thêm.
- **Người thực hiện** mặc định là người tạo phiếu hoặc nhận phiếu (form này: người đang đăng nhập). **Người hỗ trợ** chọn trong danh sách người của bộ phận được chọn ở Cài đặt ứng dụng › Bảo trì › "Bộ phận người hỗ trợ"; mặc định là bộ phận kỹ thuật, đổi được sang bộ phận khác.
- Điểm tự chọn (chờ duyệt): Người thực hiện vẫn sửa được · chọn được nhiều người hỗ trợ, ghi cách nhau dấu phẩy · danh sách là tài khoản đang hoạt động của bộ phận · chưa đặt Bộ phận kỹ thuật thì lấy bộ phận duy nhất có tên chứa "kỹ thuật".

> 🔒 **CHỐT Người thực hiện / Người hỗ trợ (người dùng, 23/12/2026; đã chốt từ đầu nhưng trước đây docs không ghi):** · `src/api/history.rs`, `src/pages/bao_tri/lich_su/form_bao_tri.rs`, `src/sua_chua/giao_dien/cai_dat_ky_thuat.rs`, `migrations/0044_bo_phan_ho_tro_bao_tri.sql`, nhánh `luu-nhanh`

- Xóa lần bảo trì: ô thông tin (ID, tên, ngày) · câu cảnh báo từ code · Hủy / Xóa.

### Lịch sử sửa chữa (`src/pages/repairs.rs`)

- Đổi tên từ "Sửa chữa" (code). Bộ lọc giống Lịch sử bảo trì: Loại, Nhóm thiết bị, Tháng · Xóa bộ lọc · Năm · Xuất · "+ Thêm lần sửa chữa".
- **B9 (đã chốt):** ai được thêm theo dòng "Sửa chữa thiết bị" ở Cài đặt ứng dụng. Danh sách gồm sheet Lịch sử sửa chữa, dòng thêm tay, và phiếu MAINTENANCE REQUIRED đã Hoàn thành có gắn thiết bị.
- Cột: Ngày ghi nhận · ID · Thiết bị / sự cố (+ vị trí) · Loại · Nhóm · Tình trạng / mã lỗi · Xử lý (Nguyên nhân / Phương án) · Sau sửa chữa (Bắt đầu / Xong) · Người nhập.
- Form "Sửa chữa thiết bị" (mới, code hiện chỉ xem): Thiết bị (ID) · Tên thiết bị · Vị trí · Ngày ghi nhận · Tình trạng / mã lỗi · Nguyên nhân · Phương án · Tình trạng sau sửa chữa · Ngày bắt đầu · Ngày xong · Người nhập · Hủy / Thêm. Tên ô đã đối chiếu với cột Sheet (xem B8 bên dưới).

> 🔒 **CHỐT "Thêm lần sửa chữa" (người dùng chọn 1b 2a 3a 4a):**
> - **1b:** dòng mới "Sửa chữa thiết bị" (`maintenance.repair_add`) dưới Lịch sử sửa chữa ở Cài đặt ứng dụng, vai trò thấp nhất Người theo dõi (VIEWER); ai được bật ở Cài đặt ứng dụng thì dùng được, không cần ngoại lệ trên vai trò. Hàm máy chủ kiểm quyền theo dòng này.
> - **2a:** dòng thêm tay chỉ lưu trong app (bảng `repair_log_entries`, nhóm `lich_su_sua_chua`), không ghi lên Google Sheet. Ghi nhật ký thao tác ở DB chính ngay sau khi lưu. Đồng bộ Sheet không xóa, không ghi đè dòng thêm tay.
> - **3a:** dòng mới "Xóa lần sửa chữa" (`maintenance.repair_delete`), vai trò thấp nhất Người quản trị (EDITOR), ngoại lệ không mở được. Chỉ xóa dòng thêm tay; dòng từ Sheet và dòng phiếu MAINTENANCE REQUIRED không xóa được.
> - **4a:** chọn thiết bị theo ID trong danh sách thiết bị (bảng tra `equipment_lookup`); Tên thiết bị và Vị trí tự điền, chỉ xem.
>
> **Điểm tự chọn khi viết code (người dùng đồng ý cả 7 điểm, 21/12/2026):**
> - Mặc định khi tạo: "Sửa chữa thiết bị" bật cho Admin + Người quản trị (Admin bật thêm Người theo dõi ở Cài đặt ứng dụng); "Xóa lần sửa chữa" bật cho Admin + Người quản trị (`apps::INITIAL_ROLES_FROM`).
> - Dòng giữ chỗ cũ `maintenance.repairs_edit` ở bảng Cài đặt ứng dụng thay bằng `maintenance.repair_add` + `maintenance.repair_delete`.
> - Đánh dấu dòng tay: cột `origin` ('sheet' | 'manual') + `created_by` (`migrations_nhom/lich_su_sua_chua/0003_dong_them_tay.sql`); dấu vân tay `manual:<id>`. Code đồng bộ Sheet không sửa (chỉ thêm / sửa theo dấu vân tay, không xóa).
> - Kiểm khi lưu: bắt buộc Thiết bị, Ngày ghi nhận, Tình trạng / mã lỗi. Ngày không sau hôm nay; Ngày bắt đầu không trước Ngày ghi nhận; Ngày xong không trước Ngày bắt đầu (chưa có ngày bắt đầu thì không trước Ngày ghi nhận). Độ dài tối đa: Tình trạng 500, Nguyên nhân 1000, Phương án 1000, Tình trạng sau sửa chữa 500 ký tự.
> - Người nhập lưu theo tên đầy đủ của tài khoản (máy chủ tự điền, không lấy từ trình duyệt). Tên thiết bị lưu vào cột `title`, Vị trí lấy từ danh sách thiết bị lúc thêm.
> - Bảng: khi được Xóa, thêm cột Xóa 6% (Thiết bị 15→12, Xử lý 17→14); dòng không xóa được ghi "Sheet" hoặc "Phiếu". Thẻ điện thoại: nút Xóa cạnh ngày.
> - Bố cục form: Tên thiết bị | Vị trí cùng hàng, Ngày bắt đầu | Ngày xong cùng hàng (điện thoại xếp 1 cột).

## 4. Điện thoại

Đã chốt 6 màn hình: Danh sách thiết bị, Kế hoạch năm (mỗi thiết bị có lưới T1–T12 6×2), Lịch bảo trì tháng (5 ô tuần), Lịch sử bảo trì, Lịch sử sửa chữa, Chi tiết thiết bị.

- Đầu trang và thanh dưới đáy giống trang Tổng quan trên điện thoại; thanh dưới có 6 tab theo tên mới.
- **Không vẽ riêng (G2, đã chốt):** chế độ "Lịch" của Lịch bảo trì tháng và các cửa sổ (Thêm/Sửa/Ẩn thiết bị, Bảo trì thiết bị, Xóa lần bảo trì, Sửa chữa thiết bị) trên điện thoại theo chuẩn điện thoại chung: cửa sổ là thẻ trắng giữa đầu trang và thanh dưới, ô xếp 1 cột, nút rộng hết chiều ngang.

## 5. Khác biệt với code hiện tại (cần làm khi viết code)

> 🔒 **CHỐT lọc có điều kiện + bỏ nhập CSV (đã có trong docs, code xong 22/12/2026):** · `src/api/plan.rs` (`HistoryFacets`), `src/server/history.rs`, `src/server/repair_history.rs`, `src/api/import.rs`, nhánh `bao-tri-loc-dieu-kien`

- ~~**Bộ lọc có điều kiện** (xem `tong-quan.md`)~~: đã làm ở cả 5 trang. Danh sách thiết bị, Kế hoạch năm, Lịch tháng có từ trước (TASK-211, `plan_page::facets`); Lịch sử bảo trì, Lịch sử sửa chữa xong 22/12/2026: Loại, Nhóm, Tháng chỉ còn giá trị có dữ liệu trong năm đang xem (`HistoryFacets`).

- ~~Thêm trường **Loại** cho thiết bị (cột, ô lọc, form)~~: đã làm (TASK-123).
- ~~Bỏ trang Nhập / Xuất khỏi menu và **bỏ chức năng nhập CSV**~~: xong 22/12/2026. Dòng đã nhập trước đây và bảng nhật ký nhập (`import_logs`) giữ nguyên. Trang `/import-export` còn khung Xuất dữ liệu (`quan-tri.md`), không có trong menu.
- ~~Ô chọn thiết bị chỉ chọn trong danh sách; ô Tên thiết bị tự điền~~: đã làm (`src/components/ui/device_picker.rs`).
- ~~Ô ngày hiển thị dd/mm/yyyy bằng ô dùng chung~~ (I2): xong 22/12/2026, không còn ô ngày riêng của trình duyệt (3 ô cuối: Quét mail lịch tiệc, Thêm file / hồ sơ ×2).
- ~~Lịch sử sửa chữa: thêm bộ lọc, nút Xuất, form thêm mới~~: đã làm (mục 3).
- ~~Đổi tên menu và tiêu đề như mục 2~~: đã làm (TASK-117).

## Chốt thêm từ bản đánh giá (nhóm 3)

- **B3:** Danh sách thiết bị giữ quyết định **không có ô tìm kiếm**; tìm bằng bộ lọc.
- **B6 (đã chốt):** mọi dòng ở Lịch sử bảo trì đều có nút Xóa, kể cả dòng đọc từ Sheet; xóa trong app thì xóa luôn dòng trên Sheet (cùng luật B7).
> 🔒 **CHỐT code B6, B7 (23/12/2026):** mọi dòng Lịch sử bảo trì xóa được; dòng có trên Sheet chỉ bị xóa trên Sheet sau khi Admin duyệt. Nhận dòng theo ngày + ID + hình thức + nội dung (và thứ tự nếu giống hệt) · `src/server/history.rs`, `src/server/ghi_sheet/`

- **B7:** Xóa một lần bảo trì tạo trong app thì **xóa luôn dòng đã ghi lên Google Sheet** — **sau khi Admin duyệt** (J7, quy tắc ghi ngược ở `quan-tri.md` mục 1). Code hiện chỉ đọc Sheet (F4); xóa dòng Sheet theo khóa nào: hỏi khi viết code.
- **B8:** Form "Sửa chữa thiết bị" **bỏ ô Sự cố** (Sheet không có cột này; nội dung ghi vào "Tình trạng / mã lỗi"). Ô "Người nhập" tự điền tên người đang đăng nhập, chỉ xem. Các ô khớp cột Sheet: NGÀY GHI NHẬN, NGÀY BẮT ĐẦU SỬA CHỮA, NGÀY HOÀN THÀNH SỬA CHỮA, ID THIẾT BỊ, TÊN THIẾT BỊ, VỊ TRÍ, TÌNH TRẠNG/ MÃ LỖI, NGUYÊN NHÂN, PHƯƠNG ÁN SỬA CHỮA, TÌNH TRẠNG SAU SỬA CHỮA, NGƯỜI NHẬP (`src/server/sheet_sync/parse.rs`). **Đã làm.**
