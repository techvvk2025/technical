# Task: CHECKS-CC-DC – thẻ Cài đặt (ghi nhận yêu cầu)

Trạng thái: **đã viết code (21/12/2026)** sau khi người dùng báo "xong". Các điểm Claude tự chọn khi viết code ở mục "Điểm tự chọn khi viết code" cuối file — người dùng đồng ý cả 18 điểm (21/12/2026).
Quy định chung của trang: `docs/giao-dien/lich-tiec.md` (CHECKS-CC-DC). Lỗi liên quan: `read.md` L025.

## Yêu cầu đã chốt

1. **Mã bộ phận "KT" viết cứng (L025) — chọn a (21/12/2026):** bản cập nhật mới tự đổi `bo_phan` của 4 dòng tấm sân khấu / catwalk từ "KT" sang mã của bộ phận có tên "Kỹ thuật" (so tên bỏ dấu, không phân biệt hoa thường). Không tìm thấy đúng một bộ phận như vậy thì không đổi và báo ở mục D. Gốc lỗi: `migrations_nhom/kho_cc_dc/0001_tao_bang.sql` dòng 66–71.
2. **Bảng Sảnh – số line (21/12/2026, chọn 1a):** giữ như hiện tại; sảnh có số line thay đổi (Felix, Nora nhỏ) lấy số line từ BEO, không nhập vào bảng. Không sửa code.

## Yêu cầu đang bàn (chờ người dùng chọn)

3. **Các bộ phận dùng chung loại sự kiện, khác nhau ở cách tính (21/12/2026).** Ví dụ của người dùng (cùng HAPPY WEDDING):
   - Kỹ thuật: cố định có âm thanh, ánh sáng hay không.
   - F&B: số bàn, ghế, ly phục vụ loại nào.
   - Bếp: số chén, dĩa cho từng món ăn, mỗi món cần loại riêng.
   - Phương án đưa ra (21/12/2026):
     - 3.1 Danh sách loại sự kiện: (a) một danh sách chung cho mọi bộ phận · (b) mỗi bộ phận tự gõ.
     - 3.2 Cách tính gắn vào: (a) từng thiết bị (cột "Cách tính" ở Danh mục) · (b) từng bộ phận.
     - 3.3 Các cách tính: (a) theo bảng tiêu chuẩn (số cố định theo loại sự kiện + line + khoảng khách) · (b) theo khách (số khách × hệ số) · (c) theo bàn (số bàn = khách ÷ số khách mỗi bàn, làm tròn lên; × hệ số) · (d) theo món (danh mục món → loại chén/dĩa, đọc ô 14 Thực đơn BEO) · (e) theo thức uống (từ khóa ô 16 Thức uống → loại ly). Hệ số b, c có thể khác theo loại sự kiện.
     - 3.4 Cần ảnh ô 14, ô 16 của 1–2 BEO (che tên khách); một món có dùng nhiều loại chén/dĩa không.
   - **Người dùng trả lời (21/12/2026): "tôi chọn hết. không bỏ qua".**
     - 3.3: chọn đủ a, b, c, d, e.
     - 3.1, 3.2: hai phương án a/b loại trừ nhau; Claude đề xuất cách hiểu gộp, chờ người dùng xác nhận: 3.1 = danh sách chung, bộ phận được thêm loại riêng của mình; 3.2 = mỗi bộ phận có cách tính mặc định, từng thiết bị đổi được.
     - 3.4: chưa có ảnh, chưa trả lời câu nhiều loại chén/dĩa.
     - **3.1 người dùng xác nhận "đúng" (21/12/2026):** một danh sách loại sự kiện chung cho mọi bộ phận; bộ phận được thêm loại riêng, loại riêng chỉ bộ phận đó thấy.
     - **3.2 người dùng xác nhận "đúng" (21/12/2026):** mỗi bộ phận có cách tính mặc định; từng thiết bị đổi được sang cách khác.

## Ghi nhận từ 2 phiếu BEO mẫu người dùng gửi (21/12/2026)

