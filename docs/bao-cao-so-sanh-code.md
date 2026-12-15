# Báo cáo so sánh code với giao diện đã chốt, và kế hoạch viết code

Ngày lập: 15/12/2026. Nhánh: `claude/modest-hypatia-yfj4sd`. Chưa viết code nào.

**Nguồn đối chiếu**
- Giao diện đã chốt: `docs/giao-dien/*.md` và các bản vẽ trong `docs/giao-dien/ban-mau/`.
- Code đọc trực tiếp: `src/app.rs`, `src/components/nav.rs`, `src/components/app_header.rs`, `src/pages/*`, `src/api/dashboard.rs`, `src/home/*`, `src/sua_chua/*`, `src/event_visual/*`, `src/ho_so/*`, `src/server/sheets.rs`, `migrations/*.sql`.

**Nhãn**
- Không ghi nhãn: đã kiểm tra trong code, kèm đường dẫn.
- [Chưa xác minh]: lấy từ tài liệu giao diện, chưa đọc lại code trong lần này.
- [Suy luận]: ước lượng của Claude, không có nguồn.

---

## Phần A. Báo cáo khác biệt

### A1. Phần chung (ảnh hưởng mọi trang)

| # | Giao diện đã chốt | Code hiện tại | Bằng chứng |
|---|---|---|---|
| C1 | Một giao diện sáng: nền `#f4f3ef`, chữ `#16202a`, màu nhấn `#0b4f52`, font Be Vietnam Pro | Các trang trong `AppLayout` (Bảo trì, MAINTENANCE REQUIRED, Quản trị) đã sáng: lớp `.theme-warm` đổi nghĩa các tên màu tối (`bg-slate-900` thành trắng), nền `#faf7f2`, khác màu bản vẽ. Hồ sơ nền sáng riêng (`public/ho-so.css`, font Inter). Lịch tiệc cũng đã sáng (`public/event-visual.css`, khối `.event-visual:not([data-theme="dark"])`), font Chakra Petch. Chỉ Trang chủ và `/apps` còn nền tối `#0a0f1c`. Thanh menu tối ở mọi trang. Font Chakra Petch | `style/tailwind.css` (`.theme-warm`), `src/components/layout.rs`, `src/home/mod.rs:35`, `src/app.rs:33` |
| C2 | Máy tính: menu dọc bên trái; tên app ở đầu cột; tên người dùng và Đăng xuất ở cuối cột; không có đồng hồ | Thanh ngang trên cùng, có đồng hồ và dòng "// BẢO TRÌ & SỰ KIỆN" | `src/components/app_header.rs` |
| C3 | Điện thoại: thanh trên 2 dòng, tên người dùng hiện đủ; thanh chọn ứng dụng ở đáy | Một hàng, tên bị cắt khoảng 96px | `max-w-[6rem] truncate` [Chưa xác minh] |
| C4 | Đường dẫn: `/bao-tri/tong-quan` (link `/dashboard` cũ tự chuyển), `/sua-chua/tong-quan`, `/events/tong-quan`, `/ho-so/tong-quan`; bỏ hẳn `/overview` | Có `/dashboard` và `/overview`; 3 ứng dụng còn lại chưa có trang Tổng quan | `src/app.rs` |
| C5 | Ô chọn Tháng 1–12 / Quý 1–4 và ô Năm trên mọi trang Tổng quan; ô Năm chạy từ năm sớm nhất có dữ liệu tới năm nay + 1 | Chỉ có chọn năm ở một số trang | `src/components/year_select.rs` |
| C6 | Ô nhập ngày: gõ được dd/mm/yyyy, có nút mở lịch, dùng chung mọi form | Dùng ô ngày của trình duyệt, dạng ngày tùy máy | [Chưa xác minh] |
| C7 | Lịch tiệc và Hồ sơ nằm trong cùng khung menu | Hai ứng dụng này nằm ngoài `AppLayout` | `src/app.rs` |
| C8 | Thẻ và mục chỉ hiện theo quyền; thẻ bị ẩn thì các thẻ còn lại xếp kín hàng | Có `feature_scope` và `apps` để phân quyền | `src/server/feature_scope.rs`, `src/apps.rs`; chưa đối chiếu từng chỗ |

