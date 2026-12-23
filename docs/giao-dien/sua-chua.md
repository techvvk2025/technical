# Giao diện màn hình chức năng Sửa chữa — "MAINTENANCE REQUIRED" (đã chốt)

Tài liệu này ghi lại giao diện các màn hình chức năng của ứng dụng Sửa chữa đã được chốt trên bản vẽ (canvas).
Đây là căn cứ để viết code giao diện sau này. **Giao diện đã chốt.** Code đã có: tên MAINTENANCE REQUIRED trên menu và trang `/sua-chua` (TASK-117), tab "Chờ xử lý". Các khác biệt còn lại ghi ở mục 4, chưa làm.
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

- **Ai thấy phiếu nào (S1, đã chốt):** Người theo dõi / Người quản trị thấy phiếu của mình và của bộ phận mình; bộ phận Kỹ thuật và Admin thấy tất cả.

## 2. Màn hình máy tính

### Danh sách MAINTENANCE REQUIRED (`src/sua_chua/page.rs`)

- **Dòng tiêu đề:** "MAINTENANCE REQUIRED" · ô tìm kiếm + Tìm · Hạng mục · **Tháng/Quý (mới)** · **Năm (mới)**. Lọc theo ngày báo sửa (S2).
- **Đã bỏ** nút "+ Báo sửa" ở dòng tiêu đề. Thay bằng nút "+ Tạo yêu cầu sửa chữa" ở dòng tab.
- **Tab:**
  - Chờ xử lý (N) · Đang sửa (N) · **Đang chờ duyệt (N)** (đổi tên từ "Đang chờ"; tab này không có nút Nhận sửa) · Đã đóng (N).
  - "+ Tạo yêu cầu sửa chữa" nằm cuối dòng tab, bên phải.
- **Mỗi phiếu là một thẻ**, gồm:
  - mức độ, trạng thái, mã, nhãn quá hạn / sắp quá hạn;
  - tên đối tượng và ID thiết bị;
  - vị trí · hạng mục;
  - mô tả;
  - bộ phận · người báo · giờ báo · số lượng · số ảnh;
  - nút chính (đổi theo trạng thái) và Chi tiết;
  - **dòng phản hồi của bộ phận kỹ thuật** (khung màu dưới mô tả) khi phiếu đang chờ, cần bổ sung hoặc đề xuất hủy.
- **Nút chính trên thẻ theo trạng thái** (đã chốt 15/12/2026: `PhieuSuaChua`, `PhieuSuaChua_DangSua`, `PhieuSuaChua_DangCho`, `NhanSua`, `ThemVatTu`, `CapNhatNhaThau`, `DuyetHuy`, `BaoSua_BoSung`, `KetQuaSua_CanBoSung`):

| Trạng thái | Nút chính | Ai thấy nút | Dòng phản hồi trên thẻ |
|---|---|---|---|
| Mới | Nhận sửa (mở cửa sổ Nhận sửa) | Admin; Người quản trị thuộc bộ phận kỹ thuật | — |
| Chờ duyệt · <kết quả> | Duyệt · Trả lại (bắt buộc ghi "Lý do trả lại \*") | Admin; Người quản trị thuộc bộ phận kỹ thuật | "<Người theo dõi> ghi kết quả: …" |
| Cần bổ sung | Bổ sung thông tin (mở form Báo sửa chữa, tự điền sẵn nội dung cũ, khung `BaoSua_BoSung`) | Người báo | "Cần bổ sung: …" |
| Đang sửa | Ghi kết quả (mở cửa sổ Kết quả sửa chữa) + ⋯ "Trả lại hàng đợi" (phiếu về tab Chờ xử lý) | Người nhận sửa, Admin | — |
| Thiếu vật tư | **Thêm vật tư** (mở cửa sổ Thêm vật tư) | Người báo và người nhận sửa | "Thiếu vật tư, đề nghị bổ sung vật tư. Sau khi bổ sung vật tư đầy đủ, bộ phận sẽ tiến hành sửa chữa." + danh sách cần mua, ngày dự kiến |
| Chờ nhà thầu | **Cập nhật nhà thầu** | Người báo và người nhận sửa | "Chờ nhà thầu phản hồi. Sau khi nhà thầu phản hồi, bộ phận sẽ tiến hành sửa chữa." |
| Đang theo dõi | Ghi kết quả | Người có quyền "Kết quả: Đang theo dõi" (Cài đặt ứng dụng › MAINTENANCE REQUIRED, E5) | "Theo dõi đến dd/mm/yyyy, hết hạn tự chuyển Hoàn thành." |
| Đề xuất hủy | Duyệt hủy | Admin | "Hư hỏng, không sửa được, đề xuất hủy. Chờ Admin duyệt." |

