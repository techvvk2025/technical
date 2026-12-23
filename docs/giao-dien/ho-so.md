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

### Hướng dẫn vận hành (`/ho-so/huong-dan`, đã có code 22/12/2026)

Trang mới, bố cục giống Danh sách hồ sơ.

- **Hàng tiêu đề:** "Hướng dẫn vận hành" · ô tìm · ô chọn Thiết bị · nút "+ Thêm hướng dẫn".
- **Nút lọc theo nhóm** (số sau chữ): Điện · Nước · PCCC · Thang máy · Điều hòa · Bếp · Tất cả.
- **Bảng:** STT (1, 2, 3… theo danh sách đang hiển thị) · Tên hướng dẫn · Nhóm · Thiết bị · Phiên bản · Cập nhật · nút "Xem hướng dẫn ▸" / "+ File".
- **Nguồn dữ liệu (H5, đã chốt):** như Hồ sơ: một tab Google Sheet riêng và một thư mục Drive riêng. Bản vẽ trang này là tạm thời. Tên tab, tên thư mục, các cột và các nhóm: chỉ hỏi khi người dùng yêu cầu viết code trang này.
- Các cột, các nhóm và nội dung mẫu trong bản vẽ do Claude tự đặt, chưa được duyệt, chưa có trong code.
- **Người dùng chốt (22/12/2026, "Ok" theo đề xuất):** nguồn = tab Sheet "HUONG DAN VAN HANH" trong file Sheet của Hồ sơ + thư mục Drive "Huong dan van hanh" trong thư mục Hồ sơ · cột: Tên hướng dẫn · Nhóm · Mã thiết bị · Phiên bản · Ngày cập nhật · File · Ghi chú · nhóm lọc dùng Nhóm thiết bị của Danh sách thiết bị (thay 6 nhóm mẫu) · quyền thêm như "Thêm file / hồ sơ".
- **Đã làm (22/12/2026, nhánh `ho-so-huong-dan`):** trang `/ho-so/huong-dan` (bảng / thẻ điện thoại, lọc nhóm, ô Thiết bị, ô tìm), cửa sổ "Thêm hướng dẫn" và "+ File", xem file bằng trình xem của app (`/ho-so/huong-dan/xem/:id`, "✕ Đóng" về danh sách), menu Hồ sơ (máy tính và tab dưới điện thoại): Danh sách hồ sơ · Hướng dẫn vận hành. Code: `src/ho_so/huong_dan/` (`api.rs` 3 hàm server, `logic.rs`, `server.rs` gồm `POST /ho-so/huong-dan/them`, `giao_dien/{trang,hang,them,xem}.rs`), CSS `.ho-so .hd*` trong `public/ho-so.css`.
- **Điểm tự chọn (chờ duyệt):**
  1. Chưa có tab "HUONG DAN VAN HANH": app chỉ báo (câu nêu đủ 7 cột cần tạo), không tự tạo tab.
  2. Drive: mọi file để chung trong thư mục "Huong dan van hanh" (không chia thư mục con theo từng hướng dẫn); tìm thư mục bằng tên bỏ dấu, chưa có thì tạo khi lưu file đầu tiên; trùng tên file thì thêm " (2)".
  3. Cột bắt buộc: Tên hướng dẫn, Nhóm, File; cột khác thiếu thì bỏ qua. Nhận thêm tên cột: "Hướng dẫn", "Nhóm thiết bị", "Thiết bị" / "ID thiết bị", "Cập nhật", "Tệp". Ô File nhận chip Drive hoặc link Drive dán dạng chữ.
  4. Nút nhóm: chỉ hiện nhóm của Danh sách thiết bị có ít nhất 1 hướng dẫn (thứ tự theo tên nhóm); hướng dẫn có Nhóm không khớp Danh sách thiết bị gom vào nút "Khác"; màu nút xoay vòng 6 màu của bản vẽ.
  5. Ô Thiết bị: chỉ liệt kê thiết bị có trong các hướng dẫn, hiện tên thiết bị (không thấy trong Danh sách thiết bị thì hiện mã); dòng đầu "Tất cả thiết bị"; máy tính không có nhãn "Thiết bị" cạnh ô (bản vẽ có nhãn + "Tất cả").
  6. Cột Thiết bị hiện tên thiết bị (rê chuột thấy mã). Ghi chú hiện dòng nhỏ dưới tên hướng dẫn.
  7. Ô tìm: tên, nhóm, thiết bị (mã, tên), phiên bản, ghi chú. Thứ tự dòng giữ như trong Sheet.
  8. "+ File": cửa sổ "Thêm file hướng dẫn": tên (chỉ đọc) · Phiên bản (điền sẵn bản hiện tại, sửa được) · File *; ghi File, Ngày cập nhật, Phiên bản của dòng đó. Thêm hướng dẫn mới trùng tên trong cùng nhóm bị từ chối (báo dùng "+ File").
  9. Cửa sổ Thêm: ô Mã thiết bị chỉ liệt kê thiết bị của nhóm đang chọn ("mã · tên"), đổi nhóm thì bỏ chọn thiết bị; server kiểm lại nhóm và mã có trong Danh sách thiết bị. Ghi chú tối đa 300 ký tự, tên 150, phiên bản 30.
  10. Ngày cập nhật ghi vào Sheet dạng số ngày (như Hồ sơ ghi ngày) — cột nên định dạng Ngày trong Sheet.
  11. Hướng dẫn chưa có file: nút "Xem hướng dẫn ▸" mờ. File không xem được trong app: trang xem có nút "Tải file ⬇". Chỉ mở được file nằm dưới thư mục gốc Hồ sơ (cùng điều kiện với file hồ sơ).
  12. Không ghi bảng `ho_so_log` (bảng chỉ nhận renew/new_item, thêm loại phải có migration); chỉ ghi log server.
  13. Đọc Sheet mỗi lần mở trang (không nhớ tạm 1 giờ như Danh sách hồ sơ) để thêm xong thấy ngay.
  14. ~~Menu Hồ sơ chưa có mục Tổng quan~~: đã có 23/12/2026 (`tong-quan.md`).
  15. Font Be Vietnam Pro, chữ thường chỉ áp cho trang này (`.ho-so .hd`); trang Hồ sơ cũ vẫn font Inter (việc "Chưa làm" ở mục 4).

