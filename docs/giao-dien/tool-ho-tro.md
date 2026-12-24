# Tool hỗ trợ (Dữ liệu chung, Chuyển đổi dữ liệu: có code; Tạo mã QR code: có code đợt 1, nhánh `tool-qr`, chờ duyệt)

> Các ý dưới đây chốt ngày 17/12/2026. Code đợt 1 của Tạo mã QR code viết ngày 24/12/2026 sau khi người dùng yêu cầu chạy các task còn lại; xem mục "Tạo mã QR code: code đợt 1".

## Quy tắc chung cho mọi tool (chốt 17/12/2026)

Khi người dùng nói "tạo tool", mặc định tool đó có đủ 3 bước, không cần nhắc lại:
1. **Kiểm tra dữ liệu:** mọi nguồn đọc và nơi ghi đều phải kiểm tra đạt trước.
2. **Hiện mẫu sau khi chọn:** chọn xong là hiện ngay bản xem trước kết quả.
3. **Đồng ý mẫu rồi mới làm đồng loạt:** người dùng xác nhận mẫu thì mới thực hiện cho toàn bộ dữ liệu.

## Đã chốt

- **Không có thẻ ở trang chủ.** Tool hỗ trợ chỉ nằm ở menu trái. Chỉ ai được cấp quyền mới thấy.
- **Chỉ có trên máy tính.** Điện thoại không hiện mục Tool hỗ trợ (cả menu lẫn các trang tạo mẫu, danh sách mã, in tem, lịch sử), vì khi làm cần so nhiều nội dung.
- **Tool hỗ trợ chứa nhiều tool.** Mỗi tool là một **mục con trong menu trái** dưới Tool hỗ trợ. Sắp xếp (chốt 17/12/2026):
  - Tool hỗ trợ › **Chuyển đổi dữ liệu** (xem mục cùng tên ở cuối file; thay cho "Dữ liệu chung", 23/12/2026)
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

## Đổi ID thiết bị (mục 4)

> 🔒 **CHỐT (24/12/2026, người dùng: "Chọn a hết"):**
> 1. **1a:** ID mẫu đủ 4 phần: bộ phận, nhóm, tên, 5 số. Ví dụ `KT-DI-MPD-00001`.
> 2. **2a:** App nhớ ID cũ: tem QR cũ quét được, dòng Sheet còn ID cũ vẫn về đúng thiết bị. Ghi ID mới lên Sheet là bước riêng, Admin duyệt.
> 3. **3a:** Hai ID cũ về cùng một ID mới thì chặn, báo dòng để sửa.

- **Trang** Tool hỗ trợ › Đổi ID thiết bị (`/tool/doi-ma`), chỉ trên máy tính. Gợi ý ID → sửa ngay trên bảng, hoặc xuất Excel ra sửa rồi đưa lại vào (Excel, Google Sheet; cột "ID cũ", "ID mới", "Tên mới"; ô trống = giữ nguyên) → Xem trước → Đồng ý → đổi một lượt. Lịch sử có Trả lại như cũ.
- **Đổi ở đâu:** danh sách thiết bị, lịch sử bảo trì, lịch sử sửa chữa, ảnh, mã QR, dòng đang chờ ghi Sheet. Phiếu Sửa chữa đọc danh sách thiết bị nên theo ID mới; Sheet của Sửa chữa thì app không ghi, còn ID cũ.
- **Quyền:** `tool.doi_ma` soạn bảng (Biên tập trở lên, lúc đầu chỉ Admin có); bấm đổi, Làm tiếp, Trả lại chỉ Admin.
- **Điểm tự chọn (Claude), chờ người dùng duyệt:**
  1. Tên có số thứ tự ("Bơm số 1", "Bơm 2") thì bỏ phần số khi lấy chữ. Nhóm trống chữ lấy `CH`, tên trống chữ lấy `TB`.
  2. Số thứ tự cấp theo thứ tự ID cũ; thiết bị đã đúng mẫu thì giữ nguyên, từng có ID đúng mẫu thì lấy lại ID đó.
  3. Hai loại khác tên ra cùng chữ thì nhắc ở "Cần xem", không chặn.
  4. ID cũ, ID của thiết bị đã ẩn, ID chỉ còn trong lịch sử không cấp cho thiết bị khác.
  5. Sheet còn tên cũ của thiết bị đã đổi tên bằng tool thì đồng bộ giữ tên của app.
  6. Mỗi người một bảng đang soạn, tự lưu từng ô.
  7. Máy chủ dừng giữa lúc đổi thì đồng bộ, ghi Sheet tạm ngừng tới khi Admin bấm Làm tiếp.
  8. Trả lại: thiết bị đã đổi tiếp sau lần đó giữ nguyên, app báo ra.