- **Phân quyền (người dùng chốt; bộ phận kỹ thuật nhận sửa cho các bộ phận khác):**
  - **Tạo yêu cầu sửa chữa:** mọi tài khoản, trừ Người theo dõi thuộc bộ phận kỹ thuật.
  - **Nhận sửa:** Admin và Người quản trị thuộc bộ phận kỹ thuật. Hai vai trò này cũng duyệt nội dung do Người theo dõi thuộc bộ phận kỹ thuật gửi lên (tab "Đang chờ duyệt").
  - Code hiện tại khác: quyền xử lý là `can_handle` (Người quản trị trở lên, `src/sua_chua/logic.rs`), không xét bộ phận; ai đăng nhập cũng tạo được yêu cầu.
  - **Cửa sổ Nhận sửa** (`NhanSua`): Người sửa = "Tôi tự sửa" hoặc "Giao cho người theo dõi" (ô chọn Người theo dõi thuộc bộ phận kỹ thuật). Không có dòng mô tả dưới mỗi lựa chọn.
    - Tự sửa: kết quả có hiệu lực ngay, không cần duyệt.
    - Giao cho người theo dõi: người đó thấy phiếu ở tab Đang sửa (dòng "Giao: tên (bởi người giao)") và bấm Ghi kết quả; kết quả vào tab **Đang chờ duyệt** với nhãn "Chờ duyệt · <kết quả>", Admin / Người quản trị bấm **Duyệt** (kết quả có hiệu lực) hoặc **Trả lại** (phiếu về người theo dõi).
  - Code hiện tại chưa có giao phiếu, chưa có bước duyệt kết quả.
- **Thiếu vật tư / Chờ nhà thầu:** khi người nhận sửa ghi kết quả này, phiếu tự chuyển về cho người tạo phiếu để họ biết. Người tạo phiếu và người nhận sửa đều sửa được nội dung khi vật tư đủ / nhà thầu đã phản hồi.
- **Cửa sổ Thêm vật tư** (`ThemVatTu`): phản hồi của kỹ thuật · danh sách vật tư (Loại · Tên · Số lượng · Đã có · ×) + Thêm dòng · Dự kiến có vật tư · Ghi chú · Hình ảnh · nút Hủy / **Đủ vật tư, chuyển sửa** (không có nút Lưu) (phiếu về "Đang sửa" cho người nhận sửa).
- **Cửa sổ Cập nhật nhà thầu** (`CapNhatNhaThau`): phản hồi của kỹ thuật · Phản hồi của nhà thầu \* · Ngày nhà thầu hẹn · Hình ảnh · nút Hủy / **Nhà thầu đã phản hồi, chuyển sửa** (không có nút Lưu).
- **Cửa sổ Duyệt hủy thiết bị** (`DuyetHuy`, Admin): lý do đề xuất · Ghi chú / lý do (bắt buộc khi từ chối) · nút Hủy / Từ chối hủy / Duyệt hủy thiết bị.
- **Phân trang.**

### Báo sửa chữa (form tạo yêu cầu)

- **Thứ tự các ô:**
  1. Bộ phận yêu cầu / Người yêu cầu (chỉ xem).
  2. Hạng mục sửa chữa \*.
  3. **Tên hạng mục / Thiết bị** (ô chọn có gợi ý). Nếu hạng mục được đặt "bắt buộc chọn đúng" (ví dụ Thiết bị-CCDC-tài sản cố định) thì người báo phải chọn đúng một mục trong danh sách nguồn của hạng mục đó (D5).
  4. **Vị trí \***.
  5. Mô tả chi tiết tình trạng \*.
  6. Số lượng \* / Đơn vị.
  7. Mức độ yêu cầu (Cấp thiết · Kế hoạch tuần (mặc định) · Kế hoạch tháng).
  8. Hình ảnh tình trạng: tối đa 4 ảnh. Màn hình **không ghi sẵn** chữ "Tối đa 4 ảnh"; chỉ báo giới hạn khi người dùng chọn quá 4 ảnh (D6, áp dụng cả form Báo sửa chữa và Kết quả sửa).
- **Đã bỏ** ô "Đối tượng cần sửa" và dòng giải thích "Bàn, cửa… không có trong danh sách thì bỏ qua" (D5).
- **Danh sách gợi ý của ô 3 lấy từ database** (đã chốt): theo "Nguồn dữ liệu" của hạng mục đã chọn (cài ở Quản trị › Nguồn dữ liệu › MAINTENANCE REQUIRED, thẻ Hạng mục sửa chữa). Code cần thêm vào bảng `repair_categories` (`migrations/0022_sua_chua_v2.sql`): cột nguồn danh sách (trống = không có) và cột "bắt buộc chọn đúng tên". Hiện bảng chỉ có tên, `requires_location`, thứ tự, đang dùng.
- **Nút:** Hủy / Gửi yêu cầu.
- **Tên form giữ "Báo sửa chữa".**
- **Đã bỏ ô "Khu vực".** Ô "Vị trí cụ thể" đổi tên thành "Vị trí" (S3, chốt phương án a):
  - ô Vị trí gõ tự do, **không có gợi ý**; ghi vào cột VỊ TRÍ CHI TIẾT của Sheet, cột KHU VỰC để trống;
  - bỏ thẻ danh mục Khu vực ở Nguồn dữ liệu.
- **Vị trí bắt buộc khi** hạng mục có cờ "Bắt buộc vị trí" hoặc không chọn thiết bị trong danh sách (S4, theo code). Dấu \* chỉ hiện trong các trường hợp này.

### Chi tiết yêu cầu sửa chữa