Không lưu file BEO vào repo (có tên khách thật). Chỉ ghi cách trình bày:
- **Thực đơn (ô 14):** mỗi set ghi một dòng đầu kèm số khách, ví dụ "Set Menu Mặn - Portion (x473 KHÁCH)", "Set Menu Chay - Portion (x08 khách)", "SET MENU MẶN X 500". Các món cách nhau bằng dòng `**`; mỗi món có tên tiếng Anh và tiếng Việt; một dòng có thể gộp 2 món bằng " - " (ví dụ "Bò Hầm Xốt Tiêu - Bánh Mì"). Tên món khác nhau giữa các tiệc.
- **Thức uống (ô 16):** chữ tự do, ví dụ "Nước ngọt, nước tinh khiết, bia … lon 330ml trong 2,5h", "Phục vụ bằng lon. Khui lon tại bàn", "Phục vụ bia bằng jug".
- **Sắp xếp (ô 18):** có số bàn và số khách mỗi bàn, ví dụ "Set up 47 bàn tròn (44 bàn chính thức, 03 bàn dự phòng) - 11 khách/bàn", "Set up 50 bàn chính thức, 03 bàn dự phòng (bàn/10 khách)".
- **Hình thức phục vụ (ô 20):** ví dụ "Dinner - Portion" (chia phần từng khách), "Phục vụ chia món tại bàn".
- **Số khách:** khách đảm bảo có thể ghi kèm "(473 khách Mặn + 08 khách Chay)".
- **Người dùng chọn (21/12/2026):**
  - 4a: Bếp tính theo **bảng từ khóa món**; mỗi từ khóa gắn một hoặc nhiều dụng cụ và số lượng (ví dụ "Súp" → chén súp + muỗng + dĩa lót; "Chè", "Kem" → chén tráng miệng; "Bánh Mì" → dĩa bánh mì). Món trong thực đơn chứa từ khóa thì cộng dụng cụ tương ứng.
  - 5a: hình thức phục vụ (ô 20) ảnh hưởng cách tính: "Portion" tính theo khách; "chia món tại bàn" thì món chia tính theo bàn, chén cá nhân vẫn tính theo khách.
  - 6a: số bàn đọc từ ô 18 Sắp xếp, gồm cả bàn dự phòng (ví dụ 47 = 44 chính thức + 03 dự phòng).
  - 7a: phần Chay tính riêng theo số khách chay (ví dụ x08).

## Còn mở từ trước

- **Nút thu gọn (người dùng chọn 21/12/2026: "có. dạng bảng đều thu gọn hết", tức 2c):** mọi khung dạng bảng trong thẻ Cài đặt CHECKS-CC-DC (Danh mục thiết bị, Thông số tiêu chuẩn, Sảnh – số line, và các bảng mới của task này) có nút **Ẩn ▴ / Hiện ▾**; mở trang thì **thu gọn hết**.

## Yêu cầu áp toàn app: nút Lưu và nút đồng bộ (người dùng nêu 21/12/2026)

Hai mục này không riêng CHECKS-CC-DC, nhưng người dùng yêu cầu ghi vào task này.

- **Nút sáng/mờ (người dùng chọn 2b):** mọi nút **"Lưu"** trong toàn app chỉ **sáng khi có thay đổi** so với dữ liệu đã lưu. Chưa thay đổi gì thì nút **mờ**, giống các nút đang mờ hiện nay.
- **Nút đồng bộ (người dùng trả lời câu 1: "các nút có cơ chế đồng bộ"; câu 3: "c đồng bộ app, đồng bộ sheet"):** mọi nút có cơ chế đồng bộ đổi tên để rõ chiều:
  - **"Đồng bộ app"** = lấy dữ liệu từ Google Sheet vào app. *(Người dùng xác nhận "đúng" 21/12/2026.)*
  - **"Đồng bộ sheet"** = ghi dữ liệu từ app lên Google Sheet. *(Người dùng xác nhận "đúng" 21/12/2026.)*
  - Các nút tìm thấy trong code (21/12/2026), cần rà lại đủ khi viết code:
    - QUẢN TRỊ → Nguồn dữ liệu, nút "Đồng bộ" mỗi dòng nguồn và nút "Đồng bộ" trong hộp xem trước: chiều Sheet → app (`src/components/settings/nguon_du_lieu/hang_nguon.rs`, `src/components/sheet_sync_modal.rs`).
    - Cài đặt Sửa chữa, nút "Đồng bộ ngay": chạy **cả hai chiều** (ghi thay đổi lên Sheet, nhập dòng mới từ Sheet, tải ảnh lên Drive) (`src/sua_chua/settings.rs`). **Người dùng chọn 2a (21/12/2026):** tách thành 2 nút "Đồng bộ app" và "Đồng bộ sheet".
