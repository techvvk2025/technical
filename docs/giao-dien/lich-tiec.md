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
- **Menu Lịch tiệc:** Tổng quan · Lịch tuần · Lịch tháng · CHECKS-CC-DC.
  - 🔒 Bấm LỊCH TIỆC (menu, thẻ ở Trang chủ, danh sách ứng dụng) mở **Tổng quan** (người dùng chốt 24/12/2026: "nếu có thẻ nội dung tổng quan luôn ưu tiên mở trước"; thay cách mở Lịch tuần ngày 20/12/2026). Nút "« Về lịch tiệc" ở trang báo lỗi (Chi tiết tiệc, Mô phỏng sân khấu, Xem PDF) vẫn mở Lịch tháng (người dùng chọn a: giữ như cũ, 20/12/2026). Code: `href` của mục LỊCH TIỆC trong `src/components/nav.rs` và app `events` trong `src/apps.rs`.
  - Mục "Sân khấu & sàn" đổi thành "Check thiết bị", rồi thành "CHECKS-CC-DC" (19/12/2026). Code chưa có trang này.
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
- **Ô ngày (người dùng chọn 20/12/2026):** ngày **có tiệc** tô nền xanh lá nhạt để khác ngày không có tiệc (3a, 3c). Bỏ vòng tròn số tiệc, ghi "N sự kiện" chữ in đậm, giữ màu chữ theo mức đông như cũ (4a); điện thoại xuống 2 dòng: "N" / "sự kiện" (4c).

> 🔒 **CHỐT ô ngày Lịch tháng (20/12/2026):** 3a, 3c, 4a, 4c · `docs/giao-dien/lich-tiec.md`, nhánh `giao-dien-co-dinh-tieu-de`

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
- **Điện thoại – đầu trang giữ cố định (người dùng chọn 20/12/2026: 1a 2a 3a 4a 5a):** chỉ đổi chỗ hiển thị, không đổi logic. Khi cuộn, cả 3 hàng luôn ở đầu màn hình: tên tiệc; hàng dưới bên trái nút quay lại, bên phải thứ · ngày · buổi; hàng nút CHI TIẾT BEO ▸ · MÔ PHỎNG SÂN KHẤU ▸ · XEM LAYOUT ▸ (điều kiện hiện nút giữ như cũ: BEO khi có PDF, layout khi có file layout). Nút Mô phỏng sân khấu bỏ khỏi mục Kỹ thuật trên điện thoại. Máy tính giữ như cũ. Code: `src/event_visual/giao_dien/chi_tiet_tiec.rs` (khối `ev-phone-head`), `ky_thuat.rs`, `public/event-visual.css` (cuối file, dưới 768px).
- **Đã bỏ:**
  - dòng "Thứ · ngày · buổi" trên tiêu đề → **người dùng làm rõ 22/12/2026: không bỏ, dời xuống dưới tên tiệc** (máy tính giống điện thoại: tên tiệc; hàng dưới nút quay lại bên trái, thứ · ngày · buổi bên phải);
  - ~~câu giải thích khi chưa có PDF ("Admin quét lại từ ngày cần xem…")~~ → người dùng chốt 20/12/2026: **giữ câu báo** này (tiệc chưa lưu file PDF BEO thì ẩn nút Chi tiết BEO và hiện câu báo).

> 🔒 **CHỐT lưu file BEO, layout (người dùng 23/12/2026):** "File thì nên xoá đi. Để thông tin thôi tránh làm đầy data", "File layout và file mô tả sân khấu cũng xoá luôn" · `src/event_visual/server/don_file.rs`
>
> - Tiệc đã qua hơn **30 ngày**: app tự xoá file BEO và file layout (sau khi khởi động 1 phút, rồi 12 giờ một lần). Thông tin phiếu và số đo sân khấu giữ nguyên; Lịch tuần xem được mọi tuần (bỏ giới hạn ±30 ngày).
> - Nút Chi tiết BEO / Xem layout vẫn còn; mở ra thì báo **"Không hiển thị file do quá cũ."**
> - Mô phỏng sân khấu không có file riêng: app vẽ từ số đo đã lưu, nên không có gì để xoá và vẫn mở được.
> - Quét mail gặp tiệc quá cũ: chỉ lưu thông tin, không lưu file.
> - Hệ quả: phiếu đã xoá file thì app không đọc lại được khi sau này biết đọc thêm ô mới của BEO.

### Xem phiếu BEO / layout (`/events/:id/xem-beo`, `/xem-layout`)

- **Một khung dùng cho cả hai trang:**
  - "‹ Chi tiết tiệc";
  - tiêu đề "Phiếu BEO · tên tiệc · ngày" (layout thì ghi "Layout sân khấu");
  - khung PDF.
