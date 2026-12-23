# Đặc tả giao diện: Trang chủ và trang Tổng quan của từng ứng dụng

Trạng thái: **đã chốt giao diện** (14/12/2026). Đối chiếu code ngày 19/12/2026 (chi tiết: `docs/bao-cao-so-sanh-code.md`):
- Đã có code: giao diện sáng chung, menu dọc trái, thanh trên/dưới điện thoại (TASK-116); menu và đường dẫn (TASK-117); trang chủ 4 thẻ Bảo trì, MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ (TASK-118, 119); ô chọn kỳ Tháng/Quý + Năm, ô ngày dd/mm/yyyy (TASK-121); Tổng quan Bảo trì (TASK-122, 162).
- Chưa có code: thẻ Năng Lượng, Tổng quan của Năng Lượng (Tổng quan của MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ đã làm 23/12/2026).

Bản vẽ (canvas, chỉ chủ sở hữu xem được): https://claude.ai/artifact/3wfoUUui27VDhFaiFF4QTs

Bản vẽ có thể bị sửa sau này. Khi bản vẽ và file này khác nhau, **file này là chuẩn** cho tới khi được cập nhật.

Mọi con số trong bản vẽ là số giả, chỉ để minh hoạ bố cục.

---

## 1. Cấu trúc chung

```
TRANG CHỦ (/)                = dashboard tổng của tất cả ứng dụng (cấp 1)
 ├─ Bảo trì   › Tổng quan     (cấp 2)
 ├─ MAINTENANCE REQUIRED (tên tạm của Sửa chữa) › Tổng quan (cấp 2)
 ├─ Lịch tiệc › Tổng quan     (cấp 2)
 ├─ Hồ sơ     › Tổng quan     (cấp 2)
 └─ Năng Lượng › Tổng quan    (cấp 2, xem `nang-luong.md`)
```

> 🔒 **CHỐT tên app, thứ tự thẻ, mất kết nối (23/12/2026):** tên app và tên hiển thị là **Quản Lý Vận Hành** (sửa ở MỘT chỗ: `src/home/config.rs`, `APP_NAME`); người dùng tự đổi thứ tự thẻ trong Quản trị; mất kết nối thì giữ menu, báo tiếng Việt, có nút Thử lại, tự nối lại · `src/components/nav.rs`, `src/components/settings/tai_khoan/thu_tu_the.rs`, `public/xem/ket-noi.js`, nhánh `ket-noi-ten-thu-tu`

Quy tắc:

- **Thứ tự thẻ:** mỗi người tự xếp (Quản trị › Tài khoản của tôi › Thứ tự thẻ), áp dụng cho thẻ Trang chủ và các mục trên menu; TRANG CHỦ luôn đầu, QUẢN TRỊ luôn cuối. *Điểm tự chọn, chờ người dùng duyệt:* lưu riêng từng tài khoản (không phải Admin đặt chung); đặt ở Tài khoản của tôi vì tài khoản thường chỉ mở được mục đó.
- Trang chủ chỉ tóm tắt. Danh sách dài nằm trong trang Tổng quan của từng ứng dụng.
- Cùng một con số thì phải cùng **tên**, cùng **phạm vi** (tháng, đang mở…), cùng **đơn vị** ở trang chủ và ở trang Tổng quan.
- Mỗi ứng dụng có mục con đầu tiên là **"Tổng quan"**.
- Một giao diện sáng duy nhất cho mọi trang (không trộn nền tối và nền sáng).
- **Màu và font chung (T2, theo bản vẽ):** nền `#f4f3ef`, chữ `#16202a`, màu nhấn `#0b4f52`, font Be Vietnam Pro. Áp cho mọi trang, kể cả thanh menu, Lịch tiệc, Hồ sơ. Code hiện dùng bộ màu khác; đổi khi viết code.
- **Kỳ mặc định (A12, C1, J13 — chốt, không hỏi lại):** trang chủ luôn lấy số của **hôm nay** (thẻ Bảo trì: tháng hiện tại). Trang Tổng quan mở ra lấy **tháng này** (trang dạng lịch tháng) hoặc **năm nay** (trang dạng lịch năm). Người dùng chọn tháng, quý, năm khác thì mọi số và biểu đồ đổi đúng theo kỳ lọc. Áp dụng mọi ứng dụng, kể cả Năng Lượng.
- **"7 ngày tới" (C2, J5 — chốt, không hỏi lại):** tính cả hôm nay, từ hôm nay đến hôm nay + 6. Áp dụng mọi dữ liệu.
- **Bộ lọc có điều kiện (chốt 17/12/2026):** áp dụng mọi trang có ô lọc, mọi ứng dụng. Mỗi ô lọc chỉ hiện những giá trị **còn có dữ liệu** theo các ô lọc khác đang chọn, **theo mọi chiều** (không theo thứ tự trái → phải).
  - Ví dụ: chọn Loại = Điện lạnh thì ô Nhóm không còn Ánh sáng; chọn Nhóm = Ánh sáng trước thì ô Loại chỉ còn các loại thuộc Ánh sáng.
  - Vì vậy không thể chọn ra tổ hợp không có dữ liệu. Muốn đổi sang giá trị đang bị ẩn thì bỏ chọn ô kia (về "Tất cả") hoặc bấm Xóa bộ lọc.