- **Tên cửa sổ = tên hạng mục** của phiếu (ví dụ "Âm thanh"), không phải chữ "Chi tiết yêu cầu sửa chữa".
- **Thứ tự nội dung:**
  1. Mức độ · mã · trạng thái · tên đối tượng.
  2. Thông tin (3 cột): Hạng mục, Vị trí, Số lượng, Bộ phận · người yêu cầu, Báo lúc, Người nhận sửa, Kết thúc lúc.
  3. Thiết bị trong danh sách: bảo trì gần nhất, sửa chữa gần nhất, link "Lịch sử sửa chữa của thiết bị này".
  4. Mô tả tình trạng.
  5. Hình ảnh tình trạng + Thêm ảnh tình trạng.
  6. Kết quả / phản hồi của kỹ thuật, kèm vật tư (Dự kiến có: dd/mm/yyyy).
  7. Hình ảnh kết quả + Thêm ảnh kết quả.
  8. Dòng thời gian (không còn bước "Xác nhận thông tin", A2).
- **Nút cuối cửa sổ chỉ còn "Đóng"** (người dùng quyết, thay cho S5 của bản đánh giá). Mọi thao tác nằm ở nút chính trên thẻ phiếu trong danh sách.
- **Đã bỏ** nút "Lưu ghi chú", "Trả lại hàng đợi", "Ghi kết quả" và ô Ghi chú / lý do trong cửa sổ này.
- **Đã bỏ** mục "Liên kết ảnh trong Sheet cũ".
- **Ảnh phóng to (đã làm 22/12/2026, khung ảnh dùng chung `src/components/anh/`):** ảnh nhỏ (Chi tiết, ảnh xem trước ở Báo sửa và Kết quả) không còn mở tab mới. Máy tính: rê chuột vào ảnh nhỏ → ảnh lớn vừa màn hình, nền tối mờ, nút ✕; rời chuột khỏi ảnh lớn, bấm ✕ hoặc Esc → ẩn; bấm ảnh nhỏ → ảnh lớn ở lại tới khi bấm ✕ / Esc. Điện thoại: chạm → phóng to; chạm ✕ hoặc ra ngoài ảnh → ẩn. Nhiều ảnh có nút ‹ ›. Điểm tự chọn: `read.md` mục 9n, chờ duyệt (`docs/tien-do.md` mục 4).

> 🔒 **CHỐT ảnh phóng to (22/12/2026, làm theo đề xuất ở `docs/tien-do.md`, người dùng chưa phản đối; điểm tự chọn chờ duyệt):** máy tính rê chuột hiện / rời ảnh lớn, ✕, Esc ẩn / bấm giữ; điện thoại chạm hiện / chạm ✕ hoặc ngoài ảnh ẩn · `src/components/anh/phong_to.rs`, `src/sua_chua/giao_dien/anh.rs`, commit fe9f5d2

### Kết quả sửa chữa (7 bản vẽ, mỗi bản chọn một kết quả)

Ô "Kết quả \*" có 7 lựa chọn, xếp lưới 2 cột:

| Lựa chọn | Tên trong code hiện tại | Các ô hiện thêm |
|---|---|---|
| Hoạt động bình thường | Hoạt động bình thường (DONE) | Cách xử lý \* · Hình ảnh kết quả (không bắt buộc, S7) |
| **Đang theo dõi** (mới) | chưa có | **Thời hạn theo dõi \*** (nút gợi ý 3 / 7 / 14 / 30 ngày + ô ngày dd/mm/yyyy) · Ghi chú · Hình ảnh · hết hạn tự chuyển "Hoàn thành", không báo lại |
| Thiếu vật tư | Thiếu vật tư (WAITING_PARTS) | Vật tư / thiết bị cần mua \* (Loại · Tên · Số lượng · ×) · + Thêm dòng; **"Dự kiến có vật tư" là ô riêng, nằm ngoài khung vật tư, không bắt buộc (S9)**; Ghi chú · Hình ảnh |
| **Chờ nhà thầu phản hồi** | Chờ nhà thầu ngoài (WAITING_VENDOR) | Ghi chú (đã bỏ chữ "Nhà thầu") · Hình ảnh |
| **Cần bổ sung thông tin** (mới, thay nút "Cần bổ sung") | Cần bổ sung (NEED_INFO, code đặt ở bước xác nhận) | Nội dung cần bổ sung \* · Hình ảnh · người báo thấy nút "Bổ sung thông tin" trên thẻ |
| **Không nhận phiếu này** (thay nút "Từ chối") | Không thực hiện (NOT_DONE) | Lý do \* · Hình ảnh · phiếu **trả về tab Chờ xử lý** để người khác nhận (code đang đóng phiếu) |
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
- 7 bản Kết quả sửa chữa.

Cách trình bày:
- **Đầu trang và thanh dưới đáy** giống trang Tổng quan trên điện thoại. Thanh dưới có 2 tab: Tổng quan · MAINTENANCE REQUIRED.
- **Cửa sổ** hiện thành một thẻ trắng nằm giữa đầu trang và thanh dưới.
- **Chi tiết:**
  - thông tin chia 2 cột;
  - bảo trì gần nhất / sửa chữa gần nhất tách 2 dòng;
  - nút Đóng rộng hết chiều ngang.