- **Khung PDF có thanh thu phóng:** − · mức % · + · Vừa khung. Người dùng phóng to, thu nhỏ tùy ý.
- **Tạm giữ** nút "Toàn màn hình ⤢" và "Tải PDF ⬇" ở cuối thanh thu phóng (điện thoại: chỉ biểu tượng ⤢ ⬇). Chỉ bỏ 2 nút này **sau khi** có trình xem PDF riêng, thu phóng chạy được trên Android và iPhone (L3 trong bản đánh giá).
- **Trình xem riêng của app (người dùng chọn 21/12/2026, L005; nhánh `trinh-xem-file`):** trang mở TOÀN MÀN HÌNH, phủ cả menu. Thanh trên chỉ có "✕ Đóng" (về chi tiết tiệc) và tên file; nút quay lại của điện thoại cũng về chi tiết tiệc. Thu phóng: chụm 2 ngón, hoặc thanh góc dưới phải − · mức % · + · Vừa khung. Đã bỏ nút "MỞ TOÀN MÀN HÌNH ↗" và "TẢI PDF ⬇" trên thanh; file không mở được thì dải đỏ "Không mở được file …" có nút Thử lại (phiếu BEO, layout: nút Tải file nằm trên thanh). **23/12/2026:** thanh trên có lại nút "Tải file ⬇" cho người có quyền Tải phiếu BEO / layout (xem `quan-tri.md`). Code: `src/components/trinh_xem.rs`, `public/xem/` (xem `read.md` mục 9m).
- **Thư viện đặt sẵn trong repo (không CDN) và giấy phép:** pdf.js 6.5.438 bản legacy — Apache-2.0 (`public/xem/pdfjs/LICENSE`, giấy phép phần wasm ở `public/xem/pdfjs/wasm/LICENSE_*`); docx-preview 0.4.1 — Apache-2.0 (`public/xem/LICENSE-docx-preview`); jszip 3.10.2 — MIT hoặc GPLv3, app dùng theo MIT (`public/xem/LICENSE-jszip.md`); crate Rust `calamine` 0.40 (đọc Excel ở server) — MIT.
- **Điểm tự chọn — người dùng "Đồng ý" (21/12/2026)** — Claude tự chọn khi viết code trình xem file:
  1. Excel đọc ở server bằng `calamine` (Rust) rồi trả bảng chữ; không dùng SheetJS vì bản 0.18.5 trên npm có lỗ hổng CVE-2023-30533. Chỉ hiện giá trị ô (không công thức, không màu/định dạng, không ô gộp).
  2. Giới hạn bảng tính: tối đa 30 sheet, 3000 dòng, 80 cột; quá thì cắt và ghi "chỉ hiện phần đầu, tải file về máy để xem đủ".
  3. Mỗi lần bấm − / + đổi 1,25 lần; mức phóng 50%–500% so với "Vừa khung". Máy tính thêm Ctrl + lăn chuột để phóng.
  4. "Vừa khung": PDF vừa chiều ngang khung (máy tính tối đa 1000px cho dễ đọc); ảnh vừa cả khung, không phóng quá cỡ thật; Word vừa chiều ngang (tối đa 1,5 lần); bảng không phóng to hơn cỡ thật.
  5. Mức % của PDF tính so với cỡ thật của trang (100% = 96 điểm ảnh một inch).
  6. PDF vẽ từng trang khi cuộn tới; một trang vẽ tối đa 12 triệu điểm ảnh (iPhone giới hạn khung vẽ), phóng lớn hơn thì ảnh mờ hơn chút.
  7. Ảnh xem được: PNG, JPEG, GIF, WEBP (không SVG, vì SVG có thể chứa mã chạy).
  8. Word cũ `.doc` không xem trong app (chỉ tải); file Google Docs/Sheets vẫn xem dạng PDF như trước.
  9. Hồ sơ kỹ thuật: khung xem nhúng trong trang chi tiết giữ lại (thay iframe), nút "XEM TOÀN MÀN HÌNH ⤢" mở trình xem toàn màn hình của app.
  10. Tiệc chưa có file: trang xem hiện "Chưa có file này cho tiệc này." và link "« QUAY LẠI CHI TIẾT TIỆC".
  11. CSP: chỉ thêm `data: blob:` vào `font-src` (font nhúng trong file Word/PDF); `/xem/` là file tĩnh công khai (như `/pkg/`, không chứa dữ liệu).

> 🔒 **CHỐT trình xem file (21/12/2026):** 1a, 2 (PDF, Word, Excel: 2.1a 2.2a 2.3a), 3a, 4b, 5a, 6b, 7a · `docs/giao-dien/lich-tiec.md`, `docs/giao-dien/ho-so.md`, nhánh `trinh-xem-file`
> 🔒 **CHỐT điểm tự chọn trình xem file (21/12/2026):** người dùng "Đồng ý" cả 11 điểm · `docs/giao-dien/lich-tiec.md`, merge `cb610b0`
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

### CHECKS-CC-DC (trước là "Check thiết bị") — giao diện đã chốt 19/12/2026, đã có code (nhánh `checks-cc-dc`, 19/12/2026)

Dùng để kiểm tra số thiết bị trong kho có đủ phục vụ tiệc không, theo 1 tiệc, 1 buổi, 1 ngày hoặc 1 tháng. Dữ liệu kho lấy từ nhiều nguồn hoặc nhập tay cố định. Bộ phận nào chỉ xem thiết bị của bộ phận đó.

- **Tên trên menu con LỊCH TIỆC và tiêu đề trang:** CHECKS-CC-DC.
- **2 thẻ:** "Số lượng thiết bị dùng cho tiệc" · "Cài đặt".
- **Khung máy tính:** `CheckThietBi` (thẻ 1), `CheckThietBi_CaiDat` (thẻ 2). Menu: `Nav`.