- **Cố định dòng tiêu đề khi cuộn (người dùng chọn 20/12/2026, áp dụng mọi trang có bảng hoặc danh sách):**
  - Máy tính (1a): giữ cả khối trên cùng (tên trang, dòng lọc, nút Xuất / Thêm) và hàng tiêu đề cột của bảng.
  - Điện thoại (1d): chỉ giữ hàng tiêu đề cột (trang hiện danh sách thẻ thay cho bảng thì không có hàng tiêu đề để giữ).
- **Báo lỗi ở đáy màn hình (người dùng chọn 2b, 20/12/2026):** bỏ câu "Ứng dụng gặp lỗi hoặc vừa được cập nhật. Tải lại trang". Khi phần chạy trên trình duyệt bị lỗi, app tự tải lại trang **một lần**; tải lại rồi vẫn lỗi thì không tự tải nữa và không hiện câu báo.

> 🔒 **CHỐT cố định tiêu đề và báo lỗi đáy trang (20/12/2026):** 1a, 1d, 2b · `docs/giao-dien/tong-quan.md` mục 1, nhánh `giao-dien-co-dinh-tieu-de`

  - **Code (20/12/2026, nhánh `giao-dien-co-dinh-tieu-de`, người dùng chốt và cho merge 20/12/2026):** chi tiết `read.md` mục 9l. Điểm Claude tự chọn (người dùng chốt 20/12/2026):
    1. Bảng nằm trong khung tự cuộn: khi khối trên đã đứng ở đầu màn hình, khung bảng cao vừa phần màn hình còn lại, cuộn trong khung thì hàng tiêu đề cột đứng yên; dòng phân trang dưới bảng xem bằng cách cuộn trang tiếp. Lý do: bảng rộng phải cuộn ngang, cách này mới giữ được hàng tiêu đề.
    2. Điện thoại: khung bảng cao tối đa bằng màn hình trừ thanh menu dưới.
    3. Trang đã áp dụng: Danh sách thiết bị, Kế hoạch năm, Lịch bảo trì tháng, Lịch sử bảo trì, Lịch sử sửa chữa, Người dùng, Bộ phận, Nhật ký thay đổi, CHECKS-CC-DC (thẻ 1, bảng Danh mục và Thông số tiêu chuẩn); Cài đặt ứng dụng và MAINTENANCE REQUIRED chỉ cố định khối trên (bảng Cài đặt ứng dụng có hộp chọn nổi, để trong khung cuộn sẽ bị cắt; MAINTENANCE REQUIRED là danh sách thẻ, không có hàng tiêu đề). Chưa áp dụng: bảng nhỏ trong thẻ ở Tổng quan Bảo trì, Chi tiết thiết bị, các bảng trong tab Nguồn dữ liệu, Nhật ký đăng nhập / tải file, Hồ sơ (giao diện riêng), Bộ phận của tôi (trang cũ), Lịch tuần, Lịch tháng (không phải bảng).
    4. MAINTENANCE REQUIRED: khối cố định gồm tiêu đề, nút Báo sửa, ô tìm, ô hạng mục; hàng nút lọc trạng thái nằm cùng danh sách nên không cố định.
    5. Tự tải lại: sau một lần tự tải lại, lỗi trong vòng 5 phút thì không tải lại nữa; trình duyệt chặn lưu tạm (sessionStorage) thì không tự tải lại.

- **Danh sách trống và lỗi (I4, J4):** danh sách trống thì không ghi câu gì. Lỗi thì bắt buộc hiện cho Admin; các quyền khác không hiện câu lỗi.
- Mục "Sửa chữa" trong menu Bảo trì đổi tên thành **"Lịch sử sửa chữa"** để không trùng với ứng dụng MAINTENANCE REQUIRED.
- "Quét mail" nằm ở Quản trị → Nguồn dữ liệu → ô Lịch tiệc, chỉ Admin dùng; không còn là một ứng dụng.
- **Admin thấy đủ Quản trị; tài khoản thường chỉ thấy mục "Tài khoản của tôi"** trong Quản trị. Các thẻ của Quản trị không bao giờ hiện ở trang chủ hay trang Tổng quan; chỉ xuất hiện trong mục Quản trị. Xem `quan-tri.md`.

