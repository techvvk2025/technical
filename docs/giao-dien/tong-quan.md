# Đặc tả giao diện: Trang chủ và trang Tổng quan của từng ứng dụng

Trạng thái: **đã chốt giao diện** (14/12/2026). Chưa viết code.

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
 └─ Hồ sơ     › Tổng quan     (cấp 2)
```

Quy tắc:

- Trang chủ chỉ tóm tắt. Danh sách dài nằm trong trang Tổng quan của từng ứng dụng.
- Cùng một con số thì phải cùng **tên**, cùng **phạm vi** (tháng, đang mở…), cùng **đơn vị** ở trang chủ và ở trang Tổng quan.
- Mỗi ứng dụng có mục con đầu tiên là **"Tổng quan"**.
- Một giao diện sáng duy nhất cho mọi trang (không trộn nền tối và nền sáng).
- **Màu và font chung (T2, theo bản vẽ):** nền `#f4f3ef`, chữ `#16202a`, màu nhấn `#0b4f52`, font Be Vietnam Pro. Áp cho mọi trang, kể cả thanh menu, Lịch tiệc, Hồ sơ. Code hiện dùng bộ màu khác; đổi khi viết code.
- Mục "Sửa chữa" trong menu Bảo trì đổi tên thành **"Lịch sử sửa chữa"** để không trùng với ứng dụng MAINTENANCE REQUIRED.
- "Quét mail" nằm ở Quản trị → Nguồn dữ liệu → ô Lịch tiệc, chỉ Admin dùng; không còn là một ứng dụng.
- **Admin thấy đủ Quản trị; tài khoản thường chỉ thấy mục "Tài khoản của tôi"** trong Quản trị. Các thẻ của Quản trị không bao giờ hiện ở trang chủ hay trang Tổng quan; chỉ xuất hiện trong mục Quản trị. Xem `quan-tri.md`.

## 2. Trang chủ (cấp 1)

### Máy tính

- **Menu dọc bên trái (dùng chung mọi màn hình máy tính, khung `Nav`)** — chốt 15/12/2026 (phương án C). Không dùng thanh menu ngang như code hiện tại.
  1. **Đầu cột:** logo tròn chấm giữa + "TECH // VẬN HÀNH" (thay cho "KT · Kỹ thuật · Quản lý vận hành").
  2. **Giữa:** các mục menu (TRANG CHỦ, BẢO TRÌ, MAINTENANCE REQUIRED, LỊCH TIỆC, HỒ SƠ, QUẢN TRỊ) và mục con của mục đang mở.
  3. **Cuối cột:** chấm xanh + tên người đăng nhập (**luôn hiện đủ**, tên dài thì xuống dòng, không cắt; bấm vào tên mở "Tài khoản của tôi"), nút "Đăng xuất" ngay dưới tên.
  - Khi viết code: cột menu cao bằng màn hình và đứng yên khi cuộn trang, để phần tên + Đăng xuất luôn ở đáy màn hình. Menu dài hơn màn hình thì phần mục menu cuộn riêng, không che phần tên.
  - Không có đồng hồ và dòng "// BẢO TRÌ & SỰ KIỆN" như code hiện tại.
- **Không có** phần đầu trang (không dòng ngày, không tiêu đề "Trang chủ", không câu giới thiệu).
- 4 thẻ xếp một hàng: **Bảo trì, MAINTENANCE REQUIRED (tên tạm của Sửa chữa), Lịch tiệc, Hồ sơ**.
  - Mỗi thẻ: tên ứng dụng, phạm vi ở góc phải, 3 con số, một dòng ghi chú bên dưới.
  - **Không có** dòng "Xem tổng quan ›". Bấm vào thẻ mở trang Tổng quan của ứng dụng đó (T10).
  - **Ai thấy thẻ (T9):** thẻ chỉ hiện khi người dùng được dùng ứng dụng đó. Thẻ không được xem thì ẩn hẳn, các thẻ còn lại xếp lại cho kín hàng, không để khoảng trống.
  - **Số theo quyền (T9):** số của MAINTENANCE REQUIRED tính trong phạm vi người đó được xem (người thường: phiếu của mình và bộ phận mình).
  - **Khi lỗi (T9):** thẻ nào không tải được thì chỉ thẻ đó ghi "Không tải được", các thẻ khác vẫn hiện.