## Yêu cầu code cho phần tạo mã QR (chốt 17/12/2026)

Khi viết code tạo mã QR phải đạt đủ 3 yếu tố:
1. **Không quảng cáo.**
2. **Độ tin cậy cao.**
3. **Tốc độ phản hồi nhanh.**

Hướng làm (đã duyệt 17/12/2026, đã viết code trên nhánh `tool-qr`):
- **Tạo mã ngay trong app (server Rust)**, không gọi dịch vụ tạo QR bên ngoài. [Suy luận] Dịch vụ ngoài có thể chèn quảng cáo hoặc logo, giới hạn lượt, chậm, hay ngừng chạy; tạo trong app thì không phụ thuộc mạng ngoài.
- **Ảnh QR dạng SVG** (in tem nét ở mọi cỡ), có thêm PNG khi tải ảnh.
- **Mức sửa lỗi** của mã đủ cao để tem bị bẩn, trầy vẫn quét được; mã chỉ chứa đường dẫn ngắn tới app kèm mã, không chứa dữ liệu thiết bị.
- **Kiểm tra trước khi in đồng loạt** theo quy tắc chung: tạo xong, app tự đọc lại từng mã để so với giá trị gốc.
- Khi viết code, người viết đưa ra thư viện và lý do để duyệt: xem điểm tự chọn 1 ở mục dưới.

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

## Tạo mã QR code: code đợt 1 (24/12/2026, nhánh `tool-qr`, chờ người dùng xem ảnh và duyệt)

**Đã có:** danh sách mẫu, tạo / sửa / xóa mẫu (nguồn Database hoặc Google Sheet, 2 form có sẵn), danh sách mã có lọc, in tem, tải PDF, tải ảnh, lịch sử 3 tab (so 2 bản, Tạo bản sao, Khôi phục), quét mã trên điện thoại.

**Chưa làm, còn theo bản vẽ:**
- Form tự tạo (`ToolHoTro_TaoForm`, `ToolHoTro_TaoForm_Database`, `MQuetQR_Form`, `MQuetQR_DaGui`), kèm nơi lưu, tần suất ghi, giữ tạm, báo lỗi ghi (`ToolHoTro_MauQR_LoiGhi`).
- Chọn Bắt buộc / Không cần đăng nhập, hộp cảnh báo, nút "Đăng nhập để thấy thêm": chỉ dùng cho form tự tạo. Hiện chỉ có form hệ thống nên quét khi chưa đăng nhập thì vào thẳng trang đăng nhập, xong quay lại đúng mã.