### 1.1 Màu thẻ: quy tắc bắt buộc cho mọi ứng dụng, kể cả ứng dụng làm sau này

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

## 2. Trang chủ (cấp 1)

### Máy tính

- **Menu dọc bên trái (dùng chung mọi màn hình máy tính, khung `Nav`)** — chốt 15/12/2026 (phương án C). Không dùng thanh menu ngang như code hiện tại.
  1. **Đầu cột:** logo tròn chấm giữa + "TECH // VẬN HÀNH" (thay cho "KT · Kỹ thuật · Quản lý vận hành").
  2. **Giữa:** các mục menu (TRANG CHỦ, BẢO TRÌ, MAINTENANCE REQUIRED, LỊCH TIỆC, HỒ SƠ, NĂNG LƯỢNG, QUẢN TRỊ) và mục con của mục đang mở.
  3. **Cuối cột:** chấm xanh + tên người đăng nhập (**luôn hiện đủ**, tên dài thì xuống dòng, không cắt; bấm vào tên mở "Tài khoản của tôi"), nút "Đăng xuất" ngay dưới tên.
  - Khi viết code: cột menu cao bằng màn hình và đứng yên khi cuộn trang, để phần tên + Đăng xuất luôn ở đáy màn hình. Menu dài hơn màn hình thì phần mục menu cuộn riêng, không che phần tên.
  - Không có đồng hồ và dòng "// BẢO TRÌ & SỰ KIỆN" như code hiện tại.
- **Không có** phần đầu trang (không dòng ngày, không tiêu đề "Trang chủ", không câu giới thiệu).
- **5 thẻ (người dùng đổi 23/12/2026, thay cách "Năng Lượng rộng hết bề ngang"):** Bảo trì, MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ, Năng Lượng.
  - Người dùng yêu cầu: thẻ không kéo dài, tên mục không nhỏ và mờ, thẻ phải tô màu; **tên mục ở trên, số ở dưới**; thẻ Hồ sơ **bỏ dòng "Sắp hết hạn = trong 60 ngày tới"**; ô và khối ở trang Tổng quan cũng tô màu, màu theo nội dung (mục 1.1).
  - Điểm tự chọn: màu từng ứng dụng (Bảo trì xanh ngọc, MAINTENANCE REQUIRED cam đỏ, Lịch tiệc tím, Hồ sơ xanh dương, Năng Lượng xanh lá; đổi ở một chỗ: `.mau-<ứng dụng>` trong `style/tailwind.css`); màn hình rộng xếp 3 trên 2 dưới, màn hình vừa 2 cột; bảng và biểu đồ ở Tổng quan giữ nền trắng.
  - Mỗi thẻ: tên ứng dụng, phạm vi ở góc phải, 3 con số, một dòng ghi chú bên dưới.
  - **Không có** dòng "Xem tổng quan ›". Bấm vào thẻ mở trang Tổng quan của ứng dụng đó (T10).
  - **Ai thấy thẻ (T9):** thẻ chỉ hiện khi người dùng được dùng ứng dụng đó. Thẻ không được xem thì ẩn hẳn, các thẻ còn lại xếp lại cho kín hàng, không để khoảng trống.
  - **Số theo quyền (T9):** số của MAINTENANCE REQUIRED tính trong phạm vi người đó được xem (người thường: phiếu của mình và bộ phận mình).
  - **Khi lỗi (T9):** thẻ nào không tải được thì chỉ thẻ đó ghi "Không tải được", các thẻ khác vẫn hiện.