**Thẻ 1. Số lượng thiết bị dùng cho tiệc**
- **Ô lọc:** phạm vi **Tiệc · Buổi · Ngày · Tháng** · ‹ ngày ▾ › · Hôm nay · **Bộ phận** (Kỹ thuật / F&B / Kit / Tất cả bộ phận) · Xuất Excel, CSV.
- **Chọn tiệc:** chọn 1 tiệc hoặc nhiều tiệc trong ngày; danh sách lấy từ BEO mới nhất bên Lịch tuần.
- **Tiêu đề bảng co giãn** theo các tiệc được chọn (chia ☀ Sáng / ☾ Chiều). Cột **Tổng sáng** và **Tổng chiều** chỉ hiện khi đã chọn cả tiệc sáng lẫn tiệc chiều; không có thì không hiện.
- **Dòng thiết bị** lấy theo Danh mục thiết bị ở thẻ Cài đặt; thiết bị đang **Ẩn** ở Cài đặt thì không hiện.
- Cột còn lại: Có trong kho · Kết quả ☀ Sáng / ☾ Chiều ("Đủ" hoặc "Thiếu N"), so riêng từng buổi (đã chốt trước: C5, J12).

**Thẻ 2. Cài đặt**
- **Danh mục thiết bị:** nút **+ Thêm thiết bị** · Lưu. Cột: STT · Thiết bị · Bộ phận (nhãn màu: Kỹ thuật, F&B, Kit) · Có trong kho · **Cộng dự phòng %** (ô tích) · Hiện trên bảng (tích = Hiện, bỏ = Ẩn) · nút **Xóa** mỗi dòng.
  - Thiết bị có tích "Cộng dự phòng %" thì cộng thêm % ở cột Dự phòng của bảng thông số khi tính thẻ 1; không tích thì không cộng.
- **Thông số tiêu chuẩn theo loại sự kiện** (chuyển từ thẻ 1 sang): ô lọc Bộ phận · + Thêm loại sự kiện · Lưu.
  - Cột đầu: **Loại sự kiện · Bộ phận · Số line sảnh** (chọn số 1/2/3) **· Số khách** (từ – đến) **· Dự phòng** (ô số, ký hiệu % in sẵn, để trống = 0).
  - Các cột sau là thiết bị của bộ phận đang lọc (theo Danh mục thiết bị); bảng cuộn ngang.
- **Cách tính theo bộ phận (task `task-ccdc-cai-dat.md`, người dùng chốt 21/12/2026; đã có code, nhánh `ccdc-cai-dat-code`):** thẻ Cài đặt có thêm các khung theo bộ phận (một ô "Bộ phận" chung cho mọi khung, tham số `bptc`):
  - **Loại sự kiện** (3.1): danh sách chung (quản trị viên thêm, sửa, xóa) + loại riêng của bộ phận (người sửa được bộ phận; chỉ bộ phận đó thấy). Ô Loại sự kiện ở Thông số tiêu chuẩn và Hệ số chọn từ danh sách này. Đổi tên loại thì các dòng đang dùng đổi theo; loại đang dùng ở Thông số tiêu chuẩn thì không xóa được.
  - **Cách tính** (3.2): cách tính mặc định của bộ phận; từng thiết bị chọn "Theo mặc định" hoặc một cách khác. 5 cách (3.3): Theo bảng tiêu chuẩn · Theo khách (khách đảm bảo + dự phòng × hệ số) · Theo bàn (số bàn ô 18 Sắp xếp, gồm bàn dự phòng (6a) × hệ số) · Theo món (bảng từ khóa món, ô 14) · Theo thức uống (bảng từ khóa thức uống, ô 16). Số lẻ làm tròn lên. Cột thiết bị của Thông số tiêu chuẩn chỉ gồm thiết bị đang tính theo bảng tiêu chuẩn.
  - **Hệ số theo khách / theo bàn:** Thiết bị · Loại sự kiện ("Mọi loại" hoặc một loại) · Hệ số · Xóa.
  - **Bảng từ khóa món** (4a) và **Bảng từ khóa thức uống:** Từ khóa · dụng cụ × số lượng (một hoặc nhiều) · Xóa. Món chứa từ khóa thì cộng dụng cụ, số lượng × số khách của set (set Chay theo số khách chay, 7a). Ô "Món chia": BEO ghi "chia món tại bàn" thì × số bàn (5a). Thức uống: ô "Theo bàn" thì × số bàn.
  - BEO: app đọc thêm ô 14, 16, 18, 20 khi quét mail (`events.menu_text`, `drinks_text`, `arrangement_text`, `service_text`, `migrations_nhom/tiec/0003`). BEO quét trước bản này: thiết bị tính theo món / thức uống / bàn báo "BEO chưa có …" ở dòng thông báo; từ 22/12/2026 app tự đọc lại từ PDF đã lưu lúc khởi động (L030).
  > 🔒 **CHỐT L030 (22/12/2026):** tự đọc lại BEO đã lưu; còn tiệc chưa tính được thì ô kết quả hiện "Chưa đủ dữ liệu" (đã thiếu thì vẫn báo thiếu) · `src/event_visual/server/doc_lai.rs`, `src/event_visual/api/ccdc.rs`