**Điểm tự chọn, chờ người dùng duyệt:**
1. **Thư viện** (Rust, chạy trong app, không gọi dịch vụ ngoài): `qrcode` tạo mã; `rqrr` đọc lại (khác thư viện tạo, để lỗi bên này không che lỗi bên kia); `png`, `zip`, `flate2` tạo file; `ttf-parser` vẽ chữ Việt bằng nét từ font Be Vietnam Pro (giấy phép OFL).
2. **Mã chứa** `https://<địa chỉ app>/q/<mã mẫu 6 ký tự>?m=<mã>`. Địa chỉ lấy theo trang đang mở. **Đổi tên miền của app thì tem đã in không quét được nữa.** Mở app bằng địa chỉ nội bộ thì màn hình in có cảnh báo.
3. Mức sửa lỗi Q (theo chuẩn QR, khôi phục được khoảng 25%). Mã dài tối đa 100 ký tự.
4. **Đọc lại** ở độ nét máy in 203 dpi, đúng cỡ tem. Có một mã không đọc lại được thì khóa nút xuất. Ô nhỏ hơn 0,4 mm thì chỉ cảnh báo. Mỗi lần in / tải tối đa 1.000 mã.
5. Tem mặc định 60 × 50 mm, A4 đứng, 3 × 5. Giấy A4, A5, đứng hoặc ngang. Mã in đủ; tên tối đa 2 dòng (tem ngang 3 dòng). Có viền mờ để cắt.
6. Ảnh tải từng mã chỉ có mã QR, không có chữ.
7. Một mã có nhiều tên khác nhau thì không cho lưu mẫu. Dòng trùng hẳn thì gộp. Dòng không có mã thì bỏ qua và báo số dòng.
8. Danh sách mã là bản chụp lúc lưu mẫu; nguồn đổi thì bấm **Đọc lại nguồn**. App tự chọn tối đa 3 cột làm bộ lọc (cột có 2–50 giá trị khác nhau).
9. Hai quyền: `tool.qr` (xem, in, tải, lịch sử) và `tool.qr_sua` (tạo, sửa, xóa mẫu). Ban đầu chỉ Admin có. Ai có `tool.qr` đều xem được mã, tên trong mẫu và toàn bộ lịch sử.
10. Form có sẵn: **Báo sửa chữa**, **Ghi bảo trì**. Khi lưu, ít nhất một mã phải có trong Danh sách thiết bị; màn hình kiểm tra ghi "x trên y mã".
11. Một người quét lại cùng một mã trong 1 phút tính là một lần.
12. Xóa mẫu thì tem đã in báo "đã bị xóa" khi quét, tới khi khôi phục mẫu.
13. Bảng danh sách mã và lịch sử thu gọn khi mở; tự mở khi lọc hoặc tick chọn.

**Câu hỏi còn lại:**
1. Mã có nhiều tên khác nhau: giữ cách không cho lưu (đề xuất), hay cho lưu và lấy tên ở dòng đầu?
2. App đã có tên miền dùng lâu dài chưa? Nên có trước khi in tem hàng loạt (điểm 2).
3. Làm tiếp Form tự tạo ngay, hay dùng thử đợt 1 trước (đề xuất)?

## Dữ liệu chung

> 🔒 **CHỐT chuyển vào Tool hỗ trợ (23/12/2026):** "sẽ tạo 1 thẻ mới mang tên là Tool hỗ trợ. Thẻ này đặt trong đó. Bởi vì khi kiểm tra xong thì cần đồng bộ lại 1 lần, và không phải lúc nào cũng dùng đến"; chọn đề xuất 1a, 2a, 3a · `src/tool/`, nhánh `dlc-dot2`