- **Kết quả:**
  - 7 lựa chọn xếp 1 cột;
  - dòng vật tư thu nhỏ (Loại 88px · Tên co giãn · Số lượng 52px · ×);
  - 4 nút thời hạn theo dõi một hàng, ô ngày ở dòng dưới;
  - nút Hủy và Lưu kết quả rộng hết chiều ngang (Lưu rộng gấp đôi).

- **Phần thêm ngày 15/12/2026 không vẽ riêng bản điện thoại** (người dùng chốt): khi viết code, các thẻ, nút và cửa sổ mới (Nhận sửa, Thêm vật tư, Cập nhật nhà thầu, Duyệt hủy, Trả lại, Bổ sung thông tin, lựa chọn Cần bổ sung thông tin, tab Đang chờ duyệt, ⋯ Trả lại hàng đợi) theo đúng tiêu chuẩn điện thoại đã chốt ở trên: cửa sổ là thẻ trắng giữa đầu trang và thanh dưới, các lựa chọn xếp 1 cột, nút rộng hết chiều ngang, nút chính rộng gấp đôi nút phụ.

## 4. Khác biệt với code hiện tại (cần hỏi kỹ trước khi viết code)

- **Tên ứng dụng tạm "MAINTENANCE REQUIRED"**, menu bỏ "Tạo phiếu". Tên trên menu đã có (TASK-117); `src/components/nav.rs` vẫn chưa có mục con cho Sửa chữa (kiểm lại 16/12/2026).
- ✅ **Bộ lọc mới:** Tháng/Quý và Năm cho danh sách. Xong 22/12/2026 (`b425f01`): ô kỳ dùng chung `PeriodSelect`, lọc theo ngày báo sửa, số trên tab theo kỳ. Điểm tự chọn: mặc định tháng hiện tại (như các trang khác) nên phiếu còn mở của tháng trước không hiện ở tháng này; xem lịch sử một thiết bị thì bỏ kỳ và ẩn ô kỳ.

> 🔒 **CHỐT bộ lọc kỳ (22/12/2026):** Tháng/Quý + Năm theo ngày báo sửa, kỳ giữ trên địa chỉ trang `?ky=&nam=` · `src/sua_chua/giao_dien/danh_sach.rs`, `src/sua_chua/server/repo.rs` (`period_bounds`), commit b425f01
- **Tab "Chờ xử lý":** code đã dùng tên "Chờ xử lý" (`src/sua_chua/giao_dien/danh_sach.rs`), khớp bản vẽ (F7).
- ✅ **Form Báo sửa chữa:** xong 22/12/2026 (`b34b2cb`). Điểm tự chọn: không nhập Vị trí mà đã chọn thiết bị (hạng mục không bắt buộc vị trí) thì lấy vị trí của thiết bị ghi vào VỊ TRÍ CHI TIẾT; phiếu cũ có Khu vực vẫn hiện "Khu vực · chi tiết"; bảng `repair_areas` giữ lại (không xóa dữ liệu).
  - bỏ ô Khu vực;
  - ô "Vị trí cụ thể" đổi tên thành "Vị trí";
  - code hiện có ô Khu vực bắt buộc theo điều kiện; bỏ ô này, cờ "Bắt buộc vị trí" áp cho ô Vị trí.

> 🔒 **CHỐT form Báo sửa (22/12/2026):** bỏ ô Khu vực và thẻ Khu vực ở Nguồn dữ liệu, ô "Vị trí" (\* khi hạng mục bắt buộc vị trí hoặc không chọn thiết bị), cột KHU VỰC để trống · `src/sua_chua/giao_dien/bao_sua.rs`, `src/sua_chua/logic.rs` (`location_required`), commit b34b2cb
- ✅ **Chữ ghi lên cột KẾT QUẢ của Sheet giữ chữ cũ** (S8): "Chờ nhà thầu ngoài", "Không thực hiện"… (`result_label` ở `src/sua_chua/logic.rs`); app hiện tên mới. Hai kết quả mới ghi đúng tên mới: "Đang theo dõi", "Cần bổ sung thông tin". Xong 22/12/2026 (`276ef5c`, `d7d6b62`, `1ad828a`). Điểm tự chọn: "Không nhận phiếu này" đưa phiếu về Chờ xử lý nên cột KẾT QUẢ trống (dòng cũ vẫn "Không thực hiện"); phiếu Đang theo dõi ghi thêm "Theo dõi đến: dd/mm/yyyy" vào phản hồi kỹ thuật.
- ✅ **Chi tiết:** xong 22/12/2026 (`4e87ddd`). Điểm tự chọn: giữ 2 nút thêm ảnh (mục 2 có "Thêm ảnh tình trạng / kết quả"); phiếu không có hạng mục thì tên cửa sổ "Chi tiết yêu cầu sửa chữa"; khung kết quả thêm dòng "Đang theo dõi đến dd/mm/yyyy (hết hạn tự chuyển Hoàn thành)" và hiện "Cần bổ sung thông tin: …".
  - tên cửa sổ lấy theo hạng mục;
  - chỉ còn nút Đóng; code đang có các nút theo quyền và ô Ghi chú / lý do (`src/sua_chua/page.rs`).