- **Nút thu gọn (task `task-ccdc-cai-dat.md`, chọn 2c, 21/12/2026; đã có code):** mọi khung dạng bảng của thẻ Cài đặt có nút **Ẩn ▴ / Hiện ▾** ở dòng tiêu đề khung; mở trang thì thu gọn hết. Bấm "+ Thêm …" thì khung tự mở. Bấm Lưu không làm khung đang mở bị thu lại.
- **Sào đèn (C6, J11, đã chốt trước):** Sào đèn mặt = 6 đèn moving; Sào đèn Top = 5 đèn moving + 6 đèn beam 380W; đếm theo sào, không trừ vào số đèn trong kho.
- **Số trên bản vẽ là mẫu:** 44 thiết bị, 8 dòng thông số, tên bộ phận F&B và Kit đều là mẫu để hình dung.

**Người dùng chốt thêm (19/12/2026):**
- **Thông số của tiệc luôn lấy từ phiếu BEO, bắt buộc với trang này.** Mọi thông số đều lấy từ BEO.
  - [Suy luận, chờ xác nhận] Tức là loại sự kiện, số line sảnh, số khách, số tấm sân khấu và catwalk đọc từ BEO; số thiết bị còn lại tra theo bảng Thông số tiêu chuẩn.
- **Chọn tiệc:** vẫn hiện cột của từng tiệc như bình thường; chỉ cột Tổng sáng / Tổng chiều phụ thuộc có cả sáng và chiều.
- **Người sửa thông số:** người được chọn, hoặc người do trưởng bộ phận chọn. App đã có trưởng bộ phận (migration 0018, `src/server/auth/departments.rs`).
- **Nguồn dữ liệu kho:** lấy từ nguồn có database riêng; thẻ Cài đặt ghi rõ nguồn đang dùng.
- **Cách tính:** theo buổi, không theo giờ.
- **Nhóm dữ liệu (Quản trị › Cài đặt mục D):** "Kho CC-DC cho sự kiện", thuộc app Lịch tiệc.
- **Database riêng, bảng hiện ở đây (19/12/2026):** kho CC-DC nằm ở database riêng; bảng thiết bị vẫn hiện và sửa trong CHECKS-CC-DC (thẻ Cài đặt).
- **ID thống nhất theo quy tắc Dữ liệu chung** (`quan-tri.md`, ô Dữ liệu chung): mỗi thiết bị / vật tư có ID cố định, giống nhau ở mọi database có nội dung tương tự; tìm kiếm, liên kết, chuyển dữ liệu đều theo ID này (không tạo ID mới khi chuyển).
- **Kho CC-DC là bảng riêng** trong nhóm "Kho CC-DC cho sự kiện" (database riêng), dùng đúng quy tắc ID của Dữ liệu chung; không phải một Danh sách trong Dữ liệu chung (người dùng chọn 1b, 19/12/2026).
- **ID do app tự tạo** sau khi kiểm tra trùng, theo một quy tắc đặt sẵn (quy tắc cụ thể: chờ chốt).
- **Số line lấy từ ô VỊ TRÍ của BEO:** chữ "N LINE(S)" cho số line (ví dụ "NORA 3 - 4 LINES - TẦNG 2" = 4 line; "FELIX 3 2 LINE" = 2 line). Sảnh không ghi số line thì tra bảng sảnh (ví dụ GRAND FELIX = 9 line).
- **Hai kiểu đếm (19/12/2026, chọn 1a):** Kiểu A theo số lượng (dụng cụ, vật tư, ví dụ dĩa: 1 ID cho cả loại + số lượng). Kiểu B theo từng cái (thiết bị, ví dụ loa: mỗi cái 1 ID).
- **Mẫu ID (19/12/2026):** `bộ phận-nhóm-tên-5 số`, ví dụ KT-AT-LF-00001 (Kỹ thuật, Âm thanh, Loa full, số 1).
  - Mã bộ phận: Kỹ thuật = KT, F&B = FB, Kit = KIT. Mã nhóm: chữ cái đầu mỗi chữ (Âm thanh = AT, Ánh sáng = AS). Bỏ dấu, Đ thành D (chọn 4a).
  - Phần tên: tên một chữ lấy 3 chữ cái đầu (Loa → LOA); tên nhiều chữ lấy chữ cái đầu mỗi chữ (Micro cầm tay → MCT). App đặt sẵn theo quy tắc này, người dùng sửa được; sửa một mã thì các ID cùng mã đó đổi theo, có bước xác nhận từng ID để tránh đổi nhầm (chọn 2b). Đổi mã thì ID đổi ở mọi nơi có dùng mã đó (mọi database, mọi liên kết); mỗi lần đổi phải được admin xác nhận (admin nào cũng được, chọn 1b), không có xác nhận thì không đổi (19/12/2026). Cập nhật 19/12/2026 (quan-tri.md, logic database chính – phụ): liên kết nối bằng cột ẩn, nên đổi mã chỉ sửa một chỗ ở database danh sách và bản sao tra cứu; mọi nơi tự hiện mã mới. Vẫn cần admin xác nhận.
  - 5 số: Kiểu B đánh cho từng cái; Kiểu A đánh 1 số cho cả loại (chọn 3a).
  - Trùng phần chữ (ví dụ Đèn moving và Đèn mặt đều ra DM): app báo trùng, người dùng tự sửa (chọn 5b).