| Thẻ | Phạm vi | 3 con số | Dòng ghi chú |
|---|---|---|---|
| Bảo trì | Tháng hiện tại (C1) | Đã hoàn thành · Sắp đến hạn · Trễ hạn | Thanh tiến độ "đã hoàn thành / kế hoạch" |
| MAINTENANCE REQUIRED | Đang mở | Chờ xử lý · Đang sửa · Đang chờ duyệt | "Đã đóng trong tháng: N phiếu" |
| Năng Lượng | Tháng này | Điện · W Cafe · Nước | So với tháng trước; so với cùng kỳ năm trước (xem `nang-luong.md`) |
| Lịch tiệc | Tính từ hôm nay | Hôm nay · 7 ngày tới · Tháng này | "N tiệc cần kiểm tra sân khấu": tiệc từ hôm nay tới hết 7 ngày tới có phiếu BEO ghi sân khấu lệch hoặc kích thước trong BEO khác layout; tiệc chưa có BEO không tính (T7). Từ 23/12/2026 cả 3 số đếm phiếu BEO |
| Hồ sơ | Hiện tại | Hết hạn · Sắp hết hạn · Còn hiệu lực | Không có (người dùng bỏ 23/12/2026). Số ngày "sắp hết hạn" vẫn đặt ở Quản trị → Nguồn dữ liệu → ô Hồ sơ |

- Bên dưới các thẻ: ô **"Cần xử lý hôm nay"**.
  - Bảng 5 dòng: Ứng dụng · Việc · Hạn · Trạng thái.
  - Góc phải có nút **⚙ Cài đặt**.
  - **Chỉ ADMIN** được cài đặt. Bấm ⚙ mở **trang riêng trong Quản trị** (đã chốt 16/12/2026, khung máy tính `CaiDat_CanXuLy`, điện thoại `MCaiDat_CanXuLy`); trang không có mục trên menu, có link "‹ Về Trang chủ", nút Hủy / Lưu.
    - **Hiển thị:** Số dòng hiển thị (mặc định 5, sửa được) · Thứ tự (Theo hạn – trễ lâu nhất lên đầu / Theo ứng dụng).
    - **Ứng dụng và loại việc:** mỗi ứng dụng một công tắc "Đưa vào" và các ô tick loại việc:
      - Bảo trì: Trễ hạn · Đến hạn hôm nay
      - MAINTENANCE REQUIRED: Quá hạn · Chờ xử lý · Đang chờ duyệt
      - Lịch tiệc: Cần kiểm tra sân khấu · Chưa có BEO
      - Hồ sơ: Hết hạn · Sắp hết hạn
      - Năng Lượng: Số liệu bất thường (chỉ đưa vào khi có lỗi)
    - Điện thoại: mỗi ứng dụng một thẻ (tên · công tắc · ô tick); nút Hủy / Lưu ở cuối trang; thanh QUẢN TRỊ dưới cùng không tô mục con nào.
  - **Ngay từ đầu** ô chỉ hiện việc mà tài khoản đó được xem (theo ứng dụng và bộ phận được phép); Admin cài đặt nội dung chung, rồi mỗi người chỉ thấy phần trong quyền của mình (T11 trong bản đánh giá: giữ ⚙ cho Admin).
  - **Người dùng chốt 23/12/2026: 1a 2a 3a** (trả lời "Ok" cho đề xuất).
    - 1a: chưa cài đặt thì bật sẵn việc gấp: Trễ hạn, Đến hạn hôm nay, Quá hạn (phiếu sửa chữa), Cần kiểm tra sân khấu, Hết hạn (hồ sơ).
    - 2a: Cần kiểm tra sân khấu và Chưa có BEO tính tiệc hôm nay và ngày mai.
    - 3a: việc bảo trì có hạn đúng hôm nay ghi "Đến hạn hôm nay"; số đếm Trễ hạn ở nơi khác giữ nguyên.
  - ✅ Đã làm 23/12/2026. Điểm tự chọn, chờ duyệt:
    1. Quá số dòng đã cài thì có nút "Xem cả N việc ›", góc tiêu đề ghi tổng số thật (như các trang Tổng quan).
    2. Hạn của phiếu sửa chữa = lúc báo + thời hạn theo mức độ (Cấp thiết 1 ngày, Kế hoạch tuần 7 ngày, Kế hoạch tháng 30 ngày).
    3. Mỗi phiếu chỉ hiện một dòng: đã quá hạn thì ghi "Quá hạn N ngày" thay cho trạng thái.
    4. Việc bảo trì chỉ lấy của tháng này (đúng các việc của số Trễ hạn ở thẻ Bảo trì). Cột Việc ghi "tên thiết bị · mã".
    5. Chưa có dòng Năng Lượng trong trang cài đặt vì ứng dụng này chưa có.
    6. Số dòng hiển thị từ 1 đến 50. Nút Lưu chỉ sáng khi có thay đổi. Mỗi lần lưu ghi Nhật ký thay đổi.