### A2. Trang chủ và Tổng quan

| # | Giao diện đã chốt | Code hiện tại | Bằng chứng |
|---|---|---|---|
| T1 | 4 thẻ: Bảo trì · MAINTENANCE REQUIRED · Lịch tiệc · Hồ sơ | Chưa có thẻ Sửa chữa và Hồ sơ | `src/home/blocks.rs` [Chưa xác minh đủ] |
| T2 | Thẻ Bảo trì gồm Đã hoàn thành · Sắp đến hạn · Trễ hạn; 3 số cộng lại bằng kế hoạch của kỳ; việc đến hạn hôm nay tính là Trễ hạn | "Chưa làm" gồm cả việc quá hạn, nên một việc bị đếm 2 lần | `src/api/dashboard.rs:172-173` |
| T3 | Sắp đến hạn: 7 ngày tới | 30 ngày | `src/api/dashboard.rs:182` |
| T4 | Thẻ MAINTENANCE REQUIRED gồm Chờ xử lý · Đang sửa · Đang chờ duyệt | Chưa có trạng thái chờ duyệt (xem A4) | `migrations/0022_sua_chua_v2.sql` |
| T5 | Ô "Cần xử lý hôm nay" có ⚙ Cài đặt (chỉ Admin) | Chưa có phần cài đặt, chưa có bản vẽ màn hình cài đặt | `docs/giao-dien/tong-quan.md` |
| T6 | Tổng quan Bảo trì: Kế hoạch · Đã hoàn thành · Sắp đến hạn · Trễ hạn · Thiết bị đang quản lý; biểu đồ tuần (chọn quý thì theo tháng); Theo nhóm; bảng Trễ hạn; bảng Sắp đến hạn | Có trang; có thêm "Hoạt động gần đây"; "Phân bổ theo nhóm" tính tỷ trọng số thiết bị | `src/pages/dashboard.rs` |
| T7 | Tổng quan MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ | Chưa có | `src/app.rs` |

### A3. Bảo trì

| # | Giao diện đã chốt | Code hiện tại | Bằng chứng |
|---|---|---|---|
| B1 | Thiết bị có trường **Loại** (cột, ô lọc, form; bắt buộc, chọn trong danh sách) | Bảng thiết bị chưa có cột Loại | `migrations/*.sql` không có cột này |
| B2 | Đổi tên menu: Danh sách thiết bị, Kế hoạch năm, Lịch bảo trì tháng, Lịch sử bảo trì, Lịch sử sửa chữa | Tên cũ | `src/components/nav.rs` |
| B3 | Bỏ trang Nhập / Xuất và chức năng nhập CSV; giữ nút Xuất ở từng trang | Có `/import-export` | `src/app.rs`, `src/pages/import_export.rs` |
| B4 | Form Bảo trì thiết bị: chỉ chọn thiết bị trong danh sách, thêm ô Tên thiết bị tự điền | Cho gõ tự do kèm gợi ý | [Chưa xác minh] |
| B5 | Lịch sử sửa chữa: bộ lọc, Xuất, form "Sửa chữa thiết bị"; hiện cả phiếu MAINTENANCE REQUIRED đã Hoàn thành có gắn thiết bị | Chỉ xem dữ liệu đồng bộ từ Sheet | `src/pages/repairs.rs` [Chưa xác minh đủ] |
| B6 | **Ghi lên Google Sheet:** thêm/sửa thiết bị; lần bảo trì; lần sửa chữa. Ẩn thiết bị thì không ghi. Có cột "MÃ APP" ẩn; ghi lỗi thì chờ ghi lại. Xóa trong app thì xóa luôn dòng trên Sheet | Bảo trì chỉ có quyền **đọc** Sheet | `src/server/sheets.rs:71` (`spreadsheets.readonly`) |
| B7 | Đồng bộ tự ẩn thiết bị không còn trong sheet; Admin bấm Hiện lại thì giữ hiện | [Chưa xác minh] code hiện xử lý thiết bị biến mất khỏi sheet thế nào | — |