- **Ô BEO theo bộ phận (19/12/2026, số ô theo file BEO đã đánh dấu):** Kit: 13 Cụ thể, 14 Thực đơn · F&B: 16 Thức uống, 18 Sắp xếp, 20 Hình thức phục vụ · Kỹ thuật: 22 Kỹ thuật, 26 Biểu ngữ & phông màn. Dùng để tính: 6 Loại hình sự kiện, 9 Vị trí, 10 Khách đảm bảo, 11 Khách dự phòng. Các ô còn lại tạm thời chưa dùng (chọn 6a).
- **Bảng sảnh (19/12/2026):** GRAND FELIX = 9 line; sảnh khác không ghi số line trong BEO thì người dùng tự nhập ở thẻ Cài đặt.
- **Tìm dòng tiêu chuẩn (19/12/2026):** theo số line, loại sự kiện và số khách (chọn c).
- **Thẻ Cài đặt, khung 1 (19/12/2026):** Danh mục thiết bị giữ đúng các cột đã chốt (STT, Thiết bị, Bộ phận, Có trong kho, Cộng dự phòng %, Hiện trên bảng, Xóa); ID, nhóm, kiểu đếm chỉ nằm trong code, không hiện. Chốt thêm: ô số 12 "Nguồn dữ liệu: Kho CC-DC cho sự kiện · Database riêng" + "Người được sửa" (nút + Chọn người); ô số 14 "Sảnh – số line" (GRAND FELIX = 9 cố định; sảnh khác nhập tay, có Thêm sảnh, Lưu, Xóa). Ô số 13 "Nhóm thiết bị" (nhóm, từ khóa BEO, ô BEO): tính sau. Bản vẽ: `CheckThietBi_CaiDat.dc.html` trên canvas.
- **Trước khi viết code (19/12/2026), người dùng chọn:** số khách để tìm dòng tiêu chuẩn = khách đảm bảo + khách dự phòng (1b) · loại sự kiện trên BEO khớp dòng tiêu chuẩn khi trùng nguyên chữ, không phân biệt hoa thường (2a) · 8h và 11h là buổi sáng, 18h là buổi chiều (3a) · Ngày = buổi cần nhiều nhất trong ngày, Tháng = buổi cần nhiều nhất trong tháng (4a) · dự phòng % ra số lẻ thì làm tròn lên (5a) · Có trong kho của thiết bị kiểu B tạm nhập tay, nối với Danh sách thiết bị làm sau (6a) · sân khấu, catwalk dùng số tấm app đã tính từ BEO và layout (7a) · Export cả Excel và PDF (8c) · quyền: admin xem và sửa mọi bộ phận, người không thuộc bộ phận nào không xem được, trưởng bộ phận chọn người được sửa trong bộ phận mình (9a).
- **Chốt thêm trước khi code (19/12/2026):**
  - Phần nhóm trong ID tạm là `CH` (ví dụ `KT-CH-LF-00001`) cho đến khi có ô 13 Nhóm thiết bị; khi đó đổi theo quy tắc đổi mã (admin xác nhận) (1b).
  - BEO có loại sự kiện không khớp dòng tiêu chuẩn nào: tạm thời không tính tiệc đó; yêu cầu người được cấp quyền bổ sung tiêu chuẩn. Admin nhận đủ các mục thiếu; trưởng bộ phận chỉ nhận mục thiếu của bộ phận mình, kèm nội dung cần cập nhật (2b). Cách báo: trong thẻ CHECKS-CC-DC, dòng thông báo (chỉ hiện khi có) nằm sau dòng lọc, trước danh sách; ghi tiệc nào chưa có trong tiêu chuẩn, cần bổ sung. Admin thấy tất cả, trưởng bộ phận thấy phần bộ phận mình.
  - Danh mục thiết bị của CHECKS-CC-DC là một phần trích từ Danh sách thiết bị tổng (dùng để bảo trì): xóa ở đây chỉ bỏ khỏi danh mục CC-DC, không xóa ở danh sách tổng. Thiết bị đang có số lượng trong Thông số tiêu chuẩn thì không cho xóa, báo các loại sự kiện đang dùng; phải về 0 ở các dòng đó trước (3a).
- **Đồng ý vẽ tiếp:** thẻ 1 ở phạm vi Buổi / Ngày / Tháng; thẻ 1 có cộng dự phòng và đủ danh mục mới; bản điện thoại (G3: theo chuẩn điện thoại chung); đổi chữ "Check thiết bị" ở thanh dưới điện thoại thành CHECKS-CC-DC.

- **Người dùng đã duyệt (19/12/2026): 10b-a, 10c-a, 11a.**
- **Người dùng đã duyệt (20/12/2026): CHECKS-CC-DC #1a, #2a, #3a** — ô số line chọn 1–9; trùng phần chữ của mã thì code tự lấy số kế tiếp (mã không hiện cho người dùng); kiểu đếm A/B chưa có ô chọn, mặc định B, tính tiếp khi làm ô 13. Code giữ nguyên như bản đã merge.
  - 10b-a: dòng thông báo thiếu tiêu chuẩn chỉ hiện ở thẻ "Số lượng thiết bị dùng cho tiệc".
  - 10c-a: mỗi dòng thông báo ghi ngày, buổi, tên tiệc, loại sự kiện, bộ phận còn thiếu (kèm lý do: chưa có loại sự kiện / chưa có dòng N line, X khách).
  - 11a: nhóm mới "Kho CC-DC cho sự kiện" có bản cập nhật 0001 tạo bảng (nhóm cũ giữ 0001 chỉ kiểm tra).

