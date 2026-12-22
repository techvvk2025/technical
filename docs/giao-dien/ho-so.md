# Giao diện màn hình chức năng Hồ sơ (đã chốt)

Tài liệu này ghi lại giao diện các màn hình chức năng của ứng dụng Hồ sơ đã chốt trên bản vẽ (canvas).
**Giao diện đã chốt.** Code đã có trang Danh sách hồ sơ (`/ho-so`) và Chi tiết (`/ho-so/:key`) theo giao diện cũ (TASK-153 chỉ tách file); phần theo bản vẽ mới (Tổng quan, Hướng dẫn vận hành, xem Word / Excel, dải báo lỗi…) chưa làm. Khi viết code cho phần nào phải hỏi kỹ phần đó, và mỗi phần code phải được duyệt trước.

- Bản vẽ gốc nằm ở `docs/giao-dien/ban-mau/` (các file `.dc.html`, cần trình xem canvas mới hiển thị đúng).
- Quy tắc chung giống `bao-tri.md` mục 1:
  - bỏ chữ giải thích;
  - nút và ô lọc nằm cùng hàng tiêu đề;
  - ngày dạng dd/mm/yyyy;
  - chữ in hoa trong code đổi thành chữ thường;
  - quy tắc điện thoại;
  - **font chung Be Vietnam Pro** (I5). Code hiện dùng font Inter (`public/ho-so.css`), phải đổi.
- Code hiện tại: `src/ho_so/page.rs` (`ListBody`, `row_view`, `AddDialog`/`AddForm`, `HoSoItemPage`/`ItemBody`) và `src/ho_so/logic.rs` (nhãn tình trạng).

## 1. Chung

- **Menu Hồ sơ:** Tổng quan · Danh sách hồ sơ · Hướng dẫn vận hành.
  - Mục "Thêm hồ sơ" đã đổi thành **"Hướng dẫn vận hành"** (việc thêm hồ sơ đã có nút "+ Thêm file / hồ sơ"). Đã đổi ở menu máy tính và tab dưới trên điện thoại.

- **Tên nút:** cả hai nút "＋ THÊM FILE / HỒ SƠ" (Danh sách) và "＋ FILE / GIA HẠN" (Chi tiết) đều đổi thành **"+ Thêm file / hồ sơ"**, vì cùng mở một cửa sổ có đủ hai chức năng gia hạn / thêm file và hạng mục mới.
- **Ai thấy nút (H4, đã chốt):** chỉ người có quyền "Thêm file / hồ sơ" ở Cài đặt ứng dụng (mặc định Người quản trị trở lên).
- Nút "+ File" ở từng hàng của Danh sách giữ tên ngắn; mở cùng cửa sổ, chọn sẵn hạng mục của hàng.
- Màu tình trạng: đã hết hạn đỏ, sắp hết hạn vàng, còn hiệu lực xanh, chưa có hạn xám.

## 2. Màn hình máy tính

### Danh sách hồ sơ (`/ho-so`)

- **Hàng tiêu đề:** "Danh sách hồ sơ" · ô tìm · ô chọn Loại hồ sơ · nút "+ Thêm file / hồ sơ".
- **Nút lọc tình trạng:** Đã hết hạn · Sắp hết hạn (≤ N ngày; N theo cài đặt ở Quản trị → Nguồn dữ liệu → ô Hồ sơ, mặc định 60) · Còn hiệu lực · Chưa có hạn · Tổng hồ sơ. Số nằm **sau** chữ.
- **Bảng:** STT · Danh mục · Loại · Tần suất · Hiệu lực đến · Tình trạng · nút "Xem hồ sơ ▸" / "+ File".
- **STT:** đánh 1, 2, 3… theo thứ tự hàng đang hiển thị, **không lấy STT của Sheet**. Lọc thay đổi thì STT đánh lại. Ô tìm chỉ tìm theo tên, loại, ghi chú; không tìm theo STT (H2).
- **Đã bỏ:** các chip TẤT CẢ / HẾT HẠN…, dòng "Hôm nay…", chú thích cuối bảng.

### Chi tiết hồ sơ (`/ho-so/:key`)