> 🔒 **CHỐT Chi tiết (22/12/2026):** tên cửa sổ = tên hạng mục, cuối cửa sổ chỉ nút Đóng, bỏ ô Ghi chú / lý do và các nút thao tác · `src/sua_chua/giao_dien/chi_tiet.rs`, commit 4e87ddd
- ✅ (một phần) **Thẻ phiếu:** nút chính đổi theo trạng thái; code hiện chỉ có "Nhận sửa" (`src/sua_chua/page.rs:280`). Xong 22/12/2026 (`4e87ddd`, `bde7b9d`): Mới → Nhận sửa · Cần bổ sung → Bổ sung thông tin (người báo, form điền sẵn) · Đang sửa → Ghi kết quả + ⋯ Trả lại hàng đợi · Đang theo dõi → Ghi kết quả · Đề xuất hủy → Duyệt hủy (cửa sổ `DuyetHuy`). **Chưa làm** (thiếu thông tin, `docs/tien-do.md` mục 4): cửa sổ Nhận sửa (giao người theo dõi, Chờ duyệt), Thêm vật tư, Cập nhật nhà thầu, quyền E5, quyền theo bộ phận, dòng phản hồi trên thẻ. Điểm tự chọn: Nhận sửa nhận thẳng (chưa có cửa sổ); Thiếu vật tư / Chờ nhà thầu tạm hiện "Ghi kết quả" cho người nhận sửa và Admin như code cũ; Đang theo dõi tạm cho người nhận sửa và Admin (chưa có quyền E5); ⋯ Trả lại hàng đợi hiện cả ở Thiếu vật tư / Chờ nhà thầu (như code cũ), bấm là trả ngay, không hỏi lại; điện thoại: hàng nút dưới nội dung, nút chính rộng gấp đôi; Duyệt hủy trên điện thoại: Hủy · Từ chối hủy một hàng, Duyệt hủy thiết bị hàng dưới.

> 🔒 **CHỐT nút chính trên thẻ (22/12/2026, phần đủ thông tin):** máy chủ tính quyền cho từng thẻ (`RepairItem.allowed`) · `src/sua_chua/giao_dien/the_phieu.rs`, `src/sua_chua/giao_dien/thao_tac.rs`, commit 4e87ddd, bde7b9d
- **Thiếu vật tư / Chờ nhà thầu:** code chỉ cho người nhận sửa hoặc Admin ghi tiếp (`allowed()` ở `src/sua_chua/logic.rs`); bản vẽ cho cả người báo cập nhật, cần quyền mới. Code chưa có cột "Đã có" cho từng vật tư, chưa có ô phản hồi / ngày hẹn của nhà thầu.
- ✅ **Bỏ bước "Xác nhận thông tin"** (code có `confirm`). "Cần bổ sung" và "Từ chối" chuyển thành lựa chọn trong Kết quả sửa chữa. Xong 22/12/2026 (`d7d6b62`; "Từ chối" = "Không nhận phiếu này", `276ef5c`). Điểm tự chọn: "Cần bổ sung thông tin" đưa phiếu về tab Chờ xử lý (nhãn "Cần bổ sung", bỏ người nhận, chưa ai nhận được) tới khi người báo gửi "Bổ sung thông tin" thì thành Mới; migration `migrations_nhom/phieu_yeu_cau/0003_bo_sung_thong_tin.sql`. Dữ liệu cũ không mất: phiếu "Đã xác nhận" hiện như Mới, phiếu "Cần bổ sung" cũ dùng luôn trạng thái mới, sự kiện Xác nhận / Từ chối cũ vẫn hiện ở dòng thời gian.

> 🔒 **CHỐT bỏ bước Xác nhận (22/12/2026):** bỏ `suachua_confirm`, `suachua_note`; thêm `suachua_supplement` (người báo) · `src/sua_chua/server/repo.rs` (`supplement`, `record_result`), `src/sua_chua/giao_dien/bao_sua.rs`, commit d7d6b62
- ✅ **"Không nhận phiếu này"** và **"Trả lại hàng đợi"** đều đưa phiếu về tab Chờ xử lý; code đang cho "Không thực hiện" đóng phiếu. Xong 22/12/2026 (`276ef5c`). Điểm tự chọn: lý do chỉ lưu ở dòng thời gian; ảnh gửi trước khi lưu kết quả (sau khi trả phiếu, người ghi không còn quyền thêm ảnh).