- **1a:** So sánh nguồn, Lịch sử, Xử lý mã trùng, Khôi phục nằm ở Tool hỗ trợ. Khai báo nguồn, cột, khóa Google, Xem mục vẫn ở Cài đặt › Nguồn dữ liệu › Dữ liệu chung.
- **2a:** không có thẻ ở Trang chủ, chỉ ở menu trái, chỉ trên máy tính, ai được cấp quyền mới thấy.
- **3a:** so sánh, thấy sai thì sửa trên Google Sheet rồi bấm **Đồng bộ lại** ngay trong Tool. Nguồn mới của Dữ liệu chung mặc định "Chỉ khi bấm" (không tự đồng bộ).
- **Quyền** (Cài đặt › Cài đặt ứng dụng › Tool hỗ trợ): "Dữ liệu chung" (xem, xuất file; cấp được tới Người theo dõi) và "Đồng bộ lại nguồn" (cấp được tới Người quản trị). Ban đầu chỉ Admin.
- **Mã trùng, Khôi phục (24/12/2026, nhánh `dlc-hoan-thanh`):** Mã trùng là mục thứ ba trong trang (bản vẽ là cửa sổ, đặt thẳng vào trang); "Khôi phục bản này", "Trả về trước lần này" ở Lịch sử. Quyền "Sửa dữ liệu chung", ban đầu chỉ Admin. Các điểm tự chọn: `quan-tri.md`, ô Dữ liệu chung.
- **Điểm tự chọn (chờ duyệt):** nguồn đã tạo trước đó giữ nguyên lịch tự đồng bộ đang đặt; "Đồng bộ lại" xem trước số Thêm / Cập nhật / Ngừng / Không đổi / Lỗi rồi mới lưu; máy tính bảng dọc (từ 768 px) vẫn dùng được.

## Chuyển đổi dữ liệu (ĐÃ CHỐT bản vẽ 4 bước 23/12/2026, đã viết code, người dùng đồng ý merge 23/12/2026)

> Người dùng (23/12/2026): "định nghĩa tool là phải sử dụng được nhiều nguồn, có cho phép ghép vào nguồn hay không, phải đọc được nội dung của nguồn. ví dụ cột tên gì ở bảng chính, cột ở bảng phụ tên gì. đây là điều kiện đầu tiên. tên thẻ là dữ liệu chung chưa đúng. đổi thành chuyển đổi dữ liệu … đây là lên ý tưởng cho phần này"

**Người dùng đã nói rõ**
- Tên: **Chuyển đổi dữ liệu** (thay cho "Dữ liệu chung" ở menu Tool hỗ trợ).
- Điều kiện đầu tiên của tool: (1) dùng được nhiều nguồn; (2) chọn có cho ghép vào nguồn hay không; (3) đọc được nội dung nguồn, hiện tên cột của bảng chính và bảng phụ.
- 6 cặp nguồn: Excel–Excel · Excel–Database · Excel–Google Sheet · Database–Database · Database–Google Sheet · Google Sheet–Google Sheet.

**Đề xuất của người làm (chờ duyệt)**
1. Chọn nguồn: Bảng chính, Bảng phụ; mỗi bên Excel / Database / Google Sheet; bấm Kiểm tra nguồn, hiện tên cột, kiểu, vài dòng mẫu.
2. (THAY bằng "Bước 3: so sánh" bên dưới, 23/12/2026) Ghép cột: cột bảng chính ↔ cột bảng phụ, app gợi ý cột tên giống; chọn cột khóa để biết hai dòng là một.
3. Chọn cách ghép: chỉ so sánh / cho ghép vào bảng chính.
4. Xem mẫu: thêm, sửa, giống nhau, lỗi.
5. Đồng ý mẫu rồi mới chạy; lưu bản cũ; có lịch sử.

**Ràng buộc đã có:** không thêm cột ở Google Sheet; ghi Google Sheet cần quyền Người chỉnh sửa; chỉ trên máy tính; Admin cấp quyền.

**Phần đã viết ở nhánh `dlc-dot2` (So sánh nguồn, Lịch sử của Dữ liệu chung):** chưa merge, chờ quyết định.

### Bước 3: so sánh (ĐỀ XUẤT, chờ chốt)

> Người dùng (23/12/2026): "bước 3 là bước quan trọng. không thể kiểm tra sơ sài như vậy. nếu không có id thì kiểm tra như thế nào. cơ chế nào để xác định giống nhau, khác nhau, gần giống để điền. việc so sánh là để tìm ra điểm giống nhau. chứ không phải dựa sẵn trên nội dung đang có."