- **Hàng tiêu đề:** tên hạng mục + nhãn tình trạng · nút "‹ Danh sách hồ sơ" · "Tải file ⬇" · "+ Thêm file / hồ sơ".
- **Cột trái "Thư mục hồ sơ":** nhóm theo Loại kèm số hạng mục; mỗi hạng mục có chấm màu tình trạng; hạng mục đang xem tô nền.
- **Thông tin:** Loại + mức độ · Hiệu lực (từ → đến · tần suất) · Đơn giá · Ghi chú · Thư mục Drive.
- **Danh sách file:** Hiện hành / Bản cũ, ngày sửa, dung lượng.
- **Xem file (H3 trong bản đánh giá):**
  - PDF: thanh thu phóng (−, %, +, Vừa khung, Toàn màn hình ⤢), giống Xem BEO của Lịch tiệc. Nút Toàn màn hình tạm giữ, chỉ bỏ khi trình xem PDF riêng chạy được trên Android và iPhone.
  - Ảnh: xem trực tiếp.
  - **Word, Excel: xem được ngay trong trang (G4, đổi 16/12/2026; thay cho "chỉ có nút Tải file").**
    - Excel (đã chốt, khung `ChiTietHoSo_Excel`): hiện thành bảng kiểu của app trong khung xem. Đầu khung: tên file · nút "Toàn màn hình ⤢". Hàng tiêu đề đứng yên khi cuộn; cuộn ngang và dọc. Dưới cùng: dãy chọn sheet (sheet đang xem gạch trên, tô đậm) và số sheet ở góc phải.
    - Word (đã chốt, khung `ChiTietHoSo_Word`): hiện trong khung xem giống hệt PDF (nền xám, trang trắng, thanh thu phóng −, %, +, Vừa khung, Toàn màn hình ⤢).
    - Cách làm kỹ thuật (đổi file, lấy từ Drive…) người dùng quyết khi viết code.
    - **Đã làm (21/12/2026, nhánh `trinh-xem-file`):** trình xem riêng của app cho PDF, ảnh, Word .docx, Excel (.xlsx .xlsm .xls .xlsb .ods; server đọc bằng `calamine`). Khung xem nhúng trong trang chi tiết thay khung iframe cũ; nút "XEM TOÀN MÀN HÌNH ⤢" (thay "MỞ TOÀN MÀN HÌNH ↗") mở `/ho-so/:key/xem/:id`, thanh trên chỉ "✕ Đóng" (về chi tiết hồ sơ) và tên file. Thu phóng: chụm 2 ngón, hoặc − · mức % · + · Vừa khung. Excel: hàng tiêu đề (A, B, C…) đứng yên, dãy sheet ở dưới (sheet đang xem gạch trên, tô đậm), số sheet ở góc phải. Word cũ .doc chưa xem được (chỉ tải). Dải báo lỗi: "Không mở được file <tên>" · "Lý do: …" · Thử lại · Tải file ⬇.

> 🔒 **CHỐT trình xem file Hồ sơ (21/12/2026):** như CHỐT trình xem file ở `docs/giao-dien/lich-tiec.md` · nhánh `trinh-xem-file`
- **Điểm tự chọn (người dùng đồng ý 21/12/2026)** và **thư viện + giấy phép** của trình xem file: ghi chung ở `docs/giao-dien/lich-tiec.md`, mục "Xem phiếu BEO / layout".
  - Danh sách file mẫu (dùng chung cho mọi khung Chi tiết hồ sơ): Bien-ban-kiem-dinh-gaz-2025.pdf · Bang-do-ap-suat-gaz-2025.xlsx · Thong-bao-ket-qua-kiem-dinh-gaz-2025.docx (3 file Hiện hành) · 2 bản PDF cũ 2024, 2023.
- **Đã bỏ:** dòng đường dẫn "Hồ sơ kỹ thuật › … › …", chú thích chấm màu, chú thích xem PDF trên điện thoại.
- **Dải báo lỗi (`notice`) khi file không mở được (G4, đã chốt, khung `ChiTietHoSo_Loi`):** dải đỏ ở đầu khung xem, khung xem để trống.
  - Dòng 1: "Không mở được file <tên file>". Dòng 2: "Lý do: …" (chữ trong bản vẽ chỉ là mẫu; câu chữ từng lỗi như lỗi tải, mất quyền Drive, định dạng lạ do người dùng quyết khi viết code).
  - Nút: Thử lại · Tải file ⬇.
  - Điện thoại (đã chốt): chỉ vẽ riêng khung Excel `MChiTietHoSo_Excel` (bảng cuộn ngang, hàng tiêu đề đứng yên, nút ⤢, dãy sheet ở dưới). Xem Word và dải báo lỗi theo chuẩn điện thoại chung (giống khung xem PDF của `MChiTietHoSo`).

### Cửa sổ "Thêm file / hồ sơ"