> 🔒 **CHỐT Không nhận phiếu này (22/12/2026):** phiếu về Chờ xử lý, bỏ người nhận, Lý do \* · `src/sua_chua/server/repo.rs` (`record_result`), commit 276ef5c
- ✅ **Kết quả sửa chữa:** xong 22/12/2026 (`276ef5c`, `1ad828a`). Điểm tự chọn: không có thời hạn theo dõi mặc định (phải bấm nút gợi ý hoặc gõ ngày, không trước hôm nay); việc nền chuyển phiếu hết hạn chạy tối đa 1 lần/giờ cùng việc nền Sheet, người hoàn thành = người theo dõi, ghi chú lúc đặt theo dõi giữ làm cách xử lý; phiếu Đang theo dõi nằm ở tab "Đang chờ" và tính vào số "Đang chờ duyệt", vẫn là phiếu đang xử lý của thiết bị (không báo sửa trùng); nhãn trạng thái WAITING_VENDOR trên thẻ vẫn "Chờ nhà thầu" (bảng nút chính mục 2 dùng tên này; chờ người dùng chốt, `docs/tien-do.md` mục 4); "Dự kiến có vật tư" dùng ô ngày dd/mm/yyyy chung.
  - Thêm trạng thái **"Đang theo dõi"** và **thời hạn theo dõi**. Đã chốt: phiếu Đang theo dõi chỉ bộ phận kỹ thuật thấy, nên hết thời hạn thì **tự chuyển "Hoàn thành"** (như "Hoạt động bình thường"), không báo lại.
  - "Hoạt động bình thường": ảnh kết quả **không bắt buộc** (S7, A4); cách xử lý bắt buộc.
  - Đổi tên "Chờ nhà thầu ngoài" thành "Chờ nhà thầu phản hồi", "Không thực hiện" thành "Không nhận phiếu này". Nhãn trạng thái ở `src/sua_chua/logic.rs` cũng phải đổi theo.
  - **Bỏ lựa chọn "Tiếp tục sửa"** (F9, người dùng chốt). Code đang có (`src/sua_chua/logic.rs`), phải bỏ khi viết code.

> 🔒 **CHỐT Kết quả sửa chữa (22/12/2026):** 7 lựa chọn theo bảng mục 2, Đang theo dõi (MONITORING, `follow_until`, chỉ kỹ thuật thấy, hết hạn tự Hoàn thành), Hoạt động bình thường cần Cách xử lý \*, bỏ Tiếp tục sửa · `src/sua_chua/logic.rs` (`OUTCOMES`), `src/sua_chua/giao_dien/ket_qua.rs`, `migrations_nhom/phieu_yeu_cau/0004_dang_theo_doi.sql`, commit 276ef5c, 1ad828a

### Người dùng chốt 22/12/2026 (trả lời 6 câu hỏi; code xong 22/12/2026, commit `53b4a3b`)

1. Bộ lọc Tháng/Quý + Năm chỉ áp cho tab Đã đóng; các tab khác luôn hiện mọi phiếu đang mở ("đồng ý").
2. Thiếu vật tư / Chờ nhà thầu, nguyên văn: "phải cho người tạo phiếu và cả trưởng bộ phận, bộ phận đó xem được. bộ phận khác thì không xem được trừ bộ phận kỹ thuật". Cách hiểu đã báo lại người dùng: người tạo phiếu, trưởng bộ phận của phiếu (thêm vào người nhận sửa và Admin) được cập nhật; cả bộ phận của phiếu xem được; bộ phận khác không xem được, trừ bộ phận kỹ thuật (và Admin, theo S1).
3. Cửa sổ Thêm vật tư: ô tick "Đã có" từng dòng; nút "Đủ vật tư, chuyển sửa" luôn bấm được ("ok").
4. Phản hồi và ngày hẹn nhà thầu ghi chung vào cột phản hồi kỹ thuật trên Sheet. **Không được thêm cột ở Sheet** ("không được thêm cột ở sheet").
5. Ô chọn bộ phận kỹ thuật ở Cài đặt ứng dụng › MAINTENANCE REQUIRED ("ok").
6. Trang Danh sách thiết bị: người ngoài kỹ thuật thấy "Đang sửa" thay cho "Đang theo dõi"; "tự hiện hoàn thành nếu quá 7 ngày không phát sinh lỗi mới". Cách hiểu đã báo lại: thời hạn theo dõi điền sẵn 7 ngày (vẫn đổi được bằng nút gợi ý / ô ngày đã chốt ở mục 2), hết hạn tự Hoàn thành.
7. Lỗi mới phát sinh trong lúc đang theo dõi, nguyên văn: "thì vẫn tính là lỗi". Cách hiểu đã báo lại: phiếu không được tự Hoàn thành mà quay về "Đang sửa", ghi thêm nội dung lỗi mới, không tạo phiếu thứ hai (một thiết bị chỉ có một phiếu đang mở).

### Đã làm 22/12/2026 theo 7 câu chốt trên (nhánh `sua-chua-chot-7`, commit `53b4a3b`)

