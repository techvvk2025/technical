# Giao diện màn hình chức năng Lịch tiệc (đã chốt)

Tài liệu này ghi lại giao diện các màn hình chức năng của ứng dụng Lịch tiệc đã chốt trên bản vẽ (canvas).
**Giao diện đã chốt.** Code đã có các trang Lịch tháng, Lịch tuần, Chi tiết tiệc, Xem BEO / layout, Mô phỏng sân khấu (cũ, trước bản vẽ; TASK-153 chỉ tách file) và nền sáng chung (TASK-116). Phần theo bản vẽ mới (Tổng quan, Check thiết bị, sửa từng trang ở mục 4) chưa làm. Khi viết code cho phần nào phải hỏi kỹ phần đó, và mỗi phần code phải được duyệt trước.

- Bản vẽ gốc nằm ở `docs/giao-dien/ban-mau/` (các file `.dc.html`, cần trình xem canvas mới hiển thị đúng).
- Quy tắc chung giống `bao-tri.md` mục 1:
  - bỏ chữ giải thích;
  - nút và ô lọc nằm cùng hàng tiêu đề;
  - ngày dạng dd/mm/yyyy;
  - quy tắc điện thoại.
- Code hiện tại: `src/event_visual/party.rs` (Lịch tháng, Lịch tuần, Khớp BEO) và `src/event_visual/app.rs` (Chi tiết tiệc, Xem BEO/layout, Mô phỏng sân khấu).

## 1. Chung

- **Màu sắc:** Lịch tiệc dùng chung giao diện sáng với các ứng dụng khác. Giao diện tối trong code đã tắt; còn phải bỏ: file CSS riêng (`public/event-visual.css`), font Chakra Petch (I5: dùng **font chung Be Vietnam Pro** như mọi ứng dụng), chữ in hoa và hiệu ứng chữ "glitch" ở tiêu đề (vẫn còn trong code).
- **Chữ:** đổi chữ in hoa ở nút và tiêu đề thành chữ thường (ví dụ "XEM PHIẾU BEO ›" → "Xem phiếu BEO ›").
- **Màu buổi:** sáng màu vàng, chiều màu tím (viền trái thẻ, vạch trong ô lịch).
- **Màu sảnh:** FELIX nền xanh, NORA nền tím.
- **Menu Lịch tiệc:** Tổng quan · Lịch tuần · Lịch tháng · Check thiết bị.
  - Mục "Sân khấu & sàn" đã đổi tên thành "Check thiết bị". Code chưa có trang này.
- **Bỏ hai thẻ "LỊCH THÁNG / LỊCH TUẦN"** ở đầu trang, vì menu đã có.
- **Quét mail BEO, nguồn Banquet, ghép Banquet ↔ BEO:** xem `quan-tri.md` → Nguồn dữ liệu → ô Lịch tiệc (đã chốt).

## 2. Màn hình máy tính

### Lịch tiệc tháng (`/events`)

- **Dòng tiêu đề:** "Lịch tiệc tháng" · ‹ Tháng 12/2026 ▾ › · tổng "86 tiệc · 41.250 khách" · nút **Hôm nay (mới)**.
- **Bên trái là lịch tháng T2–CN.** Mỗi ô ngày gồm:
  - số ngày;
  - vòng tròn số tiệc, đổi màu theo mức đông (dưới 3 / 3–4 / từ 5);
  - vạch sáng và vạch chiều.
- **Ngày được chọn khi mở trang** (chốt 15/12/2026):
  - Tháng hiện tại: **luôn chọn hôm nay**. Hôm nay không có tiệc thì bên phải ghi "Hôm nay chưa có tiệc" kèm nút tới ngày có tiệc gần nhất sắp tới (ví dụ "Ngày có tiệc tiếp theo: 18/12 ›"); không còn ngày nào thì không có nút.
  - Tháng khác: chọn ngày đầu tiên có tiệc của tháng đó.
  - Quay lại từ trang chi tiết (`?d=`): giữ ngày đã chọn trước đó.
  - Code hiện tại (`src/event_visual/party.rs`, `MonthBody`): hôm nay không có tiệc thì nhảy về ngày có tiệc đầu tiên của tháng, kể cả ngày đã qua — phải sửa.
- **Bên phải là danh sách tiệc của ngày đang chọn:**
  - Đầu danh sách: "Thứ 2, 14/12/2026 · 4 tiệc · 2.350 khách".
  - Nhóm ☀ Sáng và ☾ Chiều.