1. **Đưa giá trị về cùng dạng để so** (không sửa nguồn): chữ hoa/thường, dấu, khoảng trắng, dạng số, dạng ngày, bảng chữ viết tắt (ĐHKK = điều hòa).
2. **Tìm cột khớp bằng giá trị bên trong**, không dựa tên cột: tỷ lệ giá trị trùng + tỷ lệ từ trùng. Chỉ tự nhận khi hơn hẳn cột đứng nhì; không rõ thì hỏi.
3. **Không có ID: chấm điểm cả dòng.** Mỗi cột chấm 0–100% giống; cột càng nhiều giá trị khác nhau (model, tên có số) càng nặng, cột ít giá trị (tầng, tình trạng) càng nhẹ.
4. **Luật chặn, điểm cao mấy cũng không được xếp Giống:** khác số/mã (số 9 với số 40, KV54 với KV190); một bên thiếu ô ở cột phân biệt; có dòng khác điểm gần bằng (nhiều dòng y hệt nhau); hai dòng phụ cùng nhận một dòng chính.
5. **Ba nhóm:** Giống (từ 90%, không vướng luật chặn) / Gần giống (60–90% hoặc vướng luật chặn, ghi rõ lý do, chờ duyệt) / Khác (dưới 60%).

**Đo bằng bản thử (Python, dữ liệu giả có đáp án, 5 bộ mỗi loại):** bộ thường 1.650 dòng: Giống 709 đúng cả, Gần giống 541 (291 đúng là một, 250 không phải), Khác 400 đúng cả. Bộ khó (không cột ngày, thiếu model nhiều, có dòng y hệt) 1.700 dòng: Giống 248 đúng cả, Gần giống 1.116 (741 đúng dòng, 9 đúng thiết bị nhưng chỉ nhầm dòng, 366 không có thật), Khác 336 (sót 2). Khi CHƯA có luật "thiếu ô phân biệt": 34 dòng xếp Giống sai, nâng ngưỡng 90% lên 95% không giảm. Chưa thử với dữ liệu thật.

> 🔒 **CHỐT bảng chính (23/12/2026):** "không file nào chính. cái này là tự chọn. người dùng muốn cái nào chính thì nó chính thôi" · chưa có code

- Bảng chính do người dùng chọn mỗi lần chạy; app không đoán và không định sẵn. Đổi bảng chính thì kết quả tính lại.

**Bổ sung vào bước 3 sau khi xem một danh sách thiết bị thật (1.084 dòng; đề xuất, chờ chốt):**
- ID chỉ là một dấu hiệu: 29 ID lặp ở 90 dòng, 26 ID trong đó trỏ tới các tên khác nhau. Kiểm ID có lặp không trước khi dùng; cùng ID khác tên thì xếp Gần giống.
- 231 dòng (21%) trùng hệt nhau ở nhóm, loại, mã thiết bị, tên, vị trí, model. Các dòng y hệt thì so theo số lượng ("lệch 2 cái"), không đoán từng cái.

**Thử trên 4 Google Sheet thật (23/12/2026, bản thử Python, giấu ID rồi dùng ID chấm):**
- Hai cặp trang có ID chung (319 và 226 dòng): Giống 476, đúng cả; Gần giống 40 (34 đúng, 6 không phải); Khác 29, đúng cả. Hai cặp này nhiều khả năng cùng một nguồn nên dễ hơn thực tế.
- Phiếu kiểm kê (tiêu đề ở dòng 4, tên cột khác) so với danh mục tài sản: tự tìm đúng 3 cột; 165 Giống, 25 Gần giống, 7 Khác trên 197 dòng.
- **Luật thêm (đề xuất):** (1) tự tìm dòng tiêu đề, bỏ cột trống, cột lỗi công thức, link ảnh, email. (2) Cột số lượng không dùng để nhận dạng, chỉ báo lệch. (3) Các cột khớp được phải nhận ra riêng ít nhất 30% số dòng, không đủ thì dừng và để người dùng tự chỉ cột. (4) Ô trống cả hai bên thì bỏ qua, chỉ một bên trống mới nghi ngờ.
- **Còn yếu:** luật 4 làm bộ dữ liệu giả khó có 5 dòng Giống sai trên 328 (thiếu model ở cả hai bên). Danh sách đặt tên khác kiểu thì phải tự chỉ cột và phần lớn rơi vào Khác.