- **Mở rộng (người dùng nêu 21/12/2026): "tất cả các nút không tự sáng. chỉ sáng khi có nội dung mới, thay đổi".** Áp cho mọi nút, không chỉ nút Lưu: nút chỉ sáng khi có nội dung mới hoặc thay đổi; không có thì mờ.
  - Với nút đồng bộ, Claude hiểu: "Đồng bộ app" sáng khi Sheet có dữ liệu mới/khác so với app; "Đồng bộ sheet" sáng khi app có thay đổi chưa ghi lên Sheet. *(Người dùng xác nhận "đúng" 21/12/2026.)*
  - **Người dùng chọn 2c (21/12/2026):** thêm nút nhỏ **"Kiểm tra"** cạnh nút đồng bộ; bấm thì app mới đọc Sheet để so. Trước khi bấm, **cả 2 nút** "Đồng bộ app" và "Đồng bộ sheet" đều mờ (người dùng chọn b, 21/12/2026).
  - **Tên nút (người dùng chọn 21/12/2026, nguyên văn: "thì kiểm tra kết nối và kiểm tra dữ liệu"):** nút cũ giữ tên **"Kiểm tra kết nối"**; nút mới tên **"Kiểm tra dữ liệu"**, dùng ở mọi chỗ có nút đồng bộ.
  - **Vị trí nút "Kiểm tra dữ liệu" (Claude chọn, người dùng đồng ý 21/12/2026):**
    - QUẢN TRỊ → Nguồn dữ liệu: ở cột nút của mỗi hàng nguồn, ngay sau "Kiểm tra kết nối", trước "Đồng bộ app". Kết quả kiểm tra ("Sheet có N dòng mới, N dòng khác app…" hoặc "Không có gì mới") hiện ở cột trạng thái của hàng. Nguồn ở đây chỉ một chiều (Sheet → app) nên chỉ có nút "Đồng bộ app".
    - Cài đặt Sửa chữa: một khung viền ngay sau "Kiểm tra kết nối", chứa 3 nút "Kiểm tra dữ liệu" · "Đồng bộ app" · "Đồng bộ sheet"; kết quả hiện dưới hàng nút.
- **Bảng từ khóa thức uống (Claude đề xuất, người dùng đồng ý 21/12/2026):** F&B tính ly theo bảng từ khóa thức uống giống bảng từ khóa món (từ khóa trong ô 16 → loại ly + số lượng mỗi khách hoặc mỗi bàn).

## Điểm tự chọn khi viết code (người dùng đồng ý cả 18 điểm, 21/12/2026)

Người dùng trả lời: điểm 18 "Đồng ý", điểm 17 "Đồng ý", điểm 1–16 "đồng ý cả 16 điểm" (21/12/2026).

Các điểm dưới đây yêu cầu chưa nói rõ, Claude tự chọn khi viết code. Người dùng xem và báo nếu muốn đổi. Hai điểm đã được người dùng đồng ý ghi ở trên (bảng từ khóa thức uống; vị trí nút "Kiểm tra dữ liệu").

**L025 (mã bộ phận KT)** — `src/event_visual/server/ccdc/bo_phan_kt.rs`, `src/event_visual/mod.rs` (cửa `khoi_dong`), `src/main.rs`, `src/server/databases/checks.rs`, `src/components/settings/nguon_du_lieu/cai_dat/nhom_du_lieu/mod.rs`
1. Sửa bằng Rust lúc app khởi động (sau khi chạy migration), không bằng file SQL, vì bảng bộ phận ở database chính còn nhóm Kho CC-DC có thể ở database phụ. Mở thêm cửa thứ sáu `event_visual::khoi_dong` cho `main.rs` gọi.
2. Chỉ xét bộ phận đang dùng (`is_active`). Không tìm thấy hoặc thấy nhiều hơn một bộ phận tên "Kỹ thuật": không đổi, câu báo hiện ở mục D (nhóm dữ liệu Kho CC-DC). Đã đổi rồi thì lần khởi động sau không làm gì.
3. Ghi nhật ký thay đổi với người làm để trống (hệ thống tự sửa).

