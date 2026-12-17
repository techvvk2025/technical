# Tool hỗ trợ (dự án tương lai — CHƯA VIẾT CODE)

> **Bản vẽ làm bình thường; chưa viết code phần này.** Code chỉ bắt đầu khi mọi phần đang làm tới nay đã chốt xong và người dùng ra lệnh bắt đầu. File này chỉ lưu các ý đã chốt (17/12/2026).

## Quy tắc chung cho mọi tool (chốt 17/12/2026)

Khi người dùng nói "tạo tool", mặc định tool đó có đủ 3 bước, không cần nhắc lại:
1. **Kiểm tra dữ liệu:** mọi nguồn đọc và nơi ghi đều phải kiểm tra đạt trước.
2. **Hiện mẫu sau khi chọn:** chọn xong là hiện ngay bản xem trước kết quả.
3. **Đồng ý mẫu rồi mới làm đồng loạt:** người dùng xác nhận mẫu thì mới thực hiện cho toàn bộ dữ liệu.

## Đã chốt

- **Không có thẻ ở trang chủ.** Tool hỗ trợ chỉ nằm ở menu trái. Chỉ ai được cấp quyền mới thấy.
- **Chỉ có trên máy tính.** Điện thoại không hiện mục Tool hỗ trợ (cả menu lẫn các trang tạo mẫu, danh sách mã, in tem, lịch sử), vì khi làm cần so nhiều nội dung.
- **Tool hỗ trợ chứa nhiều tool.** Mỗi tool là một **mục con trong menu trái** dưới Tool hỗ trợ. Sắp xếp (chốt 17/12/2026):
  - Tool hỗ trợ › **Tạo mã QR code**
    1. **Tạo mã QR code:** tạo / sửa mẫu, tạo form, danh sách mã, in tem, tải ảnh.
    2. **Lịch sử mã đã tạo:** 3 tab Tạo tool / Quét mã / In tem – tải ảnh.
- **Mẫu QR = nguồn mã + các form đích.** Nội dung không cố định; người dùng tự tạo nhiều mẫu khác nhau.
  1. **Chọn nguồn mã ngay trong Tool hỗ trợ** (không qua Quản trị). Loại nguồn: **Database** (database → bảng) hoặc **Google Sheet** (link + khóa, rồi trang tính). Bấm **Kiểm tra nguồn** thì app tự hiện các trường có sẵn; người dùng chọn trường làm mã (VD: ID) và trường tên in trên tem. Mỗi giá trị của trường làm mã thành một mã QR.
  2. **Gắn form đích:** một mẫu gắn được **nhiều form**. Form là form có sẵn trong app (VD: tạo phiếu MR, ghi bảo trì) hoặc form người dùng tự tạo. Quét mã xong hiện danh sách form để chọn; chỉ hiện form người quét có quyền.
- **Bắt buộc kiểm tra trước khi làm đồng loạt.** Mọi dữ liệu trong Tool hỗ trợ phải được kiểm tra trước: nguồn mã (Kiểm tra nguồn) và từng form (đọc được nguồn, ghi được vào nơi lưu). Lưu mẫu chỉ bấm được khi tất cả đã kiểm tra đạt. Sửa nguồn hoặc form thì phải kiểm tra lại.
- **Form tự tạo** gồm 3 loại ô:
  - **Ô hiện dữ liệu:** lấy từ nguồn theo mã vừa quét, chỉ xem (VD: tên thiết bị, vị trí).
  - **Ô nhập:** chữ, số, ngày, chọn danh sách, tick, ảnh.
  - **Bảng lịch sử:** nhiều dòng của một bảng theo mã (VD: các lần sửa chữa).
- **Nơi lưu dữ liệu form tự tạo:** người tạo form chọn **loại nơi lưu: Database hoặc Google Sheet**, rồi chọn một trong hai cách:
  - lưu vào bảng (hoặc trang tính) kết quả riêng của form;
  - ghi vào bảng (hoặc trang tính) có sẵn, ghép từng ô nhập vào một cột.