**Code đã làm (19/12/2026, nhánh `checks-cc-dc`):**
- Đường dẫn `/events/checks-cc-dc`, menu con LỊCH TIỆC › CHECKS-CC-DC. Tham số trên địa chỉ: `tab=cai-dat`, `pv` (tiec/buoi/ngay/thang), `d` (ngày), `bp` (bộ phận), `t` (tiệc được chọn), `bptc` (bộ phận ở bảng tiêu chuẩn).
- BEO: đọc ô 10 Khách đảm bảo, ô 11 Khách dự phòng (số trên cùng dòng nhãn hoặc ô ngay dưới; "1.200" = 1200), lưu vào `events.guests_guaranteed`, `events.guests_reserve` (`migrations_nhom/tiec/0002`). BEO cũ chưa có 2 số này thì báo thiếu "số khách" cho tiệc đó.
- Dữ liệu ở nhóm `kho_cc_dc` (`migrations_nhom/kho_cc_dc/0001`): `ccdc_thiet_bi` (ID ẩn + mã `KT-CH-LF-00001`), `ccdc_tieu_chuan`, `ccdc_tieu_chuan_so_luong`, `ccdc_sanh`. Người được sửa ở database chính (`ccdc_nguoi_sua`, migration 0035).
- Sân khấu, catwalk: 4 dòng có sẵn trong danh mục (tấm 1,2×2,4 và 1,2×1,2), số lấy từ số tấm app đã tính, không nhập ở bảng tiêu chuẩn.
- Tính: số khách = đảm bảo + dự phòng; dòng tiêu chuẩn = cùng bộ phận, cùng loại sự kiện (không phân biệt hoa thường), cùng số line, số khách trong khoảng; thiết bị có tích "Cộng dự phòng %" thì cộng % và làm tròn lên. Buổi = 8h, 11h sáng; 18h chiều (giờ < 14 là sáng). Ngày, Tháng lấy buổi cần nhiều nhất.
- Số line: chữ "N LINE(S)" trong ô Vị trí; không có thì tra bảng sảnh theo tên sảnh dài nhất khớp (bỏ dấu, không phân biệt hoa thường).
- Quyền (9a): admin xem/sửa mọi bộ phận; người không thuộc bộ phận nào không mở được; người trong bộ phận chỉ xem bộ phận mình; trưởng bộ phận và người được chọn sửa được bộ phận mình; trưởng bộ phận chọn người trong bộ phận mình. Mọi thay đổi ghi lịch sử (Lịch tiệc, CREATE/UPDATE/DELETE).
- Xuất: Excel (tải file), PDF (mở bản in của trình duyệt). Không có cột ID.
- ~~Chưa làm: ô 13 Nhóm thiết bị, bản điện thoại, nối Có trong kho với Danh sách thiết bị.~~ Ô 13 và nối kho: xem `task-ccdc-cai-dat.md`. Bản điện thoại: ✅ xong 23/12/2026 (nhánh `ccdc-dien-thoai`), theo chuẩn điện thoại chung (G3):
  - Thẻ Số lượng: mỗi thiết bị một thẻ (tên · Trong kho; 3 ô Tổng SL Sáng / Chiều / Ngày kèm kết quả; chọn một tiệc thì "Cần dùng" và kết quả). Cách tính, chữ kết quả như bảng máy tính.
  - Thẻ Cài đặt: các bảng Danh mục thiết bị, Cách tính, Hệ số, Thông số tiêu chuẩn, Từ khóa thành thẻ, tên cột ghi trong ô, không kéo ngang.
  - **Điểm tự chọn (chờ duyệt):** (a) thứ tự dòng lọc: phạm vi + Hôm nay · ‹ ngày › · Sự kiện · Bộ phận + Excel, PDF (ẩn chữ "Xuất"); (b) khung "Tiệc chưa có trong tiêu chuẩn" cao tối đa khoảng 1/3 màn hình, dài hơn thì cuộn trong khung; (c) thanh dưới tự cuộn tới tab đang mở (mọi ứng dụng), vì tab CHECKS-CC-DC bị cắt chữ.

> 🔒 **CHỐT bản điện thoại CHECKS-CC-DC (23/12/2026, G3):** `src/event_visual/giao_dien/ccdc/so_luong.rs` (`TheDienThoai`), `style/tailwind.css` (`.bang-the`), nhánh `ccdc-dien-thoai`

- **Điểm code tự chọn khi viết CHECKS-CC-DC (19/12/2026) — người dùng chưa trả lời riêng từng điểm; người dùng trả lời "Merge" (19/12/2026) nên code đang chạy theo các điểm này, chờ duyệt:**
  1. Bảng phạm vi Ngày có cột Tổng sáng, Tổng chiều, Cả ngày; phạm vi Tháng có một cột mỗi ngày và cột Cả tháng.
  2. PDF làm bằng bản in của trình duyệt; Excel tải về trực tiếp (data URL base64).
  3. Nút xuất ghi "Excel · PDF" thay cho "Excel · CSV" trên bản vẽ (theo 8c).
  4. Mỗi dòng danh mục có 1 mã; chưa đánh mã riêng từng cái cho kiểu B.
  5. Bộ phận lưu theo mã bộ phận.
  6. Sân khấu, catwalk là 4 dòng có sẵn, tính từ số tấm, không có cột trong bảng tiêu chuẩn.
  7. Tra sảnh theo tên dài nhất khớp, bỏ dấu.
  8. Bảng Sảnh: admin hoặc bất kỳ người được sửa nào đều sửa được.
  9. Trưởng bộ phận mặc nhiên được sửa; người được chọn thêm phải thuộc bộ phận đó; bấm × trên chip để bỏ người được sửa.
  10. Admin thấy thông báo thiếu tiêu chuẩn của mọi bộ phận, không phụ thuộc bộ lọc.
  11. Xóa trống ô Loại sự kiện thì xóa dòng tiêu chuẩn đó.
  12. Sau khi Lưu có dòng chữ báo trạng thái.
  13. Xuất file không ghi nhật ký.