**Thu gọn khung (2c)** — `src/event_visual/giao_dien/ccdc/cai_dat/mod.rs`, `chung.rs`
4. Trạng thái Ẩn/Hiện của từng khung giữ nguyên khi bấm Lưu (trang tải lại dữ liệu); bấm "+ Thêm" ở khung đang thu gọn thì khung tự mở.

**Cách tính theo bộ phận (3, 4a–7a)** — `migrations_nhom/kho_cc_dc/0002_cach_tinh_theo_bo_phan.sql`, `migrations_nhom/tiec/0003_o_beo_bep_fb.sql`, `crates/beo-parser/src/parse.rs`, `src/event_visual/server/ccdc/` (`tinh.rs`, `doc_beo.rs`, `du_lieu.rs`, `mod.rs`), `src/event_visual/api/ccdc.rs`, `src/event_visual/giao_dien/ccdc/cai_dat/` (`loai_su_kien.rs`, `cach_tinh.rs`, `tu_khoa.rs`, `tieu_chuan.rs`)
5. Loại sự kiện chung: chỉ Admin thêm/sửa/xóa; loại riêng: người được sửa bộ phận đó. Lần cập nhật đầu, các loại đã có trong bảng tiêu chuẩn tự thành loại chung.
6. Bảng tiêu chuẩn: ô Loại thành ô chọn trong danh sách loại; lưu loại không có trong danh sách bị từ chối. Đổi tên loại thì tự đổi theo ở bảng tiêu chuẩn và bảng hệ số; xóa loại đang được dùng bị từ chối.
7. Một bộ lọc bộ phận dùng chung cho các khung theo bộ phận (loại sự kiện, cách tính, hệ số, tiêu chuẩn, từ khóa).
8. Hệ số (cách theo khách, theo bàn): mỗi thiết bị một hệ số cho "Mọi loại", có thể thêm hệ số riêng từng loại sự kiện; loại riêng được ưu tiên. Kết quả làm tròn lên.
9. Số bàn: đọc tổng số bàn ô 18 (gồm dự phòng); ô 18 không ghi số bàn thì lấy số khách ÷ số khách mỗi bàn (làm tròn lên); không có cả hai thì báo "thiếu số bàn".
10. Thực đơn: dòng đầu mỗi set ("Set Menu …", "SET MENU …") kèm số khách lấy đúng số ghi trên thực đơn; set không ghi số khách = phần khách còn lại. Số bàn của mỗi set chia theo tỷ lệ khách, làm tròn lên. Món tách bằng dòng `**`; mỗi từ khóa chỉ đếm 1 lần trong một món; so cụm từ trọn vẹn, bỏ dấu, không phân biệt hoa thường.
11. Dụng cụ của từ khóa món ghi số lượng mỗi khách; đánh dấu "Món chia" thì khi BEO ghi "chia món tại bàn" tính theo bàn. Từ khóa thức uống: mỗi từ khóa tính 1 lần cho cả tiệc; đánh dấu "Theo bàn" thì luôn nhân số bàn, không thì nhân số khách.
12. Thiết bị không tính theo tiêu chuẩn vẫn cộng dự phòng % của dòng tiêu chuẩn khớp (nếu có). Tấm sân khấu vẫn đi với bảng tiêu chuẩn như cũ. Bảng tiêu chuẩn chỉ hiện cột cho thiết bị tính theo tiêu chuẩn.
13. Xóa thiết bị đang là dụng cụ của một từ khóa bị từ chối (báo từ khóa nào đang dùng).
14. BEO đã nhập trước bản cập nhật chưa có ô 14/16/18/20: app tự đọc lại từ PDF đã lưu lúc khởi động (L030, 22/12/2026); ô nào vẫn không đọc được thì báo "BEO chưa có …". Ô 14 nằm ở cột phải thì đọc tới nhãn "GHI CHÚ"; ô 20 tìm theo nhãn "HÌNH THỨC". [Chưa xác minh trên BEO thật.]