> 🔒 **CHỐT ô "Cần xử lý hôm nay" và trang cài đặt (23/12/2026):** bật sẵn việc gấp; tiệc tính hôm nay + ngày mai; hạn đúng hôm nay ghi "Đến hạn hôm nay"; chỉ Admin cài đặt · `src/home/can_xu_ly/`, `src/server/can_xu_ly.rs`, `src/api/can_xu_ly.rs`, `migrations/0038_can_xu_ly_hom_nay.sql`, nhánh `can-xu-ly-hom-nay`

### Điện thoại

- **Thanh trên cùng** (theo code hiện có, sắp xếp lại):
  - 1/4 bên trái: logo tròn chấm giữa, canh giữa theo chiều dọc của 2 dòng bên phải. Logo này sau này là ảnh đại diện của ứng dụng.
  - 3/4 bên phải, 2 dòng:
    1. "TECH // VẬN HÀNH"
    2. Chấm xanh + tên người dùng (**luôn hiện đủ**, tên dài thì xuống dòng, không cắt) + nút "Đăng xuất".
  - Không có nút ☰.
- 5 thẻ xếp dọc (Năng Lượng sau Hồ sơ), cùng nội dung như bản máy tính, không có "Xem tổng quan ›".
- Ô "Cần xử lý hôm nay" dạng danh sách, có nút ⚙ Cài đặt (cao 44px).
- **Thanh chọn ứng dụng ở cuối màn hình** (đã có trong code: `BottomNav`, `src/components/app_header.rs`). Ở trang chủ chỉ có nút "TRANG CHỦ ▲" chiếm hết chiều ngang. Danh sách mở từ nút ▲ **không có dòng "Tất cả ứng dụng"** (`/apps`); code hiện có dòng này, phải bỏ (T12).

## 3. Phần chung của các trang Tổng quan (cấp 2)

- **Đầu trang**:
  - Trái: tiêu đề **"Tổng quan"** (không ghi tên ứng dụng, không đường dẫn, không câu ghi phạm vi).
  - Phải: ô chọn **Tháng 1 → 12 / Quý 1 → 4** (không có chữ "Kỳ") và ô chọn **Năm**. Giữ ô này trên mọi trang Tổng quan, kể cả Lịch tiệc và Hồ sơ (T13 trong bản đánh giá: giữ như đã chốt).
  - **Ô Năm (T14):** từ năm sớm nhất có dữ liệu tới năm nay + 1; mặc định năm nay.
  - **Đường dẫn (T16):** Bảo trì `/bao-tri/tong-quan` (mở link cũ `/dashboard` tự chuyển sang đây), MAINTENANCE REQUIRED `/sua-chua/tong-quan`, Lịch tiệc `/events/tong-quan`, Hồ sơ `/ho-so/tong-quan`. Bấm tên ứng dụng trên menu mở Tổng quan.
  - **Chiều cao (T15):** ô chọn kỳ và nút ⚙ ở trang Tổng quan cao 44px; ô lọc ở các trang chức năng cao 38px.
  - Điện thoại: tiêu đề ở trên, 2 ô chọn nằm cùng một hàng bên dưới (cao 44px).
- **Biểu đồ theo thời gian** (cập nhật 16/12/2026): chọn **năm** thì trục là các tháng; chọn **tháng** thì trục là các ngày (riêng Bảo trì giữ chia theo tuần); chọn **quý** thì chia theo 3 tháng của quý. Cột / thanh nào cũng ghi số. Áp dụng cho mọi ứng dụng có biểu đồ theo thời gian.
- Các ô số trùng với trang chủ phải cùng tên, phạm vi, đơn vị với thẻ ở trang chủ.
- Điện thoại: ô số xếp 2 cột; bảng đổi thành danh sách; có thanh chọn ứng dụng ở cuối màn hình, gồm nút tên ứng dụng ▲ và các mục con kéo ngang.