### A4. MAINTENANCE REQUIRED (Sửa chữa) — khác nhiều nhất

| # | Giao diện đã chốt | Code hiện tại | Bằng chứng |
|---|---|---|---|
| S1 | Tab: Chờ xử lý · Đang sửa · Đang chờ duyệt · Đã đóng | Chưa có tab Đang chờ duyệt | `src/sua_chua/page.rs` |
| S2 | Bỏ bước "Xác nhận thông tin" | Có `confirm` và cột `confirm_status` | `migrations/0022_sua_chua_v2.sql:61-62`, `src/sua_chua/server/repo.rs` |
| S3 | Nhận sửa mở cửa sổ: "Tôi tự sửa" hoặc "Giao cho người theo dõi". Kết quả do người được giao ghi phải chờ duyệt (Duyệt / Trả lại có lý do) | Không có giao việc, không có bước duyệt | Ràng buộc trạng thái ở `0022_sua_chua_v2.sql:107-112` |
| S4 | Kết quả có 7 lựa chọn, thêm **Đang theo dõi** (thời hạn; hết hạn tự chuyển Hoàn thành) và **Cần bổ sung thông tin** | Không có trạng thái theo dõi; "Cần bổ sung" nằm ở bước xác nhận | `status_label` / `result_label` ở `src/sua_chua/logic.rs` |
| S5 | "Không nhận phiếu này" và "Trả lại hàng đợi" đưa phiếu về Chờ xử lý | "Không thực hiện" đóng phiếu (NOT_DONE) | `src/sua_chua/logic.rs`, `repo.rs` |
| S6 | Nút chính trên thẻ đổi theo trạng thái: Nhận sửa / Duyệt · Trả lại / Bổ sung thông tin / Ghi kết quả + ⋯ Trả lại hàng đợi / Thêm vật tư / Cập nhật nhà thầu / Duyệt hủy | Chỉ có "Nhận sửa"; các nút khác nằm trong Chi tiết | `src/sua_chua/page.rs:280` [Chưa xác minh dòng] |
| S7 | Chi tiết chỉ còn nút Đóng | Có nút theo quyền và ô ghi chú | `src/sua_chua/page.rs` |
| S8 | Thêm vật tư: từng dòng có ô "Đã có"; nút "Đủ vật tư, chuyển sửa". Cập nhật nhà thầu: phản hồi, ngày hẹn. Người báo và người nhận đều làm được | Chưa có ô "Đã có", chưa có phản hồi/ngày hẹn nhà thầu; chỉ người nhận hoặc Admin ghi tiếp | `allowed()` ở `src/sua_chua/logic.rs` |
| S9 | Quyền: tạo phiếu thì mọi tài khoản trừ Người theo dõi của bộ phận Kỹ thuật; Nhận sửa và duyệt thì Admin và Người quản trị của bộ phận Kỹ thuật; ai thấy phiếu nào theo S1; người chưa có bộ phận thì không dùng tính năng giới hạn bộ phận | `can_handle` = EDITOR trở lên, không xét bộ phận | `src/sua_chua/logic.rs` |
| S10 | Form Báo sửa chữa: bỏ Khu vực; "Vị trí" nhập tự do (ghi vào VỊ TRÍ CHI TIẾT) | Có Khu vực bắt buộc theo điều kiện; có bảng `repair_areas` | `0022_sua_chua_v2.sql:29` |
| S11 | Lọc Tháng/Quý · Năm theo ngày báo | Chưa có | [Chưa xác minh] |
| S12 | Ghi Sheet: cột KẾT QUẢ giữ chữ cũ; 2 kết quả mới ghi theo tên mới | Có ghi Sheet (quyền ghi) | `src/sua_chua/server/google.rs:10`, `src/sua_chua/sheet_map.rs` |
| S13 | Ảnh kết quả không bắt buộc | Không bắt buộc | khớp |