**Nút đồng bộ (5b)** — `src/components/settings/nguon_du_lieu/hang_nguon.rs`, `src/components/sheet_sync_modal.rs`, `src/api/sheet_sync.rs`, `src/sua_chua/settings.rs`, `src/sua_chua/api.rs`, `src/sua_chua/server/sync.rs`, `src/sua_chua/server/service.rs`
15. Sửa chữa: "Đồng bộ app" chỉ nhập dòng mới từ Sheet, nhưng vẫn có thể thêm tiêu đề cột còn thiếu và ghi mã yêu cầu vào chính dòng vừa nhập (để lần sau không nhập trùng). "App có thay đổi chưa ghi" gồm cả ảnh chờ tải lên Drive. Tự đồng bộ theo lịch vẫn chạy cả hai chiều.
16. Nguồn dữ liệu: "Sheet có dữ liệu mới/khác" = có dòng mới hoặc dòng khác app; với lịch Banquet tính cả dòng app có mà Sheet không còn. Hộp xem trước "Đồng bộ app" chỉ sáng nút xác nhận khi có thay đổi. Ở Sửa chữa, đồng bộ xong thì kết quả kiểm tra bị xóa, hai nút mờ lại cho tới lần kiểm tra sau.

**Nút sáng khi có thay đổi (5a)** — các form trong `src/components/settings/`, `src/ho_so/settings.rs`, `src/pages/bao_tri/thiet_bi/form_thiet_bi.rs`, `src/sua_chua/giao_dien/`, `src/components/dat_mat_khau_lan_dau.rs`
17. **(Người dùng "Đồng ý" 21/12/2026.)** Form sửa: nút Lưu sáng khi có ô khác giá trị đã lưu. Form thêm mới: sáng khi ô bắt buộc (tên, mã, địa chỉ…) đã có nội dung. Đổi mật khẩu: sáng khi đủ các ô. "Lưu ghi chú": sáng khi ô ghi chú có chữ. "Gửi yêu cầu" sửa chữa: sáng khi đã chọn hạng mục hoặc nhập mô tả (các lỗi còn lại vẫn báo bằng chữ khi bấm). Mật khẩu hộp thư: gõ mật khẩu mới tính là thay đổi.
18. **(Người dùng "Đồng ý" 21/12/2026.)** Không đổi các nút hành động không lưu nội dung (Xóa, Khóa, Nhận sửa, Quét mail, công tắc, Xác nhận/Từ chối…), và form "Thêm" của Lịch sử bảo trì / Lịch sử sửa chữa (đã có ngày điền sẵn, ô bắt buộc báo lỗi bằng chữ).

> 🔒 **CHỐT L025:** đổi mã KT sang bộ phận "Kỹ thuật" lúc khởi động · `src/event_visual/server/ccdc/bo_phan_kt.rs`, commit 4f802c7
> 🔒 **CHỐT Thu gọn khung (2c):** nút Ẩn ▴ / Hiện ▾, mở trang thu gọn hết · `src/event_visual/giao_dien/ccdc/cai_dat/`, commit f3b98d6
> 🔒 **CHỐT Cách tính theo bộ phận (3, 4a–7a, từ khóa thức uống):** · `migrations_nhom/kho_cc_dc/0002_cach_tinh_theo_bo_phan.sql`, `src/event_visual/server/ccdc/`, commit 64db27b
> 🔒 **CHỐT Nút đồng bộ (5b, Kiểm tra dữ liệu):** · `src/components/settings/nguon_du_lieu/hang_nguon.rs`, `src/sua_chua/settings.rs`, commit 6aff5c3
> 🔒 **CHỐT Nút sáng khi có thay đổi (5a):** · các form Lưu/Thêm, commit b8ce292
> 🔒 **CHỐT 18 điểm tự chọn task CHECKS-CC-DC Cài đặt (21/12/2026):** người dùng đồng ý · `docs/giao-dien/task-ccdc-cai-dat.md`, merge bc76473