| Thẻ | Phạm vi | 3 con số | Dòng ghi chú |
|---|---|---|---|
| Bảo trì | Theo kỳ đang chọn ở Tổng quan Bảo trì | Đã hoàn thành · Sắp đến hạn · Trễ hạn | Thanh tiến độ "đã hoàn thành / kế hoạch" |
| MAINTENANCE REQUIRED | Đang mở | Chờ xử lý · Đang sửa · Đang chờ duyệt | "Đã đóng trong tháng: N phiếu" |
| Lịch tiệc | Tính từ hôm nay | Hôm nay · 7 ngày tới · Tháng này | "N tiệc cần kiểm tra sân khấu": tiệc từ hôm nay tới hết 7 ngày tới có phiếu BEO ghi sân khấu lệch hoặc kích thước trong BEO khác layout; tiệc chưa có BEO không tính (T7) |
| Hồ sơ | Hiện tại | Hết hạn · Sắp hết hạn · Còn hiệu lực | "Sắp hết hạn = trong N ngày tới" (N đặt ở Quản trị → Nguồn dữ liệu → ô Hồ sơ, mặc định 60 theo `migrations/0017_ho_so.sql`; dòng ghi chú tự hiện số N) |

- Bên dưới 4 thẻ: ô **"Cần xử lý hôm nay"**.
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

### Điện thoại

- **Thanh trên cùng** (theo code hiện có, sắp xếp lại):
  - 1/4 bên trái: logo tròn chấm giữa, canh giữa theo chiều dọc của 2 dòng bên phải. Logo này sau này là ảnh đại diện của ứng dụng.
  - 3/4 bên phải, 2 dòng:
    1. "TECH // VẬN HÀNH"
    2. Chấm xanh + tên người dùng (**luôn hiện đủ**, tên dài thì xuống dòng, không cắt) + nút "Đăng xuất".
  - Không có nút ☰.
- 4 thẻ xếp dọc, cùng nội dung như bản máy tính, không có "Xem tổng quan ›".
- Ô "Cần xử lý hôm nay" dạng danh sách, có nút ⚙ Cài đặt (cao 44px).
- **Thanh chọn ứng dụng ở cuối màn hình** (đã có trong code: `BottomNav`, `src/components/app_header.rs`). Ở trang chủ chỉ có nút "TRANG CHỦ ▲" chiếm hết chiều ngang. Danh sách mở từ nút ▲ **không có dòng "Tất cả ứng dụng"** (`/apps`); code hiện có dòng này, phải bỏ (T12).

## 3. Phần chung của 4 trang Tổng quan (cấp 2)

- **Đầu trang**:
  - Trái: tiêu đề **"Tổng quan"** (không ghi tên ứng dụng, không đường dẫn, không câu ghi phạm vi).
  - Phải: ô chọn **Tháng 1 → 12 / Quý 1 → 4** (không có chữ "Kỳ") và ô chọn **Năm**. Giữ ô này trên mọi trang Tổng quan, kể cả Lịch tiệc và Hồ sơ (T13 trong bản đánh giá: giữ như đã chốt).
  - **Ô Năm (T14):** từ năm sớm nhất có dữ liệu tới năm nay + 1; mặc định năm nay.
  - **Đường dẫn (T16):** Bảo trì `/bao-tri/tong-quan` (mở link cũ `/dashboard` tự chuyển sang đây), MAINTENANCE REQUIRED `/sua-chua/tong-quan`, Lịch tiệc `/events/tong-quan`, Hồ sơ `/ho-so/tong-quan`. Bấm tên ứng dụng trên menu mở Tổng quan.
  - **Chiều cao (T15):** ô chọn kỳ và nút ⚙ ở trang Tổng quan cao 44px; ô lọc ở các trang chức năng cao 38px.
  - Điện thoại: tiêu đề ở trên, 2 ô chọn nằm cùng một hàng bên dưới (cao 44px).