> 🔒 **CHỐT Hướng dẫn vận hành (22/12/2026):** trang theo chốt nguồn 22/12/2026, 668 test qua, chụp ảnh máy tính 1366×860 và iPhone 13 với Google giả · `src/ho_so/huong_dan/`, `src/ho_so/{mod,api,upload}.rs`, `src/app.rs`, `src/apps.rs`, `src/components/nav.rs`, `src/main.rs`, `public/ho-so.css`, commit `5af7b97`

## 3. Điện thoại

Đã chốt 5 màn hình: Danh sách hồ sơ, Chi tiết hồ sơ, Thêm file / hồ sơ (2 chế độ), Hướng dẫn vận hành.
Thanh dưới có 3 tab: Tổng quan · Danh sách hồ sơ · Hướng dẫn vận hành.

- **Danh sách:** nút "+ Thêm file / hồ sơ" cùng hàng tiêu đề; ô tìm và ô Loại 2 cột không nhãn; nút lọc tình trạng 2 cột, "Tổng hồ sơ" cả hàng; bảng đổi thành thẻ (STT, tên, nhãn tình trạng, loại, hiệu lực đến, tần suất, 2 nút).
- **Chi tiết:** "‹ Danh sách hồ sơ" ở đầu; cây "Thư mục hồ sơ" đổi thành một ô chọn (nhóm theo Loại); 2 nút Tải file / + Thêm file / hồ sơ chia một hàng; thông tin, danh sách file, khung PDF có thu phóng.
- **Hướng dẫn vận hành:** nút "+ Thêm" cùng hàng tiêu đề; ô tìm và ô Thiết bị 2 cột; nút lọc nhóm 3 cột, "Tất cả" cả hàng; danh sách thẻ (STT, tên, nhóm, thiết bị · phiên bản · cập nhật, 2 nút).
- **Thêm file / hồ sơ:** các ô xếp một cột, hai ô ngày (và Tần suất / Đơn giá) xếp 2 cột; nút chọn file ghi "Chọn file / chụp ảnh"; Hủy / Lưu chia đôi một hàng.

## 4. Khác biệt với code (cần hỏi kỹ trước khi viết code)

- ✅ STT tự đánh theo danh sách đang hiển thị, thay cho STT của Sheet (máy tính và thẻ điện thoại; ô tìm không tìm theo STT) · `83f5eab`
- ✅ Đổi tên nút và bỏ các dòng chữ giải thích như trên · `83f5eab`
- ✅ Bỏ giới hạn dung lượng hiển thị: [Suy luận] người dùng chỉ biết file quá lớn khi bấm Lưu và nhận lỗi. Giới hạn server giữ 20 MB; câu lỗi: "File quá lớn, giới hạn tối đa 20 MB. Hãy chọn file nhỏ hơn." · `83f5eab`
- ✅ Điện thoại: cây thư mục đổi thành ô chọn, không còn chấm màu tình trạng · `83f5eab`
- ✅ Mục menu "Thêm hồ sơ" đổi thành "Hướng dẫn vận hành" và trang Hướng dẫn vận hành (mục 2 "Hướng dẫn vận hành") · `5af7b97`