> 🔒 **CHỐT khi soi kết quả thử (23/12/2026):** hai dòng trùng hẳn tên nhưng khác mã quy cách là "2 máy khác nhau" · chưa có code

- Trùng tên thì ít nhất là Gần giống, chờ người duyệt; khác mã thì không bao giờ tự xếp Giống.
- Dòng chỉ có ở bảng phụ vẫn gợi ý món gần nhất: người dùng xác nhận có cặp cùng món mà app xếp Khác (tên gọi khác nhau, không có mã chung).
- Người dùng báo không sửa được file Excel kết quả: phải duyệt ngay trên màn hình.
- **Bản vẽ 4 bước đã gửi, chờ duyệt:** Chọn nguồn · Khớp cột · So sánh (nút Cùng món / Khác món / Chọn món khác) · Điền và chạy (chọn cách điền từng cột, tick dòng thêm mới, xem mẫu, đồng ý). Dòng chưa duyệt thì không điền.

> 🔒 **CHỐT bản vẽ 4 bước, cách điền, ghi Database (23/12/2026):** "ok. 3 a" · đang viết code, nhánh `dlc-dot2`

- Bốn bước như bản vẽ. Cách điền chọn cho từng cột; dòng chỉ có ở bảng phụ thì tick từng dòng muốn thêm.
- Database (3a): chỉ ghi được vào bảng Admin cho phép; bảng tài khoản không đọc, không ghi.

> 🔒 **CHỐT thêm (23/12/2026):** "bảng dữ liệu trên database tự sinh ra cho đúng với cột đúng không. thêm nữa vì đây là tool hỗ trợ nên phải thêm ghi chú rõ ràng để người dùng biết mà thực hiện. thêm 1 việc nữa. nếu người dùng muốn điều chỉnh nội dung cho phù hợp thì các bản phụ có điều chỉnh theo hay không. người dùng có quyền chọn có hoặc không"

- **Bảng tự sinh:** đưa một nguồn vào Database thì app tạo bảng có đúng các cột của nguồn đó.
- **Ghi chú:** mỗi bước có ghi chú việc cần làm (ngoại lệ của quy tắc "không chữ giải thích", chỉ cho tool này).
- **Sửa nội dung:** người dùng sửa được giá trị; công tắc **"Điều chỉnh bảng phụ theo": Có / Không**.

**Điểm tự chọn (chờ duyệt):** bảng tự sinh lưu tách khỏi bảng của app, không đụng cấu trúc bảng đang có; công tắc bảng phụ chọn riêng từng bảng, mặc định Không; bảng phụ chỉ sửa ô ở cột đã khớp, không thêm cột, không thêm hay xóa dòng; bảng phụ là file Excel thì xuất file mới, không sửa được file trên máy người dùng.

> 🔒 **CHỐT Lịch sử (23/12/2026):** "Thiếu lịch sử. Để người dùng biết đã làm gì" · bản vẽ đã gửi, chưa có code

- Mỗi lần bấm chạy là một dòng: lúc, người làm, việc, bảng, số dòng thêm, số ô sửa ở bảng chính và bảng phụ, kết quả. Mở ra thấy từng ô trước / sau và do đâu (sửa tay, lấy từ bảng phụ, sửa theo bảng chính), các dòng đã duyệt Cùng món / Khác món, cách đã chọn.
- **Điểm tự chọn (chờ duyệt):** nút "Trả lại như cũ" cho từng lần, ô đã có người sửa sau đó thì giữ nguyên và báo ra; lịch sử không xóa được; "Tải file của lần này".

> 🔒 **CHỐT trả lại như cũ, quyền xem lịch sử (23/12/2026):** "ok, có nút trả lại như cũ, admin xem hết lịch sử" · `src/server/chuyen_doi/chay.rs`, `lich_su.rs`, nhánh `dlc-dot2`