- **Người dùng chốt 23/12/2026 (Tổng quan Sửa chữa, Lịch tiệc, Hồ sơ): 1a 2a 3a.**
  - 1a: số hiện tại (Chờ xử lý, Đang sửa, Đang chờ duyệt, Hôm nay, 7 ngày tới, Hết hạn…) giữ nguyên khi đổi kỳ; chỉ Đã đóng trong tháng, Tháng này, bảng Mới báo và Cần gia hạn đổi theo kỳ.
  - 2a: bảng hiện 5 dòng + nút xem tất cả. **Phải ghi tổng số thật**, nguyên văn: "phải có số báo là bao nhiêu. Ví dụ thưc tế 10 nhưng hiển thị 5 thì phải có số 10 để người dùng biết mà xem".
  - 3a: ai dùng được ứng dụng thì xem được Tổng quan, số tính theo phạm vi người đó được xem; không thêm dòng quyền.
  - ✅ Đã làm 23/12/2026. Điểm tự chọn, người dùng duyệt 23/12/2026 ("Ok"):
    1. ~~Lịch tiệc, ô "Tháng N": kỳ hiện tại đếm từ hôm nay đến hết kỳ~~ → người dùng đổi 23/12/2026: mọi số của Tổng quan Lịch tiệc theo kỳ đang chọn, xem mục 4 "Lịch tiệc".
    2. Hồ sơ, bảng Cần gia hạn: kỳ hiện tại hiện mọi hồ sơ hết hạn + sắp hết hạn (khớp 2 ô số); chọn kỳ khác thì hiện hồ sơ có ngày hết hạn trong kỳ đó.
    3. Bấm "Xem cả N …" thì mở rộng tại chỗ, tối đa 300 dòng; nhiều hơn thì ghi "Còn N … khác".
    4. Bấm LỊCH TIỆC vẫn mở Lịch tuần (anh chọn 20/12/2026, sau T16); MAINTENANCE REQUIRED và Hồ sơ mở Tổng quan.
    5. Bấm tên tiệc mở Chi tiết tiệc (nếu có BEO), bấm tên hồ sơ mở Chi tiết hồ sơ; dòng phiếu sửa chữa chưa có link.

> 🔒 **CHỐT Tổng quan MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ (23/12/2026):** 1a 2a 3a; bảng 5 dòng luôn ghi tổng số thật ở tiêu đề và ở nút "Xem cả N …" · khung chung `src/components/ui/tong_quan.rs`; số liệu `src/{sua_chua,event_visual,ho_so}/server/tong_quan.rs`; trang `src/{sua_chua,event_visual,ho_so}/giao_dien/tong_quan.rs`, commit 15eaaaa

## 4. Nội dung từng trang Tổng quan

### Bảo trì

- Ô số: Kế hoạch · Đã hoàn thành · Sắp đến hạn · Trễ hạn · Thiết bị đang quản lý.
- **Cách đếm (T6, đã chốt, dùng chung cho thẻ Bảo trì ở Trang chủ):** trong kỳ đang lọc, mỗi việc kế hoạch thuộc đúng một nhóm; Đã hoàn thành + Sắp đến hạn + Trễ hạn = Kế hoạch của kỳ.
  - Sắp đến hạn: chưa làm, ngày kế hoạch sau hôm nay.
  - Trễ hạn: chưa làm, ngày kế hoạch là hôm nay hoặc trước hôm nay.
  - Code hiện tại khác: "Chưa làm" gồm cả việc quá hạn (`src/api/dashboard.rs`).
- Biểu đồ "Hoàn thành theo tuần" (chọn quý: "Hoàn thành theo tháng").
  - **Người dùng chốt 22/12/2026 (B có sửa):** mỗi tuần (quý: mỗi tháng) **1 cột**, chia màu chồng lên nhau: **xanh lá = Đã hoàn thành**, **vàng = Sắp đến hạn**, **đỏ = Trễ hạn** (cách đếm T6). Có phần nào thì hiện phần đó. **Số liệu ghi bên trong cột** (từng phần). **Bên dưới cột là tổng.** Kỳ lọc là kỳ sau hôm nay (tương lai, kế hoạch dự kiến) thì cột đổi thành **màu xanh da trời**. Chỉ khi **cả kỳ lọc** nằm sau hôm nay (ví dụ chọn tháng 1/2027) mới đổi xanh da trời; kỳ lọc có chứa hôm nay thì các tuần sau hôm nay vẫn tô vàng (sắp đến hạn) (người dùng chọn b, 22/12/2026). Thay cho 2 cột Kế hoạch / Đã hoàn thành.
  - ✅ Đã làm 22/12/2026 (`698eee1`, `2cd7240`). Điểm tự chọn, chờ duyệt: phần có việc cao tối thiểu 18px để đọc được số (phần rất nhỏ không đúng tỷ lệ tuyệt đối); chú thích chỉ hiện màu đang có; việc đã làm sớm trong kỳ tương lai vẫn màu xanh lá; chữ số trắng trên nền xanh lá và đỏ, chữ đậm trên nền vàng và xanh da trời.

> 🔒 **CHỐT biểu đồ Tổng quan Bảo trì (22/12/2026):** 1 cột chồng màu, xanh lá = Đã hoàn thành, vàng = Sắp đến hạn, đỏ = Trễ hạn, phần nào có thì hiện, số trong cột, tổng bên dưới; kỳ sau hôm nay thì cột xanh da trời "Kế hoạch dự kiến" · `src/pages/bao_tri/tong_quan/bieu_do_hoan_thanh.rs`, `src/server/maintenance_overview.rs`, commit 2cd7240