1. ✅ **Kỳ Tháng/Quý + Năm** chỉ hiện và chỉ áp ở tab Đã đóng; số trên tab Đã đóng cũng theo kỳ.
2. ✅ **Quyền theo bộ phận** kiểm ở máy chủ cho danh sách, chi tiết, ảnh, cập nhật (`Actor::sees`, `visibility` ở `server/repo.rs`). Cập nhật vật tư / nhà thầu: người tạo, trưởng bộ phận của phiếu, người nhận sửa, Admin.
3. ✅ **Thêm vật tư:** ô "Đã có" từng dòng, nút "Đủ vật tư, chuyển sửa" luôn bấm được (chỉ khóa trong lúc đang gửi).
4. ✅ **Cập nhật nhà thầu:** phản hồi và ngày hẹn ghi chung cột phản hồi kỹ thuật. Không thêm cột Sheet; database thêm cột ở `phieu_yeu_cau/0005`.
5. ✅ **Ô chọn Bộ phận kỹ thuật** ở Cài đặt ứng dụng › MAINTENANCE REQUIRED (`migrations/0036`).
6. ✅ **"Đang sửa" cho người ngoài kỹ thuật** ở trang chi tiết thiết bị và ô tìm thiết bị (bảng Danh sách thiết bị không có cột tình trạng sửa); thời hạn theo dõi điền sẵn 7 ngày.
7. ✅ **Lỗi mới khi đang theo dõi:** phiếu cũ về Đang sửa, ghi thêm nội dung lỗi mới, không tạo phiếu thứ hai. Người báo khác bộ phận chỉ thấy câu "Đã ghi nhận lỗi mới của <mã thiết bị>.", không thấy phiếu.
8. ✅ **Nhận sửa / Giao cho người theo dõi / Chờ duyệt / Duyệt / Trả lại** (Lý do trả lại \*).
9. ✅ **Form Báo sửa chữa (D5):** bỏ ô "Đối tượng cần sửa", còn một ô "Tên hạng mục / Thiết bị" có gợi ý; hạng mục có "Nguồn dữ liệu" và "Đúng tên" (`phieu_yeu_cau/0006`), máy chủ cũng kiểm. Áp dụng cả form Bổ sung thông tin.
10. ✅ **Phần khác của mục 2 trước đây chưa làm:** tiêu đề và bộ lọc cùng dòng, nút "+ Tạo yêu cầu sửa chữa" ở dòng tab, nhãn "Quá hạn" / "Sắp quá hạn", Chi tiết 3 cột (điện thoại 2 cột), "Hình ảnh kết quả" riêng, bỏ "Liên kết ảnh trong Sheet cũ" (dữ liệu giữ nguyên).
11. ✅ **Kiểm tra kết nối** dùng giá trị đang nhập (`read.md` L031).

**Điểm tự chọn (chờ người dùng duyệt):**

- Chưa chọn bộ phận kỹ thuật thì giữ cách cũ (mọi Người quản trị xem và nhận sửa tất cả) kèm dòng nhắc. Không xóa được bộ phận đang chọn là kỹ thuật.
- Người nhận sửa luôn thấy phiếu mình giữ. Tìm thiết bị thì mã phiếu không được xem bị ẩn.
- Thẻ Thiếu vật tư / Chờ nhà thầu: nút chính là Thêm vật tư / Cập nhật nhà thầu (với người được cập nhật).
- Ảnh cập nhật gắn vào dòng thời gian, tối đa 4 ảnh mỗi lần, gửi trong 30 phút, không ghi lên Sheet. Vật tư đã có ghi thêm "(đã có)" trên Sheet.
- Mở lại phiếu do lỗi mới thì giữ nội dung phiếu và người nhận. Trả lại đưa phiếu về Đang sửa. Duyệt chạy ngay, không hỏi lại, không kiểm lại thời hạn.
- Người ngoài kỹ thuật không thấy kết quả "Đang theo dõi" đang chờ duyệt. Ghi chú dòng thời gian tối đa 2000 ký tự.
- Hạng mục có sẵn: Nguồn dữ liệu = Danh sách thiết bị, Đúng tên tắt, để không mất gợi ý. Chưa chọn hạng mục hoặc nguồn để trống thì không gợi ý.
- Tên vẫn bắt buộc dù nhãn không có dấu \*. Mở form từ trang thiết bị thì thiết bị vẫn được gắn dù nguồn trống. Phiếu bổ sung giữ tên cũ nếu không đổi thiết bị.
- Bảng hạng mục: đổi ô nào lưu ngay ô đó. Bảng `repair_areas` và cột `legacy_links` giữ dữ liệu, không hiện nữa.
- "Chưa lưu" so theo ID ở máy chủ: dán link khác dạng của cùng một Sheet thì không tính là thay đổi.

**Câu hỏi cuối đợt (22/12/2026, người dùng: "Lm tiếp task đi. Tôi bảo tự làm cho" → làm theo đề xuất; riêng cột Sheet người dùng chọn 1c):**

1. Người báo lỗi mới thuộc bộ phận khác không xem / gửi ảnh vào phiếu cũ: giữ.
2. ✅ Phiếu Đang theo dõi: người báo và bộ phận họ thấy phiếu với nhãn **"Đang sửa"** (tab Đang sửa, số đếm, trang chủ, trang thiết bị khớp nhau). Máy chủ không gửi thời hạn, ghi chú theo dõi cho họ. Bộ phận khác vẫn không thấy.
3. Lịch sử sửa chữa của thiết bị hiện phiếu đã hoàn thành cho mọi người: giữ.
4. ✅ Quyền "Kết quả: Đang theo dõi" (E5) và cả QT14: xong 22/12/2026. Cài đặt ứng dụng › MAINTENANCE REQUIRED có thêm Chi tiết yêu cầu sửa chữa, Nhận sửa và 7 dòng "Kết quả: …"; quyền cũ được chép sang. Cửa sổ Kết quả sửa chữa chỉ hiện lựa chọn người đó được ghi. Phiếu Đang theo dõi: Người quản trị kỹ thuật có quyền này ghi tiếp được dù không phải người nhận sửa; Người theo dõi chỉ ghi phiếu mình giữ. **Điểm tự chọn (chờ duyệt):** (a) khi chép, 7 dòng Kết quả tick thêm Người theo dõi, vì người được giao phiếu đang ghi được mọi kết quả; (b) Duyệt / Trả lại kết quả và Trả lại hàng đợi đi theo quyền Nhận sửa; (c) tắt Chi tiết thì ẩn nút Chi tiết, các nút xử lý trên thẻ vẫn dùng được.