**Sửa thẻ 1 (người dùng yêu cầu và chọn 20/12/2026):**
- Sửa lỗi ô ngày (‹ ngày ▾ ›) không chọn được.
- Nút phạm vi chỉ còn **Ngày · Tuần · Tháng** (bỏ Tiệc, Buổi; thêm Tuần).
- Phạm vi Ngày có ô thả xuống **"Sự kiện: Tất cả ▾"** liệt kê từng tiệc trong ngày (5.1a). Chọn một tiệc: bảng giữ như cũ, chỉ có tiệc đó. Chọn Tất cả: bảng thu gọn.
- Phạm vi Tuần, Tháng: luôn dùng bảng thu gọn.
- **Bảng thu gọn**, cột theo thứ tự: Tên thiết bị · Số lượng trong kho · Tổng SL Sáng + kết quả · Tổng SL Chiều + kết quả · Tổng SL Ngày + kết quả. Kết quả ghi "Đủ", thiếu thì "-số thiếu" chữ đỏ in đậm.
- Tổng SL Ngày = Sáng + Chiều (5.2a).
- Tuần, Tháng (5.3a): mỗi cột lấy số của ngày dùng nhiều nhất trong kỳ rồi so với số trong kho (Sáng = lớn nhất theo ngày của tổng buổi sáng; Chiều tương tự; Ngày = lớn nhất theo ngày của sáng + chiều).
- File xuất Excel / PDF theo đúng bảng đang xem.

> 🔒 **CHỐT sửa thẻ 1 CHECKS-CC-DC (20/12/2026):** 5.1a, 5.2a, 5.3a · `docs/giao-dien/lich-tiec.md`, nhánh `giao-dien-co-dinh-tieu-de`

**Code (20/12/2026, nhánh `giao-dien-co-dinh-tieu-de`, người dùng chốt và cho merge 20/12/2026):** chi tiết `read.md` mục 9l. Điểm Claude tự chọn khi viết code (người dùng chốt 20/12/2026):
1. Tuần tính từ Thứ 2 đến Chủ nhật; nhãn "Tuần 14/12 – 20/12/2026"; nút ‹ › lùi / tiến một tuần; ô ngày ở phạm vi Tuần chọn một ngày bất kỳ, app mở tuần chứa ngày đó.
2. Bảng thu gọn luôn có đủ 3 cột Sáng, Chiều, Ngày (kể cả kỳ không có tiệc buổi đó); số 0 hiện "–" như bảng cũ; ô "Đủ" giữ nhãn xanh như bảng cũ.
3. Ô "Sự kiện" chọn một tiệc; đổi ngày, phạm vi hoặc bộ phận thì về "Tất cả". Mỗi tiệc ghi "☀/☾ sảnh · tên tiệc".
4. Đường dẫn cũ `pv=tiec`, `pv=buoi` mở như phạm vi Ngày.
5. File Excel, PDF của bảng thu gọn: cột Thiết bị · Số lượng trong kho · mỗi cột tổng kèm cột "Kết quả" ("Đủ" hoặc "-N" chữ đỏ đậm); bảng theo tiệc giữ "Thiếu N" như cũ.
6. Tiệc thiếu tiêu chuẩn của bộ phận thiết bị không tính vào tổng (như cũ).
7. Lịch tháng: nền ô có tiệc `#e3f3e7`, viền `#c9e6d1`; ô đang chọn giữ viền đậm; trên điện thoại ô đang chọn không còn nền riêng (nền theo có tiệc / không có tiệc).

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
  - ✅ Đã làm (22/12/2026, commit `e8a998b`, nhánh `lich-tiec-giao-dien-sang`): bỏ class `glitch` ở tiêu đề Chi tiết tiệc và Mô phỏng sân khấu cùng CSS `.glitch`/`@keyframes glitch`; bỏ `text-transform: uppercase` còn lại trong `public/event-visual.css`; font đã là Be Vietnam Pro từ TASK-132 (`2aa4509`), không còn Chakra Petch. ✅ Đã dọn tiếp (22/12/2026, nhánh `giao-dien-lt-hoso`): bỏ nền tối, nút cắt chéo, chữ giãn, kiểu không còn dùng; đổi chữ in hoa viết sẵn thành chữ thường. File `public/event-visual.css` còn giữ kiểu riêng của các trang Lịch tiệc (từ 590 còn khoảng 200 dòng), chưa chuyển hết sang Tailwind.
- **Menu:** bỏ hai thẻ Lịch tháng / Lịch tuần ở đầu trang, dùng menu.
- **Nút mới:** "Hôm nay" ở Lịch tháng.
- ~~**Gộp nút:** nút chuyển tuần ở Lịch tuần.~~
  - ✅ Đã làm (22/12/2026, nhánh `giao-dien-lt-hoso`) cả mục "Lịch tiệc tuần": một hàng tiêu đề; xếp theo ngày thứ 2 → CN; chỉ Hôm nay mở sẵn, ngày khác thu gọn một dòng, bấm mở / thu gọn; khối Hôm nay viền xanh; mỗi buổi 3 thẻ một hàng (điện thoại 1 cột).