- **Biểu đồ theo thời gian**: chọn tháng thì chia theo tuần; chọn **quý thì chia theo 3 tháng của quý**. Áp dụng cho mọi ứng dụng có biểu đồ theo thời gian.
- Các ô số trùng với trang chủ phải cùng tên, phạm vi, đơn vị với thẻ ở trang chủ.
- Điện thoại: ô số xếp 2 cột; bảng đổi thành danh sách; có thanh chọn ứng dụng ở cuối màn hình, gồm nút tên ứng dụng ▲ và các mục con kéo ngang.

## 4. Nội dung từng trang Tổng quan

### Bảo trì

- Ô số: Kế hoạch · Đã hoàn thành · Sắp đến hạn · Trễ hạn · Thiết bị đang quản lý.
- **Cách đếm (T6, đã chốt, dùng chung cho thẻ Bảo trì ở Trang chủ):** trong kỳ đang lọc, mỗi việc kế hoạch thuộc đúng một nhóm; Đã hoàn thành + Sắp đến hạn + Trễ hạn = Kế hoạch của kỳ.
  - Sắp đến hạn: chưa làm, ngày kế hoạch sau hôm nay.
  - Trễ hạn: chưa làm, ngày kế hoạch là hôm nay hoặc trước hôm nay.
  - Code hiện tại khác: "Chưa làm" gồm cả việc quá hạn (`src/api/dashboard.rs`).
- Biểu đồ "Hoàn thành theo tuần" (chọn quý: "Hoàn thành theo tháng").
- Theo nhóm thiết bị (đã hoàn thành / kế hoạch).
- Trễ hạn (5 dòng + "Xem cả N việc trễ hạn ›"). Cột: Mã · Thiết bị · Trễ. Đã bỏ cột "Việc" (Claude tự thêm, không có trong code hay Sheet, chưa được duyệt).
- Sắp đến hạn, 7 ngày tới (T18: code đang 30 ngày, đổi thành 7) (5 dòng + "Xem lịch tháng ›"). Cột: Mã · Thiết bị · Hạn.
- Mục con: Tổng quan · Danh sách thiết bị · Kế hoạch năm · Lịch bảo trì tháng · Lịch sử bảo trì · Lịch sử sửa chữa (đã bỏ Nhập / Xuất, xem `bao-tri.md`).

### MAINTENANCE REQUIRED (Sửa chữa)

- Ô số: Chờ xử lý · Đang sửa · Đang chờ duyệt · Đã đóng trong tháng.
- Bảng Đang chờ duyệt (Mã · Nội dung · Vị trí · Người nhận · Trạng thái); trạng thái lấy như thẻ ở tab Đang chờ duyệt (Chờ duyệt · <kết quả>, Thiếu vật tư, Chờ nhà thầu, Đang theo dõi, Đề xuất hủy). Thay cho bảng Phiếu quá hạn.
- Mới báo, 5 phiếu gần nhất (Mã · Nội dung · Bộ phận báo · Trạng thái · Lúc).
- **Đã bỏ**: Theo trạng thái, Theo mức ưu tiên, Theo hạng mục.
- **Quá hạn** tính theo mức độ, kể từ lúc báo (như code `src/sua_chua/logic.rs`): Cấp thiết quá 24 giờ, Kế hoạch tuần quá 7 ngày, Kế hoạch tháng quá 30 ngày. "Sắp quá hạn" từ nửa thời hạn.

### Lịch tiệc

- Ô số: Hôm nay · 7 ngày tới · Tháng này · Cần kiểm tra sân khấu.
- 7 ngày tới (số tiệc mỗi ngày).
- Hôm nay và ngày mai (Giờ · Sảnh · Tiệc · Sân khấu: "Khớp BEO" / "Cần kiểm tra").
- **Đã bỏ**: Theo sảnh, Tấm sàn theo ngày, ô số "Tấm sàn dùng tuần này".