> 🔒 **CHỐT Hồ sơ nhóm D (22/12/2026):** 4 việc trên đã có code, 655 test qua, chụp ảnh máy tính 1366×860 và iPhone 13 với Google giả · `src/ho_so/giao_dien/{danh_sach,hang,chi_tiet,chon_thu_muc,them_file}.rs`, `src/ho_so/{logic,upload}.rs`, `src/ho_so/server/{http,service}.rs`, `public/ho-so.css`, commit `83f5eab`

**Điểm tự chọn (chờ duyệt):**
1. Ô chọn Thư mục hồ sơ (điện thoại): nhóm `<optgroup>` ghi "Loại (số hạng mục)"; nằm ở đầu cột nội dung, trên các nút; không có dòng "— chọn —" (luôn chọn sẵn hạng mục đang xem). File riêng `giao_dien/chon_thu_muc.rs`; ẩn/hiện bằng CSS `.hs-pick` (máy tính giữ cây).
2. Thẻ điện thoại: STT đứng cột trái của thẻ (cạnh tên), chữ đậm màu xám.
3. Câu lỗi file lớn dùng chung một hàm `too_large_text` (`logic.rs`) cho trình duyệt (kiểm trước khi gửi), server và mã 413; thêm câu "Hãy chọn file nhỏ hơn.".
4. Nút lọc tình trạng: chữ ở trên, số ở dưới (docs ghi "số nằm sau chữ").
5. Cửa sổ: nhãn ô bắt buộc có dấu `*` theo docs; bỏ luôn chữ "(đã sửa tay)" cạnh Ngày kết thúc (cùng chỗ với chữ đã bỏ); nút Hủy đổi "Đóng" sau khi lưu xong; lúc đang gửi nút ghi "Đang lưu…".
6. Bỏ thêm các chữ giải thích có trong mục "Đã bỏ" ở mục 2: dòng "Hôm nay… sắp hết hạn = còn ≤ N ngày", chú thích cuối bảng, chú thích chấm màu.

**Phần còn lại của mục 2–3: ✅ đã làm (22/12/2026, nhánh `giao-dien-lt-hoso`):** bỏ chip TẤT CẢ / HẾT HẠN… (lọc bằng nút tình trạng) · hàng tiêu đề gộp ô tìm, ô Loại, nút thêm · Chi tiết: tên hạng mục + nhãn tình trạng lên hàng tiêu đề, bỏ dòng "HỒ SƠ KỸ THUẬT › …" · chữ in hoa thành chữ thường · tần suất trên thẻ điện thoại · nút "Chọn file / chụp ảnh" · điện thoại: nút lọc 2 cột, hai nút chia một hàng, ô ngày và Tần suất / Đơn giá 2 cột · font Be Vietnam Pro.

**Điểm tự chọn (chờ duyệt, 22/12/2026):**
7. Nút "Toàn màn hình ⤢" nằm trên khung xem, cùng hàng tên file (trước ở hàng nút đầu trang).
8. Bỏ dòng "Danh mục" trong bảng thông tin vì tên đã ở tiêu đề.
9. Máy tính cũng dùng nút "Chọn file / chụp ảnh" (docs chỉ ghi cho điện thoại).

> 🔒 **CHỐT giao diện Hồ sơ phần còn lại (theo bản vẽ đã chốt, code 22/12/2026):** · `src/ho_so/giao_dien/{danh_sach,chi_tiet,them_file}.rs`, `public/ho-so.css`, nhánh `giao-dien-lt-hoso`

> 🔒 **CHỐT lưu xong ngay (người dùng, 23/12/2026):** bấm Lưu thì form đóng ngay, việc đưa lên Drive và ghi Sheet chạy sau. Trang hiện dải "đang đưa lên Google"; lỗi thì tự thử lại tối đa 8 lần rồi dừng, có nút Thử lại / Bỏ · `src/ho_so/server/hang_cho.rs`, `src/ho_so/giao_dien/cho_ghi.rs`, `migrations/0045_ho_so_cho_ghi.sql`, nhánh `luu-nhanh`
