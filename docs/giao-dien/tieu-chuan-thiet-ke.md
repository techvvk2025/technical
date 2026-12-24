# Tiêu chuẩn thiết kế — áp dụng cho MỌI trang, mọi ứng dụng, kể cả ứng dụng làm sau này

> Đọc file này TRƯỚC khi vẽ hoặc viết giao diện. Quy tắc riêng của từng ứng dụng nằm ở `docs/giao-dien/<ứng dụng>.md`; khác nhau thì phần người dùng chốt riêng cho trang đó được ưu tiên.
> Người dùng yêu cầu lập file này ngày 23/12/2026: "Ghi vào tiêu chuẩn thiết kế các nội dung này".

## 1. Màu theo nội dung

> 🔒 **CHỐT tô màu thống nhất (23/12/2026):** "tất cả các thẻ trang chủ, trang tổng quan đều phải tô màu và thống nhất như vậy … phải làm ngay từ đầu" · `style/tailwind.css` (`.mau-*`), `src/components/ui/card_frame.rs`, `stat_tile.rs`, `section_card.rs`, `tong_quan.rs`

> 🔒 **CHỐT màu theo nội dung (23/12/2026):** người dùng chê bản tô mỗi trang một màu ("tô màu mà không xem nội dung bên trong"), xem ảnh bản màu theo nội dung và chốt "sau này phải thế nhé" · `src/components/ui/mau.rs`, `.sac-*` trong `style/tailwind.css`

Một kiểu chung:
- **Ô số và khối có màu theo NỘI DUNG**, cùng nội dung thì cùng màu ở mọi ứng dụng. Bảng tra duy nhất: `src/components/ui/mau.rs` (`mau_theo_ten`).
- Dải tên thẻ ở Trang chủ, số tổng (Tổng số hồ sơ, Thiết bị đang quản lý…) và khối chung dùng màu của ứng dụng.
- **Tên mục ở trên, số ở dưới**; tên mục cỡ 14px, không dùng chữ mờ. Thân bảng và biểu đồ nền trắng.

| Màu | Nội dung |
|---|---|
| Đỏ | Trễ hạn, Hết hạn |
| Vàng | Sắp đến hạn, Sắp hết hạn, Cần gia hạn, Cần kiểm tra…, Chờ xử lý, Mới báo |
| Xanh lá | Đã hoàn thành, Còn hiệu lực, Đã đóng |
| Xanh dương | Kế hoạch, Đang sửa, Sắp tới, 7 ngày tới |
| Tím | Đang chờ duyệt |
| Cam | Hôm nay |
| Xám | Đã diễn ra |
| Năng Lượng | Điện vàng, Nước xanh dương, Nước thải xám, W Cafe nâu |

Khi thêm ứng dụng mới:
1. `style/tailwind.css`: thêm một dòng `.mau-<key>` (key lấy ở `src/apps.rs`, `APPS`), màu khác các ứng dụng đã có. Ứng dụng có tính năng `<key>.overview` mà thiếu dòng này thì bài kiểm tra `moi_ung_dung_deu_co_mau` báo lỗi.
2. Thẻ Trang chủ: dùng `CardFrame app="<key>"` + `CardStats`; không tự vẽ khung riêng.
3. Trang Tổng quan: dùng `overview_page("<key>", …)` + `StatGrid`/`StatTile` + `SectionCard`/`OverviewList`; các khung này tự lấy màu. Ô cần nội dung riêng (như Năng Lượng) thì dùng `APP_FRAME` và `APP_STRIP`.
4. Tên mục mới có nghĩa riêng thì thêm một dòng vào bảng màu ở `src/components/ui/mau.rs`, chọn màu đúng nghĩa theo bảng trên; không để cả trang một màu.
5. Bảng và biểu đồ dài có nút Ẩn ▴ / Hiện ▾, mở trang thì thu gọn.

## 2. Hiệu ứng nổi khối (3D)

> 🔒 **CHỐT hiệu ứng nổi khối toàn app (23/12/2026):** "Tôi nghĩ hiệu ứng 3d áp dụng cho toàn app. Thống nhất như vậy đi" · `style/tailwind.css` (`.the-noi`, `.noi-3d`, `.thanh-3d`, lớp base cho nút và dòng bảng), `public/event-visual.css` (Lịch tuần)