### A5. Lịch tiệc

| # | Giao diện đã chốt | Code hiện tại | Bằng chứng |
|---|---|---|---|
| L1 | Giao diện sáng chung, bỏ hiệu ứng glitch, dùng menu chung | Đã sáng nhưng bộ màu riêng (nền `#faf7f2`, màu nhấn xanh dương), font Chakra Petch | `public/event-visual.css:330` |
| L2 | Lịch tuần: mỗi ngày một khối rộng hết bề ngang | Lưới nhiều cột, để lại khoảng trống | `.lt-days` trong `public/event-visual.css` |
| L3 | Lịch tháng: mở trang thì chọn đúng ngày hôm nay; có nút "Hôm nay" | Chọn ô có dữ liệu đầu tiên | [Chưa xác minh] (đã ghi ở `lich-tiec.md`) |
| L4 | Nhãn khớp % và cửa sổ Khớp BEO chỉ Admin thấy | [Chưa xác minh] | — |
| L5 | Chi tiết tiệc: 3 nút cùng hàng; chưa có PDF thì ẩn Chi tiết BEO | Nút Mô phỏng sân khấu nằm trong mục Kỹ thuật | `src/event_visual/app.rs` [Chưa xác minh dòng] |
| L6 | Xem PDF có thanh thu phóng; tạm giữ Toàn màn hình và Tải PDF | Dùng trình xem PDF của trình duyệt | [Chưa xác minh] |
| L7 | Chỉ **một** nguồn Banquet | Mỗi lần đồng bộ xóa toàn bộ lịch | `src/event_visual/server/banquet.rs:177` |
| L8 | Mail BEO: Admin sửa cấu hình trên giao diện; tự quét theo lịch (Chỉ khi bấm / Mỗi 15 phút) | Cấu hình bằng 8 biến MAIL_* ; không có tự quét | `src/event_visual/server/mail.rs:55-72`; không có lịch quét trong file này |
| L9 | Bỏ ứng dụng "Quét mail"; quét mail chỉ ở Nguồn dữ liệu (Admin) | Có ứng dụng riêng `mail.scan`, `mail.refresh` | `src/apps.rs` [Chưa xác minh dòng] |
| L10 | Trang Check thiết bị (bản vẽ tạm) | Chưa có | — |

### A6. Hồ sơ

| # | Giao diện đã chốt | Code hiện tại | Bằng chứng |
|---|---|---|---|
| H1 | STT tự đánh theo danh sách; ô tìm theo tên, loại, ghi chú (không theo STT) | Dùng STT của Sheet | [Chưa xác minh] |
| H2 | Nút "+ Thêm file / hồ sơ" (gộp 2 nút); chỉ người có quyền thấy | 2 nút khác tên | [Chưa xác minh] |
| H3 | Nhớ tạm kết quả đọc Google tối đa 1 giờ; đọc lại khi thêm/gia hạn file | Đọc trực tiếp mỗi lần mở trang | `docs/giao-dien/quan-tri.md`; [Chưa xác minh] trong `src/ho_so/server/service.rs` |
| H4 | Điện thoại: cây thư mục thành ô chọn | Cây thư mục | [Chưa xác minh] |
| H5 | Trang Hướng dẫn vận hành (bản vẽ tạm; nguồn hỏi khi viết code) | Chưa có | — |

### A7. Quản trị