- Hai nút chuyển chế độ: **Gia hạn / thêm file** · **Hạng mục mới**.
- **Gia hạn / thêm file:** Hạng mục * (chọn trong danh sách "Loại › Tên") · Hiệu lực hiện tại · Ngày bắt đầu * · Ngày kết thúc * · Đơn giá · File * · Hủy / Lưu.
- **Hạng mục mới:** Loại hồ sơ * · Mức độ ưu tiên · Tên hạng mục * · Tần suất (gõ tự do, có gợi ý) · Đơn giá · Ngày bắt đầu * · Ngày kết thúc * · Ghi chú · File * · Hủy / Lưu.
- Ngày kết thúc vẫn tự tính theo tần suất như code, sửa được.
- **Đã bỏ:** dòng giới thiệu, khung "Sẽ lưu … vào thư mục … trên Drive …", dòng "PDF, ảnh, Word, Excel · tối đa … MB", chữ "(tự tính theo tần suất, sửa được)". Nút "LƯU VÀO SHEET & DRIVE" đổi thành "Lưu".

### Hướng dẫn vận hành (bản mẫu, code chưa có)

Trang mới, bố cục giống Danh sách hồ sơ. Code viết sau.

- **Hàng tiêu đề:** "Hướng dẫn vận hành" · ô tìm · ô chọn Thiết bị · nút "+ Thêm hướng dẫn".
- **Nút lọc theo nhóm** (số sau chữ): Điện · Nước · PCCC · Thang máy · Điều hòa · Bếp · Tất cả.
- **Bảng:** STT (1, 2, 3… theo danh sách đang hiển thị) · Tên hướng dẫn · Nhóm · Thiết bị · Phiên bản · Cập nhật · nút "Xem hướng dẫn ▸" / "+ File".
- **Nguồn dữ liệu (H5, đã chốt):** như Hồ sơ: một tab Google Sheet riêng và một thư mục Drive riêng. Bản vẽ trang này là tạm thời. Tên tab, tên thư mục, các cột và các nhóm: chỉ hỏi khi người dùng yêu cầu viết code trang này.
- Các cột, các nhóm và nội dung mẫu trong bản vẽ do Claude tự đặt, chưa được duyệt, chưa có trong code.
- **Người dùng chốt (22/12/2026, "Ok" theo đề xuất):** nguồn = tab Sheet "HUONG DAN VAN HANH" trong file Sheet của Hồ sơ + thư mục Drive "Huong dan van hanh" trong thư mục Hồ sơ · cột: Tên hướng dẫn · Nhóm · Mã thiết bị · Phiên bản · Ngày cập nhật · File · Ghi chú · nhóm lọc dùng Nhóm thiết bị của Danh sách thiết bị (thay 6 nhóm mẫu) · quyền thêm như "Thêm file / hồ sơ".

## 3. Điện thoại

Đã chốt 5 màn hình: Danh sách hồ sơ, Chi tiết hồ sơ, Thêm file / hồ sơ (2 chế độ), Hướng dẫn vận hành.
Thanh dưới có 3 tab: Tổng quan · Danh sách hồ sơ · Hướng dẫn vận hành.

- **Danh sách:** nút "+ Thêm file / hồ sơ" cùng hàng tiêu đề; ô tìm và ô Loại 2 cột không nhãn; nút lọc tình trạng 2 cột, "Tổng hồ sơ" cả hàng; bảng đổi thành thẻ (STT, tên, nhãn tình trạng, loại, hiệu lực đến, tần suất, 2 nút).
- **Chi tiết:** "‹ Danh sách hồ sơ" ở đầu; cây "Thư mục hồ sơ" đổi thành một ô chọn (nhóm theo Loại); 2 nút Tải file / + Thêm file / hồ sơ chia một hàng; thông tin, danh sách file, khung PDF có thu phóng.
- **Hướng dẫn vận hành:** nút "+ Thêm" cùng hàng tiêu đề; ô tìm và ô Thiết bị 2 cột; nút lọc nhóm 3 cột, "Tất cả" cả hàng; danh sách thẻ (STT, tên, nhóm, thiết bị · phiên bản · cập nhật, 2 nút).
- **Thêm file / hồ sơ:** các ô xếp một cột, hai ô ngày (và Tần suất / Đơn giá) xếp 2 cột; nút chọn file ghi "Chọn file / chụp ảnh"; Hủy / Lưu chia đôi một hàng.

## 4. Khác biệt với code (cần hỏi kỹ trước khi viết code)

- STT tự đánh theo danh sách đang hiển thị, thay cho STT của Sheet.
- Đổi tên nút và bỏ các dòng chữ giải thích như trên.
- Bỏ giới hạn dung lượng hiển thị: [Suy luận] người dùng chỉ biết file quá lớn khi bấm Lưu và nhận lỗi.
- Điện thoại: cây thư mục đổi thành ô chọn, không còn chấm màu tình trạng.
- Mục menu "Thêm hồ sơ" đổi thành "Hướng dẫn vận hành": trang này code chưa có.