- Nút "Trả lại như cũ" ở từng lần chạy. Ô đã có người sửa sau đó thì giữ nguyên và báo ra. Admin thấy mọi lần, người khác chỉ thấy lần của mình.

> **Người dùng yêu cầu thêm (23/12/2026), đã có code, người dùng xem ảnh và đồng ý merge:**

- "phải có key json, vậy có hướng dẫn người dùng lấy key và add key như thế nào chưa" · "Add cả tài khoản cần để truy cập": ô thêm Google Sheet hiện email của khóa kèm nút chép, quyền cần cấp, 7 bước lấy khóa và thêm vào app · `huong_dan.rs`
- "Cần thêm mô tả cho tool này": khung "Tool này để làm gì" ở bước 1.
- "Đừng ghi bản chính hay phụ nữa mà ghi rõ là bảng cần điền kết quả và bảng dữ liệu": đổi trên mọi màn hình, thông báo, lịch sử. Các đoạn cũ trong file này còn chữ "bảng chính", "bảng phụ" là hai bảng đó.
- "ghi là ghi nội dung chọn hay toàn bộ nội dung, ví dụ bảng 1 có số lượng, bảng 2 có ngày bảo trì": chỉ ghi các cột đã ghép. Cột chỉ có ở bảng dữ liệu: ghi ra bảng mới hoặc file mới thì tích "Lấy thêm cột"; ghi vào Google Sheet thì không thêm cột.
- "Nếu bảng chính là excel thì sao": file gốc giữ nguyên, kết quả là file Excel mới, tích lấy thêm cột được.

**Điểm tự chọn (chờ duyệt):**
- Giới hạn: 6 nguồn, mỗi nguồn 20.000 dòng, 100 cột, 400.000 ô; file Excel 10 MB; 2.000 ô sửa tay một lần.
- Bảng của app (Danh sách thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa năm nay, Dữ liệu chung) chỉ đọc, ai có quyền xem bảng đó mới chọn được.
- Bảng tự sinh do Admin tạo thì ghi được ngay; người khác tạo thì chờ Admin bật "Cho phép ghi".
- Hai quyền ở Quản trị: dùng tool (đọc, so sánh, xuất file) và ghi vào bảng; ban đầu chỉ Admin có. Người có quyền dùng tool đọc được mọi Sheet đã chia sẻ cho email của khóa "Dữ liệu chung".
- Ô có công thức không ghi đè. Số chưa rõ như "1.234" không ghi, báo để sửa tay. Dòng mới thêm sau dòng cuối có nội dung, cột công thức thì chép công thức dòng trên.
- Trước khi ghi đọc lại nơi ghi, ghi xong đọc lại để kiểm. Mỗi lúc chỉ một lần ghi.
- File kết quả chỉ có nội dung, không giữ màu, công thức, gộp ô, các tab khác. Tải lại file được trong 90 ngày; nhật ký từng ô giữ mãi.
- Chạy xong thì bản nháp mới trống; mẫu khớp cột đã lưu dùng lại được. Lần "Tạo bảng mới" không có nút trả lại cho bảng mới tạo.
- Trang Dữ liệu chung cũ (So sánh nguồn, Lịch sử) không còn trên menu, vẫn mở được bằng đường dẫn.

**Đã có code (23/12/2026):** phần lõi so sánh `src/server/chuyen_doi/{chu,cot,dong}.rs`, 18 bài kiểm. Chạy trên dữ liệu thật: 476 dòng Giống đúng cả, Khác đúng cả, Gần giống 34 đúng và 7 không có thật (luật trùng tên đưa thêm 1 dòng vào chờ duyệt). 12.000 dòng so 12.000 dòng dưới 1 giây (máy thử, bản tối ưu). Phần còn lại (đọc nguồn, bản nháp, ghi, lịch sử, giao diện) đã có code và merge cùng ngày.