- **Lưu vào Google Sheet có tần suất ghi:** Mọi lúc (ghi ngay khi gửi) / 15 phút / 1 giờ / 1 ngày.
  - Không chọn Mọi lúc thì dữ liệu gửi trong lúc chờ được **giữ tạm ở database do người tạo form chọn**. Đến giờ thì ghi sang Sheet rồi xóa bản tạm.
  - **Ghi lỗi** (mất quyền, Sheet bị xóa…): giữ nguyên bản tạm, lần sau tự thử lại. Tool hỗ trợ báo lỗi kèm mã tra cứu và nút Thử lại. Form vẫn nhận gửi bình thường.
- **Mục "Tạo mã QR code":**
  - danh sách mã QR theo mẫu, lọc có điều kiện;
  - in tem QR cho nhiều mã (mã QR + mã + tên);
  - tải ảnh QR của từng mã.
- **Quét mã QR** (trên điện thoại) mở danh sách form của mẫu, theo mã vừa quét.
- **Đăng nhập chọn theo từng form:**
  - **Form hệ thống (có sẵn):** luôn bắt buộc đăng nhập, khóa, không đổi được.
  - **Form tự tạo:** người tạo **bắt buộc phải chọn** Bắt buộc / Không cần, không có giá trị sẵn. Chưa chọn thì ô báo đỏ "Chưa chọn đăng nhập" và Lưu mẫu không bấm được.
  - **Chọn Không cần:** hiện hộp cảnh báo (ai có mã cũng xem và gửi được form, kể cả người ngoài). Phải tick "Tôi hiểu" mới bấm được Xác nhận; bấm Hủy thì ô quay về "— Chọn —".
  - **Quét khi chưa đăng nhập:** chỉ thấy form Không cần, kèm nút "Đăng nhập để thấy thêm". Đăng nhập xong vào thẳng danh sách form của mã.
- **Lưu lịch sử,** không đưa số ra trang chủ:
  - lịch sử quét: ai quét, lúc nào, mã nào, mẫu nào;
  - lịch sử tạo / sửa / xóa mẫu và form (lịch sử tạo tool):
    - **mỗi lần Lưu mẫu / Lưu form ghi 1 bản** (bản 1, bản 2…) gồm toàn bộ cài đặt lúc đó;
    - bấm vào một bản để **xem chi tiết cài đặt**, so được chỗ khác nhau giữa 2 bản;
    - **Tạo bản sao:** mở Tạo mẫu / Tạo form đã điền sẵn cài đặt của bản đó, tên thêm "(bản sao)", lưu thành mẫu / form mới; bản cũ giữ nguyên;
    - **Khôi phục:** đưa mẫu / form về đúng cài đặt của bản đó rồi sửa tiếp. Lần khôi phục cũng được ghi thành một bản mới;
    - **mẫu / form đã xóa vẫn còn trong lịch sử:** xem, Tạo bản sao hay Khôi phục đều được;
    - dùng lại xong vẫn phải theo quy tắc chung: kiểm tra lại, xem mẫu và đồng ý rồi mới lưu;
  - lịch sử in tem, tải ảnh QR.

## Yêu cầu code cho phần tạo mã QR (chốt 17/12/2026)

Khi viết code tạo mã QR phải đạt đủ 3 yếu tố:
1. **Không quảng cáo.**
2. **Độ tin cậy cao.**
3. **Tốc độ phản hồi nhanh.**

Hướng làm (đã duyệt 17/12/2026, chưa viết code):
- **Tạo mã ngay trong app (server Rust)**, không gọi dịch vụ tạo QR bên ngoài. [Suy luận] Dịch vụ ngoài có thể chèn quảng cáo hoặc logo, giới hạn lượt, chậm, hay ngừng chạy; tạo trong app thì không phụ thuộc mạng ngoài.
- **Ảnh QR dạng SVG** (in tem nét ở mọi cỡ), có thêm PNG khi tải ảnh.
- **Mức sửa lỗi** của mã đủ cao để tem bị bẩn, trầy vẫn quét được; mã chỉ chứa đường dẫn ngắn tới app kèm mã, không chứa dữ liệu thiết bị.
- **Kiểm tra trước khi in đồng loạt** theo quy tắc chung: tạo xong, app tự đọc lại từng mã để so với giá trị gốc.
- Chưa chọn thư viện cụ thể. Khi viết code, người viết đưa ra thư viện và lý do để duyệt. Hiện `Cargo.toml` chưa có thư viện QR nào.