- **Mỗi thẻ tiệc gồm:**
  - giờ;
  - tên, kèm nhãn "✓ BEO" hoặc "tên dự kiến";
  - sảnh · tầng · số khách;
  - dòng đỏ "Sân khấu lệch…" khi có;
  - nút "Xem phiếu BEO ›" + nhãn "khớp %" hoặc "thủ công · %". Nhãn khớp % và cửa sổ Khớp BEO chỉ Admin thấy; người khác chỉ thấy "✓ BEO" (L4). Chưa có phiếu thì ghi "Tiệc chưa gửi beo".
- **Đã bỏ:** "Sắp xếp: FELIX trước, NORA sau" và dòng chú thích "Sáng / Chiều / Số trong vòng tròn = số tiệc".

### Lịch tiệc tuần (`/events/week`)

- **Dòng tiêu đề:** "Lịch tiệc tuần" · ‹ Tuần 51 · 14/12 – 20/12/2026 › · Hôm nay · "23 phiếu".
  - Code có 3 nút "◀ TUẦN TRƯỚC · HÔM NAY · TUẦN SAU ▶". Bản vẽ gộp lại như trên.
- **Thứ tự các ngày (đã chốt):** xếp theo ngày, từ thứ 2 đến CN; chỉ hiện ngày có phiếu.
  1. Ngày đã qua nằm **trên** hôm nay. Ví dụ hôm nay là thứ 4 thì thứ 2, thứ 3 ở trên.
  2. Khối **Hôm nay** ở giữa, viền xanh, nền tiêu đề xanh nhạt.
  3. Các ngày sắp tới nằm **dưới** hôm nay. Ngày mai là dòng ngay dưới khối Hôm nay.
  - Mục đích: người dùng biết chính xác mục nào là hôm nay và ngày mai bấm vào đâu.
  - Bỏ cách cũ gom "Ngày đã qua" xuống cuối trang.
- **Thu gọn theo ngày (đã chốt):**
  - Mở trang: chỉ khối **Hôm nay** mở sẵn. Mọi ngày khác (đã qua và sắp tới) thu gọn còn một dòng: ▸ ngày · số phiếu · Xem.
  - Bấm dòng của một ngày thì ngày đó mở ra; bấm lại thì thu gọn.
  - Ngày đang mở có ▾ ở đầu và "Thu gọn" ở cuối dòng tiêu đề. Khối Hôm nay cũng thu gọn được.
  - Ngày đã qua và ngày sắp tới dùng cùng kiểu dòng thu gọn.
  - Bản vẽ mẫu: hôm nay là Thứ 2, 14/12/2026 nên không có ngày đã qua phía trên.
- **Mỗi ngày gồm:**
  - Tổng sân khấu / Tổng catwalk (số tấm, chia sáng/chiều);
  - hàng SÁNG và hàng CHIỀU, mỗi hàng 3 thẻ;
  - buổi không có phiếu ghi "Chưa có phiếu".
- **Thẻ phiếu:** giờ · "Chi tiết ›" · tên · sảnh · dòng đỏ lệch sân khấu · dòng số tấm.
- **Đã bỏ:** "· BẤM ĐỂ XEM" ở dòng Ngày đã qua.

### Chi tiết tiệc (`/events/:id`)

- **Đầu trang:** "‹ Lịch tiệc tuần" (đi từ Lịch tháng thì về Lịch tháng) · tên tiệc.
- **Ba nút cùng một hàng:** Chi tiết BEO ▸ · Xem layout ▸ · **Mô phỏng sân khấu ▸**. Tiệc chưa có file PDF BEO thì ẩn nút Chi tiết BEO (L6). Code đặt nút Mô phỏng sân khấu trong mục Kỹ thuật.
- **6 ô thông tin (3 cột):** Ngày, Loại hình sự kiện, Tên, Vị trí, Giờ set up, Giờ sự kiện.
- **Thông tin hướng dẫn.**
- **Kỹ thuật:**
  - nội dung nguyên văn từ phiếu;
  - dòng xanh số tấm dưới dòng sân khấu và dòng catwalk;
  - ô đỏ "Sân khấu lệch…";
  - ô đỏ "Kích thước trong BEO khác layout";
  - Biểu ngữ & phông màn.
- **Cuối trang:** Hợp đồng · Phiếu đặt tiệc lần N · Cập nhật.
- **Đã bỏ:**
  - dòng "Thứ · ngày · buổi" trên tiêu đề;
  - câu giải thích khi chưa có PDF ("Admin quét lại từ ngày cần xem…").

### Xem phiếu BEO / layout (`/events/:id/xem-beo`, `/xem-layout`)

- **Một khung dùng cho cả hai trang:**
  - "‹ Chi tiết tiệc";
  - tiêu đề "Phiếu BEO · tên tiệc · ngày" (layout thì ghi "Layout sân khấu");
  - khung PDF.