| # | Giao diện đã chốt | Code hiện tại | Bằng chứng |
|---|---|---|---|
| Q1 | Tài khoản thường chỉ thấy "Tài khoản của tôi" | Tab account hiện cho mọi vai trò; chưa đối chiếu các tab khác | `src/pages/settings.rs` |
| Q2 | Menu Quản trị: Tài khoản của tôi · Người dùng · Bộ phận · Nhật ký thay đổi · Nguồn dữ liệu · Cài đặt ứng dụng; bỏ tab Nhật ký đăng nhập nhưng vẫn ghi nhật ký | Có các tab account, apps, audit, departments, exports, logins, sources | `src/pages/settings.rs` |
| Q3 | Người dùng: ô tìm, lọc Vai trò, lọc Bộ phận; ô Bộ phận khi thêm; nút hiện mật khẩu | [Chưa xác minh] | — |
| Q4 | Nguồn dữ liệu chia theo 4 ứng dụng; mô tả lỗi chi tiết + cách sửa; hướng dẫn cài đặt; lỗi khóa và lỗi hệ thống (mã tra cứu, đã hoàn tác); khung thiết bị tự ẩn có Hiện lại | Có `settings_sources.rs`, `settings_sheets.rs`; mức chi tiết lỗi chưa đối chiếu | [Chưa xác minh đủ] |
| Q5 | Cài đặt ứng dụng: "Kết quả" tách thành 7 quyền riêng (chép cài đặt cũ), cột Người theo dõi có ô chọn; dòng Nhận sửa; app tắt thì Admin thấy nhãn "Đang tắt" | Quyền gộp theo nhóm | `src/apps.rs:140-155` (theo bản đánh giá) [Chưa xác minh lại] |

---

## Phần B. Kế hoạch viết code (đề xuất, chờ anh/chị duyệt)

**Nguyên tắc** (theo yêu cầu của anh/chị)
- Mỗi giai đoạn: hỏi kỹ phần đó trước → viết code → chạy test, build → chụp ảnh so với bản vẽ → anh/chị duyệt → mới sang giai đoạn sau.
- Chỉ làm đúng nội dung đã chốt. Chỗ nào bản vẽ chưa có thì hỏi trước, không tự thêm.
- Thay đổi cơ sở dữ liệu thì viết migration mới, không sửa migration cũ.