### Hồ sơ

- Ô số: Hết hạn · Sắp hết hạn · Còn hiệu lực · Tổng số hồ sơ.
- Cần gia hạn (Hồ sơ · Loại · Ngày hết hạn · Tình trạng).
- Theo loại (cần gia hạn / tổng).

## 5. Khác biệt giữa bản vẽ và code hiện tại (cần làm khi viết code)

Đây là danh sách để đối chiếu, chưa phải kế hoạch chi tiết.

- Trang chủ hiện dùng nền tối, trang `/dashboard` dùng nền sáng: phải về một giao diện.
- Trang chủ hiện chưa có thẻ Sửa chữa và Hồ sơ.
- Máy tính: code đang có thanh ngang trên cùng (`src/components/app_header.rs`: tên app, "// BẢO TRÌ & SỰ KIỆN", đồng hồ, tên người dùng, Đăng xuất). Bản vẽ dùng menu dọc bên trái: tên app ở đầu cột, tên người dùng và Đăng xuất ở cuối cột; bỏ thanh ngang và đồng hồ.
- Đường dẫn `/overview` trùng với trang chủ: bỏ hẳn (T22, đã chốt); mở link cũ ra trang "không tìm thấy".
- Thanh trên cùng trên điện thoại hiện xếp một hàng và cắt tên người dùng ở khoảng 96px (`max-w-[6rem] truncate`).
- Ô chọn Tháng/Quý chưa có. Hiện chỉ có chọn năm ở một số trang.
- Trong `src/components/nav.rs`, Sửa chữa, Lịch tiệc, Hồ sơ **chưa có mục con nào**. Các mục con sau trong bản vẽ là **đề xuất**, chưa chốt chức năng:
  - Sửa chữa: ~~Tổng quan · Phiếu sửa chữa · Tạo phiếu~~ → đã chốt: Tổng quan · MAINTENANCE REQUIRED (tên tạm), xem `sua-chua.md`
  - Lịch tiệc: Tổng quan · Lịch tuần · Lịch tháng · Check thiết bị (đổi tên từ "Sân khấu & sàn") → đã chốt các màn hình, xem `lich-tiec.md` (Check thiết bị mới là bản mẫu, code chưa có)
  - Hồ sơ: Tổng quan · Danh sách hồ sơ · Hướng dẫn vận hành (đổi từ "Thêm hồ sơ") → đã chốt các màn hình, xem `ho-so.md`
- Tab nhóm phiếu mới trong code đã là "Chờ xử lý" (`src/sua_chua/page.rs`), khớp bản vẽ. Nhãn trạng thái từng phiếu giữ Mới / Đã xác nhận / Cần bổ sung.
- Một số ô số chưa kiểm tra được code có đủ dữ liệu để tính hay không: "Đang chờ vật tư, nhà thầu", "Cần kiểm tra sân khấu", "Theo loại" (Hồ sơ).
- Phần cài đặt ô "Cần xử lý hôm nay" chưa có trong code (bản vẽ đã chốt: `CaiDat_CanXuLy`, `MCaiDat_CanXuLy`).

## 6. Việc tiếp theo

1. ~~Vẽ các màn hình chức năng của Bảo trì~~: đã chốt, xem `bao-tri.md`.
   ~~Sửa chữa (MAINTENANCE REQUIRED)~~: đã chốt, xem `sua-chua.md`.
   ~~Lịch tiệc~~: đã chốt, xem `lich-tiec.md`.
   ~~Hồ sơ~~: đã chốt, xem `ho-so.md`.
   Quản trị: đang chốt từng màn hình, xem `quan-tri.md`.
2. ~~Vẽ màn hình cài đặt ô "Cần xử lý hôm nay" (chỉ ADMIN)~~: đã chốt máy tính và điện thoại.
3. Sau khi chốt giao diện mới viết code, và mỗi phần code phải được duyệt trước.