| Phần | Khi lê chuột vào | Cách làm |
|---|---|---|
| Thẻ nhỏ: thẻ Trang chủ, ô số, thẻ phiếu, thẻ tiệc, thẻ trên điện thoại | Nổi lên, đổ bóng | thêm lớp `the-noi` |
| Dòng trong bảng | Nổi lên, đổ bóng | có sẵn (`tbody tr`) |
| Nút, link dạng nút, mục menu trái | Nổi nhẹ; bấm thì lún xuống | có sẵn |
| Dòng, ô, cột trong biểu đồ | Nổi lên, phóng to nhẹ | lớp `noi-3d`; thanh, cột thêm `thanh-3d` |
| Khung lớn chứa bảng hoặc biểu đồ | Đứng yên, chỉ có bóng | có sẵn |

- Điện thoại không có chuột: thẻ, dòng biểu đồ và nút phản hồi khi chạm.
- Máy đặt "giảm chuyển động" thì không di chuyển.
- Thẻ và dòng bảng nhích bằng `top`. **Không** dùng `transform` / `translate` / `filter`, **không** đặt `z-index` cho chúng: menu "⋯" và hộp thoại `position: fixed` nằm bên trong sẽ sai chỗ hoặc bị che.

## 3. Biểu đồ: tô màu phân loại

> Người dùng yêu cầu (23/12/2026): "lê chuột vào thì hiện nổi lên. tô màu phân loại từng ngày" · `src/components/ui/muc_so.rs`

- Mỗi ngày một màu theo mức, luôn có dòng chú thích màu ở trên biểu đồ. Dùng chung `Muc` và `chu_thich_muc`, không tự chọn màu ở từng trang.
- Năng Lượng: dưới trung bình của kỳ xanh lá · từ trung bình vàng · từ 1,5 lần trung bình đỏ.
- Tiệc theo ngày: 1–2 tiệc xanh lá · 3–4 vàng · từ 5 đỏ (cùng mức với Lịch tháng).
- Biểu đồ đã có màu theo nghĩa (Đã hoàn thành, Sắp đến hạn, Trễ hạn) thì giữ màu đó.

## 4. Theo cỡ màn hình

> 🔒 **CHỐT theo cỡ màn hình và màu biểu đồ theo mức (23/12/2026):** người dùng xem ảnh, "ok. chốt" · nhánh `man-hinh`

> Người dùng đồng ý 3 điểm (23/12/2026): Tổng quan giãn hết bề ngang, màn hình lớn chữ to dần, máy tính bảng dọc dùng menu dưới · `style/tailwind.css`, `src/components/app_header.rs`

| Bề ngang | Menu | Nội dung |
|---|---|---|
| Dưới 768 px (điện thoại) | thanh dưới | kiểu điện thoại |
| 768–1023 px (máy tính bảng dọc) | thanh dưới | kiểu máy tính |
| Từ 1024 px | menu trái | kiểu máy tính |
| Từ 1600 px | menu trái | chữ, ô, nút to dần: 1920 = 18 px, 2560 = 22 px, tối đa 26 px |

- **Kích thước viết bằng rem, không viết px** (13px = `0.8125rem`): px không to theo màn hình. Test `co_chu_viet_bang_rem` chặn cỡ chữ px.
- Trang chủ và trang Tổng quan giãn hết bề ngang (`.tong-quan-rong`). Khối xếp tối đa 2 cột; hàng ô số luôn kín, không hở ô.
- Không trang nào được tràn ngang.

## 5. Bảng và biểu đồ dài

> 🔒 **CHỐT thu gọn:** "dạng bảng đều thu gọn hết" (21/12/2026), "chốt ở đầu. hôm qua nhắc rồi." · `NutAnHien`

- Có nút **Ẩn ▴ / Hiện ▾**, mở trang thì thu gọn.
- Tiêu đề trang và tiêu đề cột đứng yên khi cuộn: `docs/giao-dien/tong-quan.md` mục 1.

## 6. Kiểm trước khi đưa người dùng xem

1. Chụp ảnh thật ở 390, 768, 1366, 1920 và 2560 px, tự xem từng ảnh.
2. Không tràn ngang, không có ô hở, chữ không gãy giữa từ.
3. Lê chuột thử vào thẻ, dòng bảng, nút; mở menu "⋯" trong bảng xem có đúng chỗ.
4. Gửi ảnh cho người dùng xem trước khi merge.