- **Khung PDF có thanh thu phóng:** − · mức % · + · Vừa khung. Người dùng phóng to, thu nhỏ tùy ý.
- **Tạm giữ** nút "Toàn màn hình ⤢" và "Tải PDF ⬇" ở cuối thanh thu phóng (điện thoại: chỉ biểu tượng ⤢ ⬇). Chỉ bỏ 2 nút này **sau khi** có trình xem PDF riêng, thu phóng chạy được trên Android và iPhone (L3 trong bản đánh giá).
- **Đã bỏ:** câu giải thích dưới khung.

### Mô phỏng sân khấu (`/events/:id/stage`)

- **Đầu trang:**
  - "‹ Chi tiết tiệc";
  - tiêu đề "Mô phỏng sân khấu · tên tiệc";
  - nút "Xem file layout ▸" cùng hàng tiêu đề.
- **Dải đỏ** "Sân khấu lệch phải · Layout … (trái N dãy · phải N dãy)".
- **Sơ đồ nhìn từ trên xuống** (cùng cách tính tỉ lệ như code) gồm:
  - lưới 1,2 m;
  - sân khấu, catwalk;
  - kích thước;
  - tường và khoảng cách tới tường;
  - dòng "Khán giả / sảnh tiệc".
- **Cột phải:**
  - số đo kèm số tấm sàn;
  - "Dòng trong phiếu dùng để vẽ".
- **Đã bỏ:** 4 câu giải thích (vuốt ngang trên điện thoại, nguồn số đo, chưa có layout, "không phải bản vẽ thi công") và chữ nhỏ trong sơ đồ.

### Khớp BEO (chỉ admin, mở từ nhãn "khớp %")

- **Cửa sổ "Khớp 94%" + nhãn ADMIN:**
  - Phiếu BEO: tên.
  - Bảng tiêu chí: Ngày ✓ · Giờ (20) · Sảnh (30) · Tên (50). Mỗi dòng có cột Banquet, Phiếu BEO, Điểm.
  - Tổng "94 / 100 · trên 80%".
  - Chế độ Tự động (mặc định) / Thủ công.
  - Nút: Đóng · Đổi phiếu khác › · Xác nhận phiếu này.
- **Cửa sổ "Chọn phiếu cho tiệc này":**
  - Tiệc Banquet: tên dự kiến.
  - Danh sách phiếu cùng ngày theo điểm. Mỗi phiếu có nút chọn, %, tên, sảnh, giờ, và "đang chọn" hoặc "đã ghép với tiệc khác (…)".
  - Nút: ‹ Quay lại · Bỏ ghép · về tự động · Đóng · Chọn phiếu đã tích · đặt thủ công.
- **Đã bỏ:** "· các phiếu BEO cùng ngày, xếp theo điểm khớp".

### Check thiết bị (bản mẫu, code chưa có)

Trang mới, mới vẽ mẫu. Sau này còn phải triển khai thêm.

- **Đầu trang:** tiêu đề "Check thiết bị"; cùng hàng là ngày cần check: ‹ Thứ 2, 14/12/2026 ▾ › · Hôm nay.
- **Bảng tính thiết bị:**
  - Dòng: Sân khấu tấm 1,2×2,4 · Sân khấu tấm 1,2×1,2 · Catwalk tấm 1,2×2,4 · Loa full · Loa sub · Loa monitor · Sào đèn mặt · Sào đèn Top · Đèn beam · Đèn moving · Đèn lon.
  - Cột: từng tiệc trong ngày, chia ca Sáng (vàng) / Chiều (tím), mỗi tiệc có sảnh, tên, loại sự kiện · Tổng sáng · Tổng chiều · Có trong kho · Kết quả chia 2 cột **☀ Sáng** và **☾ Chiều** ("Đủ" hoặc "Thiếu N"). Đã bỏ cột "Cần nhiều nhất" (C5, J12).
- **Thông số tiêu chuẩn theo loại sự kiện:**
  - Bảng nhập số lượng loa, xà đèn, đèn cho mỗi loại sự kiện (mẫu: Tiệc cưới, Hội nghị, Gala, Sinh nhật / thôi nôi).
  - Nút: + Thêm loại sự kiện · Lưu.
- **Nguồn dữ liệu (L5, đã chốt):**
  - Số trong kho: nhập tay ở trang này.
  - Loại sự kiện của tiệc: cột "Loại hình sự kiện" của phiếu BEO, khớp với tên trong bảng thông số.
  - Thông số tiêu chuẩn: người có quyền "Nhập thông số tiêu chuẩn" (Cài đặt ứng dụng) nhập.
  - Tiệc chưa có BEO: tính theo thông số của loại mặc định.