- Theo nhóm thiết bị (đã hoàn thành / kế hoạch).
- Trễ hạn (5 dòng + "Xem cả N việc trễ hạn ›"). Cột: Mã · Thiết bị · Trễ. Đã bỏ cột "Việc" (Claude tự thêm, không có trong code hay Sheet, chưa được duyệt).
- Sắp đến hạn, 7 ngày tới (T18: code đang 30 ngày, đổi thành 7) (5 dòng + "Xem lịch tháng ›"). Cột: Mã · Thiết bị · Hạn.
- Mục con: Tổng quan · Danh sách thiết bị · Kế hoạch năm · Lịch bảo trì tháng · Lịch sử bảo trì · Lịch sử sửa chữa (đã bỏ Nhập / Xuất, xem `bao-tri.md`).

### MAINTENANCE REQUIRED (Sửa chữa)

- Ô số: Chờ xử lý · Đang sửa · Đang chờ duyệt · Đã đóng trong tháng.
- **Cách đếm "Đang chờ duyệt" (C4)** — dùng chung cho ô số ở trang chủ và Tổng quan: gồm các phiếu đang ở Chờ duyệt · <kết quả>, Thiếu vật tư, Chờ nhà thầu, Đang theo dõi, Đề xuất hủy.
- Bảng Đang chờ duyệt (Mã · Nội dung · Vị trí · Người nhận · Trạng thái); trạng thái lấy như thẻ ở tab Đang chờ duyệt (Chờ duyệt · <kết quả>, Thiếu vật tư, Chờ nhà thầu, Đang theo dõi, Đề xuất hủy). Thay cho bảng Phiếu quá hạn.
- Mới báo, 5 phiếu gần nhất (Mã · Nội dung · Bộ phận báo · Trạng thái · Lúc).
- **Đã bỏ**: Theo trạng thái, Theo mức ưu tiên, Theo hạng mục.
- **Quá hạn** tính theo mức độ, kể từ lúc báo (như code `src/sua_chua/logic.rs`): Cấp thiết quá 24 giờ, Kế hoạch tuần quá 7 ngày, Kế hoạch tháng quá 30 ngày. "Sắp quá hạn" từ nửa thời hạn.

### Lịch tiệc

**Người dùng đổi 23/12/2026** (thay 1a của riêng Lịch tiệc, thay bản vẽ `LichTiec`, `MobileLichTiec`): "phải liệt kê đúng số liệu của kỳ đang xem", "lấy thông tin từ lịch tuần (lịch tuần luôn là beo chuẩn)".

- Mọi số đếm trên **phiếu BEO** như Lịch tuần, trong đúng tháng / quý / năm đang chọn.
- Ô số: Tháng 12/2026 (tổng) · Đã diễn ra · Hôm nay · Sắp tới · Cần kiểm tra sân khấu. Ba ô giữa cộng lại bằng tổng.
- Tiệc theo ngày (chọn tháng: lưới 7 cột như tờ lịch) / Tiệc theo tháng (chọn quý: 3 ô). Nút Ẩn / Hiện, mở trang thì thu gọn.
- Danh sách tiệc: Ngày giờ · Sảnh · Tiệc · Sân khấu; 5 dòng + "Xem cả N tiệc". Bấm tên mở Chi tiết tiệc.
- Tiệc mới có trong Lịch tháng mà **chưa có phiếu BEO thì chưa tính**.

> 🔒 **CHỐT Tổng quan Lịch tiệc theo kỳ (23/12/2026):** số liệu của kỳ đang chọn, nguồn là phiếu BEO của Lịch tuần · `src/event_visual/server/tong_quan.rs`, `src/event_visual/giao_dien/tong_quan.rs`

Điểm tự chọn (chờ duyệt, 23/12/2026):

1. Tên các ô, khung lưới ngày và nhãn "Bình thường" (sân khấu không lệch, số đo khớp layout).
2. Ô "Hôm nay" chỉ hiện khi kỳ đang xem có hôm nay.
3. Danh sách: kỳ có hôm nay thì từ hôm nay trở đi lên đầu, ngày đã qua ở dưới; kỳ khác theo ngày tăng dần.
4. Cần kiểm tra sân khấu đếm cả kỳ, kể cả tiệc đã qua.
5. Thẻ Lịch tiệc ở Trang chủ (Hôm nay · 7 ngày tới · Tháng này) cũng đếm phiếu BEO, để cùng một ngày không ra hai số. Ô "Cần xử lý hôm nay" giữ nguyên: vẫn ghép Lịch tháng để báo "Chưa có BEO".