| Giai đoạn | Nội dung | Mục ở Phần A | Cần hỏi trước khi làm | Rủi ro [Suy luận] |
|---|---|---|---|---|
| **0. Nền chung** | Màu sáng và font chung; khung menu dọc (máy tính) và thanh trên/thanh đáy (điện thoại); đưa Lịch tiệc, Hồ sơ vào khung chung; ô ngày dd/mm/yyyy; ô chọn Tháng/Quý/Năm; đường dẫn mới, `/dashboard` tự chuyển, bỏ `/overview` | C1–C8 | Có giữ hiệu ứng nào của Lịch tiệc không; thư viện chọn ngày | Chạm vào mọi trang; dễ vỡ giao diện cũ |
| **1a. Trang chủ** | 4 thẻ theo quyền, thẻ ẩn không để khoảng trống; số trên thẻ Bảo trì đếm theo cách mới; ô "Cần xử lý hôm nay"; bấm thẻ mở Tổng quan của ứng dụng | T1, T2, T4, T5 | Thẻ MAINTENANCE REQUIRED tạm hiện gì khi chưa có "Đang chờ duyệt" (làm trước giai đoạn 2) | Sai số liệu nếu đổi cách đếm |
| **1b. Tổng quan Bảo trì** | Cách đếm Đã hoàn thành / Sắp đến hạn / Trễ hạn; 7 ngày; ô Năm; biểu đồ; Theo nhóm; bảng Trễ hạn và Sắp đến hạn; bỏ "Hoạt động gần đây" theo bản vẽ | T2, T3, T6 | Chi tiết từng khối theo bản vẽ | Sai số liệu nếu đổi cách đếm |
| **2. MAINTENANCE REQUIRED** | Migration: trạng thái Đang theo dõi, chờ duyệt, giao việc, vật tư "Đã có", phản hồi nhà thầu; bỏ bước xác nhận; quyền theo bộ phận Kỹ thuật; nút trên thẻ; tab Đang chờ duyệt; các cửa sổ; tự chuyển Hoàn thành khi hết hạn theo dõi; Tổng quan `/sua-chua/tong-quan`; ghi Sheet | S1–S12, T4, T7 | Chuyển dữ liệu phiếu cũ (Đã xác nhận, Cần bổ sung, Không thực hiện) sang luồng mới thế nào | Lớn nhất; đụng dữ liệu thật trên Sheet |
| **3. Bảo trì chức năng** | Cột Loại (migration + đồng bộ từ Sheet); đổi tên menu; bỏ Nhập CSV; form chọn thiết bị; Lịch sử sửa chữa có form; **ghi Sheet** (quyền ghi, cột MÃ APP, chờ ghi lại, xóa dòng); tự ẩn thiết bị | B1–B7 | Cột Loại ở sheet tên gì, vị trí nào; khóa để xóa dòng Sheet | Ghi nhầm lên Sheet thật: cần sheet thử trước |
| **4. Lịch tiệc** | Giao diện sáng; Lịch tuần; ngày hôm nay; nút Hôm nay; quyền xem khớp %; Chi tiết tiệc; thu phóng PDF; một nguồn Banquet; cấu hình mail trên giao diện (mật khẩu lưu trong database) + tự quét; bỏ ứng dụng Quét mail; Tổng quan `/events/tong-quan`; trang Check thiết bị tạm | L1–L10 | Cách lưu mật khẩu mail an toàn; trình xem PDF | Lưu mật khẩu trong database |
| **5. Hồ sơ** | STT, ô tìm, gộp nút, nhớ tạm 1 giờ, điện thoại ô chọn, Tổng quan `/ho-so/tong-quan`, Hướng dẫn vận hành tạm | H1–H5 | Nguồn của Hướng dẫn vận hành (chỉ hỏi khi anh/chị yêu cầu) | Thấp |
| **6. Quản trị** | Quyền xem Quản trị; bỏ tab Nhật ký đăng nhập; lọc Người dùng; Nguồn dữ liệu chi tiết lỗi; Cài đặt ứng dụng 7 quyền Kết quả + Người theo dõi; nhãn "Đang tắt" | Q1–Q5 | Chép quyền cũ sang 7 quyền mới thế nào | Mở rộng quyền nhầm |

**Thứ tự đã duyệt (15/12/2026):** 0 → 1a → 1b → 2 → 3 → 4 → 5 → 6.
- [Suy luận] Giai đoạn 0 làm trước vì mọi trang đều dùng.
- Giai đoạn 2 đặt sớm vì khác code nhiều nhất và Trang chủ cần trạng thái "Đang chờ duyệt".
- Có thể làm 6 trước 2 nếu anh/chị muốn có quyền mới trước.

**Việc tồn từ trước (đã ghi, chưa làm):** sửa `read.md`; thêm `secrets/` vào `.gitignore`; cải thiện tốc độ A–H và index `upper(equipment.code)`.

---

## Phần C. Quyết định cho giai đoạn 0 (15/12/2026)

- Giao diện sáng: chỉ đổi khung chung (menu, nền, font, ô ngày, ô chọn kỳ). Nội dung trong từng trang đổi ở giai đoạn của ứng dụng đó.
- Font Be Vietnam Pro tải từ Google Fonts.
- Mục con chưa có trang (Tổng quan của MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ; Check thiết bị; Hướng dẫn vận hành) chỉ hiện trên menu khi trang đã có code.
- Ô nhập ngày dd/mm/yyyy: thay hết mọi chỗ dùng ô ngày của trình duyệt ngay ở giai đoạn 0.
- Theo bản vẽ, Xem BEO, Mô phỏng sân khấu, Chi tiết tiệc, Danh sách hồ sơ đều nằm trong khung menu chung.