- **Cách tính kết quả (C5, J12 — đã chốt):** so **Tổng sáng** với số trong kho, và **Tổng chiều** với số trong kho, riêng từng buổi. Báo cáo cho biết hôm đó đủ hay thiếu theo từng buổi; có thể sáng đủ mà chiều thiếu.
  - [Suy luận] Số tấm sân khấu và catwalk lấy từ phiếu BEO của từng tiệc; thiết bị khác lấy theo thông số tiêu chuẩn của loại sự kiện. Chưa chốt, hỏi khi viết code.
- **Sào đèn (C6, J11 — đã chốt):** tách 2 loại, mỗi loại đếm theo sào:
  - **Sào đèn mặt** = 6 đèn moving, tính là 1 sào.
  - **Sào đèn Top** = 5 đèn moving + 6 đèn beam 380W, tính là 1 sào.
  - Sào **đếm riêng**, không trừ vào số đèn moving / beam trong kho. Kho có 12 sào mỗi loại (số mẫu); dùng sào nào đếm sào đó.
- **Điện thoại (G3, đã chốt):** không vẽ riêng; theo chuẩn điện thoại chung (bảng cuộn ngang, nút rộng hết chiều ngang).

## 3. Điện thoại

Đã chốt 7 màn hình: Lịch tiệc tháng, Lịch tiệc tuần, Chi tiết tiệc, Xem phiếu BEO / layout, Mô phỏng sân khấu, Khớp BEO, Chọn phiếu BEO.

- **Đầu trang và thanh dưới** giống Tổng quan Lịch tiệc trên điện thoại. Thanh dưới có 4 tab: Tổng quan · Lịch tuần · Lịch tháng · Check thiết bị.
- **Lịch tháng:**
  - ô ngày nhỏ: số ngày, vòng số tiệc, vạch sáng/chiều;
  - danh sách tiệc của ngày đang chọn nằm dưới lịch.
- **Lịch tuần:** thẻ xếp 1 cột; tổng sân khấu/catwalk thành 2 dòng nhỏ.
- **Chi tiết tiệc:** 3 nút chia đều một hàng; 6 ô thông tin 2 cột.
- **Mô phỏng sân khấu:** sơ đồ thu theo chiều ngang; số đo và dòng trong phiếu xếp dưới sơ đồ.
- **Khớp BEO:** bảng tiêu chí đổi thành danh sách, mỗi tiêu chí một dòng; nút xếp dọc hoặc chia đôi.

## 4. Khác biệt với code (cần hỏi kỹ trước khi viết code)

- **Giao diện:** bỏ giao diện tối riêng và hiệu ứng glitch, dùng giao diện sáng chung.
- **Menu:** bỏ hai thẻ Lịch tháng / Lịch tuần ở đầu trang, dùng menu.
- **Nút mới:** "Hôm nay" ở Lịch tháng.
- **Gộp nút:** nút chuyển tuần ở Lịch tuần.
- **Lịch tuần không xếp các ngày thành lưới nhiều cột** như code (`public/event-visual.css`, `.lt-days` dùng `repeat(auto-fill, minmax(360px, 1fr))`): ngày nhiều phiếu kéo cao cả hàng, để lại khoảng trống lớn dưới ngày ít phiếu. Theo bản vẽ, mỗi ngày là một khối rộng hết bề ngang, xếp từ trên xuống.
- **Lịch tháng chọn sai ngày khi mở:** xem mục "Ngày được chọn khi mở trang".
- **Dời nút:** "Mô phỏng sân khấu" lên hàng nút đầu trang Chi tiết tiệc.
- **Xem PDF:**
  - thêm thanh thu phóng;
  - giữ nút mở toàn màn hình và tải PDF cho tới khi trình xem PDF riêng chạy được trên Android và iPhone.
  - [Suy luận] Code hiện dùng trình xem PDF của trình duyệt, nên muốn thu phóng giống nhau trên mọi máy có lẽ phải tự vẽ trang PDF (ví dụ pdf.js). Chưa kiểm tra trên dự án.
- **Còn chờ duyệt:** nút đóng khi xem PDF toàn màn hình trên điện thoại (việc cũ, liên quan tới trang này).
- **Trang "Check thiết bị"** (đổi tên từ "Sân khấu & sàn"): code chưa có. Cần nguồn số tồn kho thiết bị, bảng thông số tiêu chuẩn theo loại sự kiện và cách xác định loại sự kiện của từng tiệc. Chưa kiểm tra code có các dữ liệu này hay chưa.