- **Đã bỏ**: Theo sảnh, Tấm sàn theo ngày, ô số "Tấm sàn dùng tuần này".

### Hồ sơ

- Ô số: Hết hạn · Sắp hết hạn · Còn hiệu lực · Tổng số hồ sơ.
- Cần gia hạn (Hồ sơ · Loại · Ngày hết hạn · Tình trạng).
- Theo loại (cần gia hạn / tổng).

## 5. Khác biệt giữa bản vẽ và code hiện tại (cần làm khi viết code)

Đây là danh sách để đối chiếu, chưa phải kế hoạch chi tiết.

- ~~Trang chủ hiện dùng nền tối, trang `/dashboard` dùng nền sáng~~: đã làm (TASK-116).
- ~~Trang chủ hiện chưa có thẻ Sửa chữa và Hồ sơ~~: đã làm (TASK-119). Còn thiếu thẻ Năng Lượng.
- ~~Máy tính: code đang có thanh ngang trên cùng (`src/components/app_header.rs`: tên app, "// BẢO TRÌ & SỰ KIỆN", đồng hồ, tên người dùng, Đăng xuất). Bản vẽ dùng menu dọc bên trái: tên app ở đầu cột, tên người dùng và Đăng xuất ở cuối cột; bỏ thanh ngang và đồng hồ.~~ Đã làm (TASK-116).
- ~~Đường dẫn `/overview` trùng với trang chủ: bỏ hẳn (T22)~~: đã làm (TASK-117).
- ~~Thanh trên cùng trên điện thoại xếp một hàng và cắt tên người dùng~~: đã làm (TASK-116).
- ~~Ô chọn Tháng/Quý chưa có~~: đã có viên gạch dùng chung (TASK-121); các trang dùng nó dần theo từng TASK.
- Bảo trì đã có 6 mục con (TASK-117). Trong `src/components/nav.rs`, Sửa chữa, Lịch tiệc, Hồ sơ **vẫn chưa có mục con nào** (kiểm lại 16/12/2026: `sub_items` chỉ trả mục con cho Bảo trì và Quản trị). Năng Lượng chưa có trong menu. Các mục con sau trong bản vẽ là **đề xuất**, chưa chốt chức năng:
  - Sửa chữa: ~~Tổng quan · Phiếu sửa chữa · Tạo phiếu~~ → đã chốt: Tổng quan · MAINTENANCE REQUIRED (tên tạm), xem `sua-chua.md`
  - Lịch tiệc: Tổng quan · Lịch tuần · Lịch tháng · Check thiết bị (đổi tên từ "Sân khấu & sàn") → đã chốt các màn hình, xem `lich-tiec.md` (Check thiết bị mới là bản mẫu, code chưa có)
  - Hồ sơ: Tổng quan · Danh sách hồ sơ · Hướng dẫn vận hành (đổi từ "Thêm hồ sơ") → đã chốt các màn hình, xem `ho-so.md`
- Tab nhóm phiếu mới trong code đã là "Chờ xử lý" (`src/sua_chua/page.rs`), khớp bản vẽ. Nhãn trạng thái từng phiếu giữ Mới / Cần bổ sung (đã bỏ "Đã xác nhận" vì bỏ bước Xác nhận, F6).
- Một số ô số chưa kiểm tra được code có đủ dữ liệu để tính hay không: "Đang chờ vật tư, nhà thầu", "Cần kiểm tra sân khấu", "Theo loại" (Hồ sơ).
- ~~Phần cài đặt ô "Cần xử lý hôm nay" chưa có trong code~~: đã làm 23/12/2026.

## 6. Việc tiếp theo

1. ~~Vẽ các màn hình chức năng của Bảo trì~~: đã chốt, xem `bao-tri.md`.
   ~~Sửa chữa (MAINTENANCE REQUIRED)~~: đã chốt, xem `sua-chua.md`.
   ~~Lịch tiệc~~: đã chốt, xem `lich-tiec.md`.
   ~~Hồ sơ~~: đã chốt, xem `ho-so.md`.
   Quản trị: đang chốt từng màn hình, xem `quan-tri.md`.
2. ~~Vẽ màn hình cài đặt ô "Cần xử lý hôm nay" (chỉ ADMIN)~~: đã chốt máy tính và điện thoại.
3. Sau khi chốt giao diện mới viết code, và mỗi phần code phải được duyệt trước.