## Ô 13 Nhóm thiết bị và nối "Có trong kho" (người dùng chọn 22/12/2026: "Đồng ý đề xuất" = 1a 2b 3a 4a)

- **1a:** Nhóm thiết bị dùng chung Nhóm thiết bị của Danh sách thiết bị (ÂM THANH, ÁNH SÁNG…), không có danh sách nhóm riêng.
- **2b:** "Từ khóa BEO, ô BEO" của nhóm để sau. **CHỐT 4a (24/12/2026):** nhóm có từ khóa thì khi ô Kỹ thuật (O22) và ô Biểu ngữ & phông màn (O26) không có từ khóa nào của nhóm, tiệc đó không tính thiết bị của nhóm; nhóm không có từ khóa tính như cũ. Lần này: tên nhóm, đổi phần `CH` trong mã thiết bị theo nhóm (theo quy tắc đổi mã, admin xác nhận), kiểu đếm A/B.
- **3a:** Kiểu đếm A/B đặt theo nhóm (mỗi nhóm một kiểu).
- **4a:** "Có trong kho" của thiết bị kiểu B tự đếm số thiết bị trong Danh sách thiết bị cùng nhóm và cùng tên, không tính cái đã ngưng sử dụng hoặc đã xóa. Kiểu A vẫn nhập tay.

**Đã viết code (22/12/2026, nhánh `ccdc-o13-nhom`).** Điểm Claude tự chọn khi viết code (chờ người dùng duyệt):
1. **Gán thiết bị vào nhóm ngay trong ô 13** (Danh mục thiết bị không thêm cột): mỗi dòng nhóm có các thẻ tên thiết bị (bấm × để bỏ) và ô chọn "+ Thêm thiết bị" (chỉ liệt kê thiết bị chưa có nhóm). Một thiết bị chỉ thuộc một nhóm.
2. Ô 13 hiện **mọi nhóm của Danh sách thiết bị**, đọc ở database đang giữ nhóm dữ liệu Danh sách thiết bị (có thể khác database Kho CC-DC; đọc riêng rồi ghép trong app). Cài đặt của nhóm (mã, kiểu đếm) lưu ở database Kho CC-DC, bảng `ccdc_nhom`, nối bằng mã ẩn của nhóm (không khóa ngoại). Nhóm chưa lưu lần nào: mã đặt sẵn, kiểu B.
3. **Mã nhóm đặt sẵn:** chữ cái đầu mỗi chữ (ÂM THANH → AT, ÁNH SÁNG → AS); tên một chữ lấy 2 chữ cái đầu (ĐIỆN → DI); ra đúng "CH" thì thành CH2. Sửa được: 1–8 chữ hoặc số, app tự bỏ dấu, viết hoa; "CH" để dành cho thiết bị chưa có nhóm. Mã trùng nhóm khác: ô hiện "Trùng mã", bấm Lưu bị từ chối và nêu nhóm trùng (5b).
4. **Quyền:** mã nhóm và kiểu đếm dùng chung mọi bộ phận (như bảng Sảnh) → admin hoặc người sửa được bộ phận mình. Đưa / bỏ thiết bị khỏi nhóm: chỉ thiết bị của bộ phận người đó sửa được. Xác nhận đổi ID: chỉ admin.
5. **Đổi nhóm hoặc mã nhóm có hiệu lực ngay** cho kiểu đếm và Có trong kho; **riêng ID chờ admin xác nhận**: khung "ID chờ admin xác nhận" ở cuối ô 13 liệt kê từng ID cũ → mới; admin tích từng ID (có nút "Chọn hết") rồi bấm "Xác nhận đổi ID"; người khác chỉ xem. Đây là chỗ duy nhất giao diện hiện ID (để xác nhận từng ID theo quy tắc đổi mã 2b).
6. ID mới giữ bộ phận, phần tên và 5 số, chỉ thay phần nhóm (KT-CH-LF-00001 → KT-AT-LF-00001); ID đó đã có thì lấy số tiếp theo. Bỏ thiết bị khỏi nhóm thì ID chờ về `CH` (cũng cần admin xác nhận). Nhóm bị xóa khỏi Danh sách thiết bị: ID giữ nguyên.
7. **Có trong kho tự đếm:** so tên bằng hàm bỏ dấu dùng chung của Lịch tiệc (`matching::fold`: bỏ dấu, không phân biệt hoa thường, ký tự không phải chữ/số coi như khoảng trắng, gộp khoảng trắng thừa). Không khớp thiết bị nào → 0. Ô ở Danh mục khóa, rê chuột hiện giải thích. Số nhập tay cũ vẫn giữ trong database: nhóm đổi sang kiểu A thì ô hiện lại số nhập tay cũ.
8. Thẻ "Số lượng thiết bị dùng cho tiệc", file Excel và PDF dùng số tự đếm. Đếm bằng một câu lệnh gộp theo nhóm + tên cho mọi nhóm cần đếm (không gọi database từng dòng).
9. Khung ô 13 đặt ngay sau Danh mục thiết bị, có nút Ẩn ▴ / Hiện ▾ (mở trang thu gọn); nút "Lưu" sáng khi có thay đổi; "Xác nhận đổi ID" sáng khi đã tích ít nhất một ID.
10. Cột cũ `ccdc_thiet_bi.kieu_dem` không dùng nữa (kiểu đếm lấy theo nhóm), giữ cột, không xóa.
11. Tấm sân khấu / catwalk cũng đưa vào nhóm được (không chặn).
12. Điện thoại: mỗi nhóm xếp 2 hàng (tên · mã · kiểu đếm, rồi thiết bị trong nhóm), không có hàng tiêu đề cột. (Bản điện thoại chung của CHECKS-CC-DC: xong 23/12/2026, xem `lich-tiec.md`.)