## 7. Giao diện theo mùa

> 🔒 **CHỐT giao diện theo mùa (23/12/2026):** người dùng xem ảnh, "ok. chốt" · nhánh `man-hinh`

> Người dùng yêu cầu (23/12/2026): "giao diện thay đổi theo mùa. Có thể bật tắt được", "Thêm ở trang tổng quan của mỗi thẻ luôn đi", "Có thêm ngày lễ được không" · `src/api/mua.rs`, `src/server/mua.rs`, `src/components/mua.rs`, `cai_dat_ung_dung/theo_mua.rs`, `tai_khoan/theo_mua.rs`, migration 0047

- Hình rơi và câu chúc hiện ở: trang đăng nhập (rơi liên tục), Trang chủ và Tổng quan của từng ứng dụng (rơi hai lượt rồi thôi), lúc chuyển trang hoặc chờ dữ liệu lâu. Trang bảng, form thì không.
- Hình không chặn thao tác (`pointer-events: none`); câu chúc nằm trong trang, không đè nội dung. Máy đặt "giảm chuyển động" chỉ có câu chúc.
- Trang Tổng quan của ứng dụng mới dùng `overview_page` và đường dẫn kết thúc bằng `/tong-quan` thì tự có, không phải làm thêm.
- Admin: Cài đặt › Cài đặt ứng dụng › Giao diện theo mùa: công tắc cho cả app; từng ngày lễ đổi được ngày, hình rơi, câu chúc, Xem thử 8 giây; **+ Thêm ngày lễ** (tối đa 50, lặp hằng năm hoặc một lần), xóa được ngày tự thêm, mùa có sẵn chỉ tắt. Mọi thay đổi có trong Nhật ký.
- Mỗi người tự tắt ở Cài đặt › Tài khoản của tôi.
- Tết và Trung thu theo âm lịch: Admin chọn ngày mỗi năm, chưa chọn thì chưa hiện. Trùng ngày thì ngày tự thêm được ưu tiên.

## 8. Công tắc

Dùng chung `CongTac` (`src/components/ui/cong_tac.rs`), không vẽ công tắc mới.

## 9. Trang đăng nhập, đổi mật khẩu

> 🔒 **CHỐT trang đăng nhập nền sáng, nổi khối (23/12/2026):** người dùng xem ảnh, "ok. chốt" · nhánh `man-hinh`

> Người dùng yêu cầu (23/12/2026): "trang đăng nhập hiện đang không có hiệu ứng 3d, lại còn màu xanh xấu xí nữa" · `src/components/auth_shell.rs`, `src/components/form.rs`

- Nền sáng, thẻ trắng nổi khối, dải tên màu xanh ngọc của app, nút nổi và lún khi bấm. Không dùng nền tối.

## 10. Điểm tự chọn

Người làm tự chọn, người dùng đã xem ảnh và chốt cả bản ngày 23/12/2026; muốn đổi thì sửa ở đây:

- Ngày và câu chúc của các mùa có sẵn; hình rơi hai lượt ở trang có số liệu; màu nền trang đăng nhập.
- Các mức màu ở mục 3, gồm mốc 1,5 lần trung bình.
- Khung lớn đứng yên, chỉ có bóng.
- Độ cao khi nổi (2–4 px) và độ phóng to trong biểu đồ (2%).
- Mốc 1024 px, 1600 px và cỡ chữ ở mục 4.

## Quy tắc chung người dùng chốt 24/12/2026 (áp dụng cho cả hai app)

> 🔒 "khi để chuôt hoặc dòng này được làm nổi thì hiện lên ảnh của thiết bị. khi ấn chuột hoặc chọn thì hiện lên bảng chi tiết. điều này áp dụng chung cho cả 2 app"
> 🔒 "nếu có thẻ nội dung tổng quan luôn ưu tiên mở trước"
> 🔒 "luôn tạo bong bóng thông báo. áp dụng cho 2 app"

- Danh sách thiết bị: rê chuột vào dòng thì hiện ảnh, bấm chỗ nào trên dòng cũng mở chi tiết.
- Ứng dụng có Tổng quan thì mở Tổng quan trước. Có test giữ ở `components::nav`.
- Tính năng mới, dữ liệu mới phải có bong bóng. Cách làm: `quan-tri.md`, mục Bong bóng thông báo.