> 🔒 **CHỐT quyền từng kết quả (22/12/2026, QT14, E5):** `suachua.detail`, `suachua.claim`, `suachua.result_*` · `migrations/0037_tach_quyen_sua_chua.sql`, `src/apps.rs`, `src/sua_chua/logic.rs` (`OUTCOME_FEATURES`), `src/sua_chua/server/repo.rs` (`Actor::limit`), nhánh `sua-chua-tach-quyen`

5. Người được giao bấm được "Trả lại hàng đợi": giữ.
6. ✅ Dòng thời gian của người ngoài kỹ thuật: "Đang theo dõi" đổi thành "Đang sửa", "Hết thời hạn theo dõi…" thành "Hoàn thành", ẩn ghi chú.
7. ✅ Nút Xuất Excel / CSV: xong 22/12/2026. Theo đúng tab và bộ lọc đang xem, chỉ có phiếu người tải được xem; quyền riêng "Xuất file (CSV/Excel)" (E1), phải có cả quyền xem; mỗi lần tải ghi nhật ký. **Điểm tự chọn (chờ duyệt):** (a) quyền mặc định bật cho mọi vai trò như Bảo trì; (b) 17 cột: mã phiếu, ngày báo, mức độ, trạng thái, đối tượng, ID thiết bị, hạng mục, vị trí, mô tả, số lượng, đơn vị, bộ phận, người báo, người sửa, ngày nhận sửa, ngày đóng, phản hồi kỹ thuật; (c) màn hình dưới 1536px đặt nút ở hàng tab để tiêu đề và bộ lọc còn đủ một dòng.

> 🔒 **CHỐT nút Xuất (22/12/2026, theo khung `PhieuSuaChua`, `MPhieuSuaChua` và E1):** `GET /sua-chua/xuat`, quyền `suachua.export` · `src/sua_chua/server/xuat_file.rs`, `src/sua_chua/giao_dien/danh_sach.rs`, nhánh `sua-chua-xuat`

> 🔒 **CHỐT cột Google Sheet (22/12/2026, người dùng chọn 1c):** không thêm cột nào vào Sheet 15 cột. Không có cột MÃ YÊU CẦU thì app nhận dòng theo nội dung; 7 cột MÃ YÊU CẦU, PHÂN LOẠI HẠNG MỤC, ĐỐI TƯỢNG, MÃ THIẾT BỊ, KHU VỰC, VỊ TRÍ CHI TIẾT, TRẠNG THÁI có cũng được, không có thì bỏ qua · `src/sua_chua/sheet_map.rs` (`match_rows`), `src/sua_chua/server/sync.rs`, `migrations_nhom/phieu_yeu_cau/0007`

**Cách nhận dòng (điểm tự chọn, chờ người dùng duyệt):**

- Mỗi phiếu nhớ "dấu" của dòng: thời điểm gửi + bộ phận + người yêu cầu + hạng mục + mô tả. Dấu lưu trong database của app, ghi trước khi ghi Sheet. Đổi thứ tự dòng, đổi hoa/thường vẫn nhận ra.
- Dòng bị sửa tay: nhận theo thời điểm gửi (đến giây), chỉ khi đúng một dòng và một phiếu cùng thời điểm; không chắc thì không đoán.
- **Vẫn có thể trùng khi:** sửa tay cả thời điểm gửi; hoặc sửa nội dung của dòng không có giờ (chỉ có ngày, hoặc để trống Timestamp). Khi đó app coi là dòng mới và tạo phiếu mới. Hai dòng giống hệt nhau từng chữ chỉ tính là một phiếu.
- Nội dung sửa tay trên Sheet không cập nhật vào phiếu; lần sau phiếu đổi thì app ghi đè lại các cột đã nhận (như trước).

> 🔒 **CHỐT 7 câu + form một ô (22/12/2026):** quyền theo bộ phận ở máy chủ, Thêm vật tư, Cập nhật nhà thầu, bộ phận kỹ thuật, giao và duyệt, lỗi mới mở lại phiếu cũ, một ô "Tên hạng mục / Thiết bị", không thêm cột Sheet · `src/sua_chua/server/repo.rs`, `src/sua_chua/giao_dien/`, `migrations/0036_bo_phan_ky_thuat.sql`, `migrations_nhom/phieu_yeu_cau/0005`, `0006`, commit `53b4a3b`

> 🔒 **CHỐT lưu xong ngay (người dùng, 23/12/2026):** mọi form đóng ngay khi yêu cầu đã lưu; ảnh gửi ở phía sau, có thông báo tiến độ, rồi bộ lập lịch đưa lên Drive · `src/components/anh/hang_gui.rs`, `src/sua_chua/server/http.rs`, nhánh `luu-nhanh`

> 🔒 **CHỐT xuất file có đường thoát (người dùng, 23/12/2026), dùng chung mọi trang:** tải file không rời trang; iPhone / iPad có hộp "Lưu / Chia sẻ" và "✕ Đóng" · `public/xem/tai-file.js`, nhánh `luu-nhanh`