- ✅ **Mô phỏng sân khấu** (cùng nhánh): tiêu đề "Mô phỏng sân khấu · tên tiệc" + nút Xem file layout cùng hàng; sơ đồ trái, số đo và dòng trong phiếu bên phải (điện thoại xếp dưới, sơ đồ thu theo chiều ngang); bỏ 4 câu giải thích và chữ nhỏ trong sơ đồ.
- ✅ **Khớp BEO** (cùng nhánh): chữ theo bản vẽ, bỏ câu "các phiếu BEO cùng ngày…"; điện thoại: bảng tiêu chí thành danh sách.
- ✅ **Chi tiết tiệc trên điện thoại** (cùng nhánh): ba nút chia đều một hàng.
- **Điểm tự chọn (chờ duyệt, 22/12/2026):**
  1. Lịch tuần: hôm nay không có phiếu vẫn hiện khối Hôm nay; xem tuần khác thì mọi ngày đều thu gọn; hàng tiêu đề đứng yên khi cuộn, dòng tên ngày thì cuộn theo.
  2. Mô phỏng: bỏ dòng "ngày · sảnh" trên tiêu đề (bản vẽ không có); cột phải rộng 340px, dưới 900px thì xếp dọc.
  3. Màu nút, màu ô giữ như cũ (xanh dương); chỉ bỏ góc cắt chéo, đổi sang bo góc 8px.

> 🔒 **CHỐT giao diện Lịch tuần, Mô phỏng, Khớp BEO, chữ thường (theo bản vẽ đã chốt, code 22/12/2026):** · `src/event_visual/giao_dien/{lich_tuan,khoi_ngay,khop_beo,chi_tiet_tiec}.rs`, `mo_phong/`, `public/event-visual.css`, nhánh `giao-dien-lt-hoso`
- **Lịch tuần không xếp các ngày thành lưới nhiều cột** như code (`public/event-visual.css`, `.lt-days` dùng `repeat(auto-fill, minmax(360px, 1fr))`): ngày nhiều phiếu kéo cao cả hàng, để lại khoảng trống lớn dưới ngày ít phiếu. Theo bản vẽ, mỗi ngày là một khối rộng hết bề ngang, xếp từ trên xuống.
  - ✅ Đã làm (22/12/2026, commit `e8a998b`): bỏ lưới `.lt-days` ở máy tính, mọi màn hình xếp 1 cột.

> 🔒 **CHỐT giao diện sáng Lịch tiệc + Lịch tuần 1 cột (22/12/2026):** bỏ glitch, bỏ chữ in hoa bằng CSS, font Be Vietnam Pro; `.lt-days` 1 cột trên máy tính và điện thoại · `public/event-visual.css`, `src/event_visual/giao_dien/chi_tiet_tiec.rs`, `src/event_visual/giao_dien/mo_phong/mod.rs`, commit `e8a998b`
- **Lịch tháng chọn sai ngày khi mở:** xem mục "Ngày được chọn khi mở trang".
- **Dời nút:** "Mô phỏng sân khấu" lên hàng nút đầu trang Chi tiết tiệc.
  - ✅ Đã làm (22/12/2026, nhánh `lich-tiec-nut-mo-phong`): máy tính — nút Mô phỏng sân khấu lên hàng nút đầu trang, bỏ khỏi mục Kỹ thuật (`b865110`); tên tiệc ở trên, hàng dưới "‹ Lịch tiệc tuần" (đi từ Lịch tháng: "‹ Lịch tiệc tháng", điểm tự chọn) bên trái · thứ · ngày · buổi bên phải, giống điện thoại (`67b4cd4`); 6 ô thông tin 3 cột máy tính, 2 cột điện thoại (`8a01c88`). Kiểm bằng ảnh máy tính 1366×860 và iPhone 13 (database thử); người dùng xem ảnh: đúng.

> 🔒 **CHỐT Chi tiết tiệc đầu trang + nút Mô phỏng (22/12/2026):** người dùng xem ảnh "đúng", cho merge · `src/event_visual/giao_dien/chi_tiet_tiec.rs`, `ky_thuat.rs`, `public/event-visual.css`, commit 67b4cd4
- **Xem PDF:**
  - thêm thanh thu phóng;
  - giữ nút mở toàn màn hình và tải PDF cho tới khi trình xem PDF riêng chạy được trên Android và iPhone.
  - [Suy luận] Code hiện dùng trình xem PDF của trình duyệt, nên muốn thu phóng giống nhau trên mọi máy có lẽ phải tự vẽ trang PDF (ví dụ pdf.js). Chưa kiểm tra trên dự án.
- **Còn chờ duyệt:** nút đóng khi xem PDF toàn màn hình trên điện thoại (việc cũ, liên quan tới trang này). → Đã thay bằng trình xem riêng của app (merge `cb610b0`, 21/12/2026).
- **Trang "Check thiết bị"** (đổi tên từ "Sân khấu & sàn"): code chưa có. Cần nguồn số tồn kho thiết bị, bảng thông số tiêu chuẩn theo loại sự kiện và cách xác định loại sự kiện của từng tiệc. Chưa kiểm tra code có các dữ liệu này hay chưa.