> 🔒 **CHỐT ô 13 + Có trong kho (1a 2b 3a 4a, 22/12/2026):** nhóm = Nhóm thiết bị của Danh sách thiết bị, kiểu đếm A/B theo nhóm, Có trong kho kiểu B tự đếm (cùng nhóm + tên, bỏ ngưng/xóa), đổi phần nhóm trong ID chỉ khi admin xác nhận; 12 điểm tự chọn ở trên chờ người dùng duyệt · `migrations_nhom/kho_cc_dc/0003_nhom_thiet_bi.sql`, `src/event_visual/server/ccdc/nhom.rs`, `src/event_visual/giao_dien/ccdc/cai_dat/nhom.rs`, commit 8375dfc, a322816

> 🔒 **CHỐT 12 điểm tự chọn ô 13 + Có trong kho (22/12/2026):** người dùng "Ok" — đồng ý cả 12 điểm · merge 9d2d652

## Từ khóa BEO của nhóm (CHỐT 4a, 24/12/2026)

> 🔒 **CHỐT 4a:** nhóm có từ khóa mà ô O22 Kỹ thuật và O26 Biểu ngữ & phông màn của phiếu không có từ khóa nào thì tiệc đó không tính thiết bị của nhóm; nhóm không có từ khóa tính như cũ · `migrations_nhom/kho_cc_dc/0004_tu_khoa_beo.sql`, `src/event_visual/server/ccdc/{nhom,tinh}.rs`

Điểm Claude tự chọn khi viết code (đã báo người dùng 2–6 và cách so khớp; người dùng cho merge 24/12/2026):
1. Từ khóa nhập ở ô 13, một ô mỗi nhóm, cách nhau dấu phẩy; tối đa 50 từ khóa, mỗi từ khóa 60 ký tự; từ trùng (so bỏ dấu) tự gộp.
2. So khớp bỏ dấu, không phân biệt hoa thường, đúng nguyên cụm từ ("loa" không khớp "loan"), cùng hàm với từ khóa món / thức uống.
3. Tiệc không tính thì ô số là 0 (không phải "Chưa đủ dữ liệu"). Bộ phận mà mọi thiết bị đều không tính thì không báo thiếu tiêu chuẩn cho tiệc đó.
4. Phiếu để trống cả hai ô: coi là không có từ khóa, nên không tính nhóm có từ khóa.
5. Tấm sân khấu / catwalk nằm trong nhóm có từ khóa cũng theo quy tắc này.
6. Người sửa được mã nhóm, kiểu đếm thì sửa được từ khóa.