## Khung đã vẽ (đã chốt 17/12/2026)

- `ToolHoTro_TaoMau`: tạo mẫu, nguồn Google Sheet.
- `ToolHoTro_TaoMau_Database`: tạo mẫu, nguồn Database.
- `ToolHoTro_TaoMau_ChuaChonDangNhap`: form tự tạo chưa chọn đăng nhập, Lưu mẫu bị khóa.
- `ToolHoTro_TaoMau_CanhBaoDangNhap`: hộp cảnh báo khi chọn Không cần đăng nhập.
- `ToolHoTro_TaoForm`: tạo form tự tạo, lưu Google Sheet (tần suất ghi, giữ tạm).
- `ToolHoTro_TaoForm_Database`: tạo form tự tạo, lưu Database (ghi ngay).
- `ToolHoTro_LichSu`: Lịch sử mã đã tạo, tab Tạo tool (các bản, xem chi tiết, so 2 bản, Tạo bản sao / Khôi phục).
- `ToolHoTro_LichSu_QuetMa`: Lịch sử mã đã tạo, tab Quét mã.
- `ToolHoTro_LichSu_InTai`: Lịch sử mã đã tạo, tab In tem / tải ảnh (kết quả đọc lại từng mã).
- `Nav`: thêm mục **TOOL HỖ TRỢ** (trước Quản trị) với 2 mục con: Tạo mã QR code, Lịch sử mã đã tạo. Các khung Tool hỗ trợ dùng mục này.
- `ToolHoTro_MauQR`: trang Tạo mã QR code: danh sách mẫu QR và form tự tạo, nút + Tạo mẫu, trạng thái ghi dữ liệu của form.
- `ToolHoTro_MauQR_LoiGhi`: form ghi Sheet bị lỗi: báo lỗi, mã tra cứu, dữ liệu giữ tạm, Thử lại.
- `ToolHoTro_MaQR`: danh sách mã của một mẫu: lọc có điều kiện, tick chọn, tải PNG / SVG từng mã, In tem / Tải ảnh nhiều mã.
- `ToolHoTro_InTem`: in tem: cài đặt tem, kiểm tra đọc lại, xem trước trang in, đồng ý mẫu rồi mới In.
  - **Xuất ra** (chọn 1): In / Tải trang tem (PDF) / Tải ảnh từng mã (ZIP: PNG + SVG).
  - **Số tem mỗi trang** do người dùng tự nhập: số cột × số hàng (bản vẽ: 3 × 5 = 15 tem). Cùng hàng với Cỡ tem, Khổ giấy.
  - Chọn Tải trang tem → nút cuối thành "Tải PDF". Chọn Tải ảnh từng mã → ẩn cỡ tem, khổ giấy, số tem mỗi trang; nút thành "Tải N ảnh".
  - Kiểm tra đọc lại và đồng ý mẫu vẫn bắt buộc với cả 3 cách xuất.


Điện thoại (quét mã, không có thanh ứng dụng dưới cùng):
- `MQuetQR_ChonForm`: quét xong, đã đăng nhập: danh sách form theo quyền.
- `MQuetQR_ChonForm_ChuaDangNhap`: chưa đăng nhập: chỉ form Không cần, nút Đăng nhập để thấy thêm.
- `MQuetQR_DangNhap`: đăng nhập, xong vào thẳng danh sách form của mã.
- `MQuetQR_Form`: điền form tự tạo (ô hiện dữ liệu, ô nhập, bảng lịch sử).
- `MQuetQR_DaGui`: đã gửi, cho biết lúc ghi vào Sheet.
