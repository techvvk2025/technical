# TIẾN ĐỘ VÀ BÀN GIAO (đọc file này đầu tiên)

> Mục đích: người mới (hoặc AI mới) đọc trong vài phút là biết **đã làm gì, đang làm gì, làm gì tiếp**, không làm trùng.
> **Quy tắc:** xong mỗi phần (merge vào `main`) hoặc người dùng trả lời một câu hỏi → **cập nhật file này ngay** (mục 1–4), ghi ngày và commit. Không xóa dòng cũ ở mục 5; chỉ chuyển việc từ mục 2/3 xuống mục 5.

**Cập nhật lần cuối:** 24/12/2026 (xem commit mới nhất của `main`).

> **Chế độ tự làm (anh yêu cầu 22/12/2026):** "Task có sẵn, em tự lên lịch làm. Xong phần nào tự làm tiếp cho đến khi hoàn thành; hết token thì khi có lại tự chạy. Chỉ hỏi anh khi cần anh chốt." → Làm lần lượt mục 3 (nhóm D trước); việc cần chốt thì ghi câu hỏi (có đề xuất) vào mục 4 rồi chuyển việc khác. Có lịch kiểm tra tự động 2 giờ/lần trong phiên Claude Code đang làm.

## 0. Đọc theo thứ tự này

(`CLAUDE.md` ở thư mục gốc trỏ về đây; Claude Code tự đọc file đó khi mở repo.)

1. File này.
2. `docs/quy-trinh-repo.md`: quy tắc bắt buộc (phần đầu file, mục 5.1 tối ưu code, mục 7 cách làm việc với người dùng).
3. `read.md`: kiến trúc code (mục 1–12) và **Nhật ký lỗi** (L001…; trạng thái từng lỗi).
4. `docs/giao-dien/<ứng dụng>.md`: giao diện đã chốt của ứng dụng sắp làm (mục "Khác biệt với code" = việc còn phải làm).

## 1. Trạng thái hiện tại

| Mục | Trạng thái |
|---|---|
| Repo dev `techvvk2025/technical-dev`, nhánh `main` | Mới nhất, mọi việc đã xong đều ở đây |
| Repo deploy `techvvk2025/technical`, nhánh `main` | `ac55a36` — **build Render lỗi hết RAM (L029)**. Bản sửa (`eabe8c4`, cờ `erase_components` trong `Dockerfile`) đã ở dev, **chờ người dùng đẩy sang deploy** (4 lệnh ở `docs/quy-trinh-repo.md` mục 3) |
| Render | Đang chạy bản cũ `ed2fbc1` cho tới khi build mới thành công |

## 2. Đang làm

| Việc | Ở đâu | Trạng thái |
|---|---|---|
| Danh sách thiết bị: rê chuột xem ảnh, bấm cả dòng mở chi tiết; ảnh thiết bị; menu "Cài đặt"; Tổng quan mở trước; bong bóng khi có tính năng mới (người dùng yêu cầu 24/12/2026) | nhánh `thiet-bi-anh` | Xong code và ảnh. Test 24/12/2026: 794 đạt, 0 hỏng, 5 bỏ qua. **Chờ người dùng đồng ý merge** |
| Năng Lượng: thêm ngày, sửa số liệu, ghi lên Google Sheet (người dùng yêu cầu 24/12/2026) | nhánh `nang-luong-nhap` (gồm `thiet-bi-anh`, `dlc-hoan-thanh`, `tool-qr`, `thiet-bi-sua`) | Xong code. Test 24/12/2026: 822 đạt, 0 hỏng, 5 bỏ qua; chạy thử thêm, sửa, duyệt trên app với Google Sheet giả có công thức, máy tính và khung iPhone. Chưa thử với Google Sheet thật. **Chờ người dùng xem ảnh và đồng ý merge** |
| Sửa thiết bị ngay trong danh sách; ô Mã QR ở Chi tiết thiết bị (người dùng yêu cầu 24/12/2026) | nhánh `thiet-bi-sua` (gồm cả `dlc-hoan-thanh`, `tool-qr`) | Xong code, đã chạy thử trên app. **Chờ người dùng xem ảnh** (merge chung ở dòng Năng Lượng) |
| Dữ liệu chung: nguồn Hai chiều, thêm / sửa / xóa mục, xử lý mã trùng, khôi phục (người dùng: "ưu tiên hoàn thành", 24/12/2026) | nhánh `dlc-hoan-thanh` (từ `thiet-bi-anh`) | Xong code. Test 24/12/2026: 800 đạt, 0 hỏng, 5 bỏ qua; đã chạy thử trên app với Google Sheet giả. **Chờ người dùng xem ảnh và đồng ý merge.** Chưa thử với Google Sheet thật |
| **Tạo mã QR code, đợt 1** | nhánh `tool-qr` | Đã viết và kiểm: mẫu, danh sách mã, in tem, tải ảnh, lịch sử, quét mã (24/12/2026). Chờ người dùng xem ảnh, duyệt 13 điểm tự chọn, trả lời 3 câu hỏi (`tool-ho-tro.md` mục "code đợt 1") rồi merge. Còn: Form tự tạo. Merge cùng nhánh `xem-thu` thì đọc `read.md` mục 9r |
| **Dữ liệu chung đợt 2, đợt 3** | nhánh `dlc-dot2` | Đợt 1 đã merge (mục 5). Đợt 2 phần 1 (So sánh nguồn, Lịch sử) đã viết và kiểm, chờ người dùng xem ảnh rồi merge. Phần 2 (Xử lý mã trùng, Khôi phục) chờ chốt cách chạy. **Chuyển đổi dữ liệu (23/12/2026):** đã viết đủ máy chủ và giao diện (4 bước, Lịch sử, Trả lại như cũ, hướng dẫn lấy khóa); kiểm thử đạt 792/792, người dùng xem ảnh và đồng ý merge 23/12/2026, đã vào `main`; chưa thử với Google Sheet thật. RAM dựng bản release: 5.913 MB (trước tool này 5.140 MB, trần 7 GB); phần sau phải để ý giảm. |

## 3. Việc tiếp theo (thứ tự người dùng đồng ý 22/12/2026)

Nhóm **D — code còn khác bản vẽ đã chốt** (đã có quyết định trong docs → làm luôn, không hỏi lại). Danh sách đã kiểm bằng ảnh chụp app bản `bc76473` (21/12/2026):

1. **Lịch tiệc + CHECKS-CC-DC** — giao diện theo bản vẽ xong (mục 5). CHECKS-CC-DC bản điện thoại xong (mục 5). Còn: từ khóa BEO, ô BEO của nhóm (2b, để sau).
2. **Hồ sơ** — nhóm D, trang Hướng dẫn vận hành và phần giao diện còn lại xong (mục 5).
3. **MAINTENANCE REQUIRED / Sửa chữa** (`sua-chua.md` mục 4): 7 câu chốt + form một ô xong 22/12/2026 (mục 5). Xuất Excel / CSV xong (mục 5). Quyền tách riêng QT14, E5 xong (mục 5). Mục con menu xong. Còn: các câu hỏi ở cuối `sua-chua.md`.
4. **Bảo trì** (`bao-tri.md` mục 5): xong bộ lọc có điều kiện, bỏ nhập CSV, ô ngày chung (mục 5). Xóa dòng trên Sheet sau khi Admin duyệt (B6, B7) xong (mục 5).

Nhóm **C — chưa có code, phải hỏi kỹ từng phần trước khi viết**: Bảo trì màn hình Bổ sung thông tin · Quản trị › Dữ liệu chung đợt 2, 3 · Tool hỗ trợ QR: Form tự tạo (đợt 1 đã viết, mục 2).

## 4. Chờ người dùng (không nhắc lại trong chat; chỉ ghi ở đây)

- Đẩy dev `main` sang repo deploy và kiểm tra Render (mục 1).
- Xác nhận các lỗi "Đã sửa, chờ người dùng xác nhận" trong `read.md`: L005, L007–L022, L025–L041. L006 chờ thử chạy local. L023 (Google 403) chờ kiểm chia sẻ Sheet/Drive; L024 (ExclusiveLock) chờ xem `DATABASE_URL` trên Render có `-pooler` không.
- Duyệt 11 điểm tự chọn Năng Lượng (`nang-luong.md`, đầu file).
- Duyệt 7 điểm tự chọn và bổ sung 5 phần để trống của ghi ngược Sheet (`quan-tri.md` mục 1).
- Ghi ngược Sheet cần Service Account có quyền **Người chỉnh sửa** ở Sheet Danh sách thiết bị và Lịch sử bảo trì.
- Năng Lượng G5: cách tính "Điều kiện kiểm tra", tên cột "Chỉ số điện tòa nhà".
- Bảo vệ khóa JSON trong repo (so nhánh cũ `banquet-source-in-settings`): (6) `classify` coi lỗi HTML 400 là `BadRange` (`src/server/sheets.rs`); (7) `.dockerignore` thêm `secrets`, `google-sa*.json`, `*service-account*.json`; (8) `.gitignore` thêm `*service-account*.json`. Người dùng chưa chọn.
- So các nhánh cũ chưa merge với `main` (23/12/2026): `check-thiet-bi` đã có đủ trong `main`; `fix-segmented-wrap` bỏ; `fix-plan-filters-clone` không cần nữa; `task-104-sheet-sources-ui` còn đoạn README hướng dẫn khóa JSON và mẫu `.env.example` chưa có trong `main` (lỗi HTML 400 trùng ý (6)); `banquet-source-in-settings` còn 3 ý (6)–(8) ở trên.

- Duyệt 4 điểm tự chọn form Bảo trì thiết bị (`bao-tri.md`, 23/12/2026).
- Duyệt 5 điểm tự chọn Tổng quan Lịch tiệc (`tong-quan.md` mục 4, 23/12/2026).
- Duyệt 9 điểm tự chọn Hồ sơ (`ho-so.md` mục 4).
- Duyệt 3 điểm tự chọn Lịch tuần, Mô phỏng (`lich-tiec.md` mục 4, ngày 22/12/2026).
- Duyệt điểm tự chọn Hướng dẫn vận hành (15 điểm, `ho-so.md` mục 2 "Hướng dẫn vận hành").
- Duyệt điểm tự chọn biểu đồ Tổng quan Bảo trì (`tong-quan.md`, dưới "Hoàn thành theo tuần").
- Duyệt điểm tự chọn khung ảnh dùng chung (12 điểm, `read.md` mục 9n "Điểm tự chọn").
- **Sửa chữa:** còn chờ:
  1. Nhãn "Chờ nhà thầu" trên thẻ: đề xuất giữ.
  2. Duyệt điểm tự chọn Sửa chữa (`sua-chua.md` mục 4, các dòng "Điểm tự chọn" ngày 22/12/2026 và "Cách nhận dòng").
- Duyệt 3 điểm tự chọn nút Xuất của Sửa chữa (`sua-chua.md`, câu 7).
- Duyệt 3 điểm tự chọn tách quyền Sửa chữa (`sua-chua.md`, câu 4).
- Duyệt 3 điểm tự chọn CHECKS-CC-DC bản điện thoại (`lich-tiec.md`).
- Duyệt 6 điểm tự chọn ô "Cần xử lý hôm nay" (`tong-quan.md`).
- Duyệt 13 điểm tự chọn và trả lời 3 câu hỏi của Tạo mã QR code (`tool-ho-tro.md`, mục "code đợt 1", 24/12/2026).

## 5. Đã xong gần đây (để không làm trùng)

| Ngày | Việc | Commit (dev `main`) |
|---|---|---|
| 21/12 | Trình xem file trong app (PDF, ảnh, Word, Excel), L005 | merge `cb610b0` |
| 21/12 | CHECKS-CC-DC Cài đặt: cách tính theo bộ phận, nút đồng bộ (Kiểm tra dữ liệu, Đồng bộ app, Đồng bộ Sheet), L025 | merge `bc76473` |
| 21/12 | Bảng mã ô BEO O01–O28 (`docs/giao-dien/beo-o.md`) + kết quả chọn | `cfe7666`, `4a53d22`, `cf87079` |
| 22/12 | BEO O13 "Cụ thể": số khách set mặn/chay cho CHECKS-CC-DC (không đổi logic quét mail) | merge `b9359f2`, CHỐT `ac55a36` |
| 22/12 | L028: log chậm trên Render — chỉ là cảnh báo, không sửa code | `c23e845` |
| 22/12 | L029: Render build hết RAM → `Dockerfile` thêm `RUSTFLAGS="--cfg erase_components"` (~12,5 GB → ~4,7 GB) | `eabe8c4` |
| 22/12 | Quy tắc: tối ưu ngay khi viết code (`quy-trinh-repo.md` đầu file + mục 5.1); mục 7 cách làm việc | `0c2b0ad`, `274cac5`, `cf87079` |
| 22/12 | `docs/tien-do.md` (tiến độ, bàn giao) + `CLAUDE.md` (file đầu vào cho AI) | `3d2d5ad`, commit này |
| 22/12 | Lịch tiệc: bỏ glitch, bỏ chữ in hoa bằng CSS (font Be Vietnam Pro đã có từ TASK-132), Lịch tuần 1 cột | merge `b98db22` (650 test qua) |
| 22/12 | Chi tiết tiệc (máy tính): nút Mô phỏng lên hàng nút đầu trang; tên tiệc trên, hàng dưới quay lại · thứ ngày buổi; 6 ô 3 cột (điện thoại 2 cột). 655 test qua, ảnh máy tính + iPhone, người dùng duyệt | nhánh `lich-tiec-nut-mo-phong` (merge commit này) |
| 22/12 | CHECKS-CC-DC ô 13 Nhóm thiết bị (1a 2b 3a 4a): nhóm dùng chung Danh sách thiết bị, kiểu đếm A/B theo nhóm, Có trong kho kiểu B tự đếm, đổi phần nhóm trong ID chờ admin xác nhận; migration `kho_cc_dc/0003` | `8375dfc`, `a322816`, merge `9d2d652` (655 test qua) |
| 22/12 | Hồ sơ nhóm D: STT tự đánh, đổi tên nút "+ Thêm file / hồ sơ", bỏ chữ giải thích và dòng "tối đa … MB" (lỗi khi Lưu ghi rõ giới hạn), điện thoại ô chọn Thư mục hồ sơ; 6 điểm tự chọn ở `ho-so.md` mục 4 | `83f5eab`, merge `0bc1a41` (655 test qua) |
| 22/12 | Hồ sơ › Hướng dẫn vận hành: trang `/ho-so/huong-dan` (tab "HUONG DAN VAN HANH", thư mục Drive "Huong dan van hanh", nhóm lọc theo Nhóm thiết bị), cửa sổ Thêm hướng dẫn / + File, xem file bằng trình xem chung, menu Hồ sơ 2 mục; build release đo RAM đỉnh cả máy 5.129 MB (nền ~775 MB, còn dư ~2,9 GB so với 8 GB); 15 điểm tự chọn ở `ho-so.md` | `5af7b97`, merge `516daad` (668 test qua) |
| 22/12 | Bảo trì › Tổng quan: biểu đồ 1 cột chồng màu, kỳ tương lai xanh da trời. 673 test qua, ảnh máy tính + iPhone | nhánh `bao-tri-bieu-do` (merge commit này) |
| 22/12 | L030 CHECKS-CC-DC: app tự đọc lại PDF BEO đã lưu lúc khởi động (`beo_ban_doc`, `tiec/0005`), ô "Chưa đủ dữ liệu", đọc số khách ở ô cao, bỏ ký tự 0x00 trong PDF. 671 test qua; thử app với 3 BEO thật ở máy thử: đủ số khách, lần khởi động 2 không đọc lại | nhánh `beo-doc-lai-so-khach` (merge commit này) |
| 22/12 | Khung ảnh dùng chung `src/components/anh/` (chọn + nén 1600 px, dải ảnh, phóng to: máy tính rê chuột / bấm giữ / ✕ / Esc, điện thoại chạm / chạm ngoài / ✕); Sửa chữa (Báo sửa, Kết quả, Chi tiết, Thêm ảnh) chuyển sang dùng, ảnh không còn mở tab mới; Danh sách thiết bị, vật tư gắn sau khi có cột ảnh (cách gắn: `read.md` 9n). 669 test qua; kiểm hành vi bằng Playwright máy tính 1366px + iPhone 13 | `fe9f5d2`, merge `5b042ab` |
| 22/12 | Sửa chữa (`sua-chua.md` mục 4, phần đủ thông tin): bộ lọc Tháng/Quý + Năm; Báo sửa bỏ Khu vực, ô "Vị trí"; bỏ dòng "Tối đa N ảnh"; Kết quả 7 lựa chọn (đổi tên, bỏ Tiếp tục sửa, Không nhận phiếu này về Chờ xử lý, Cần bổ sung thông tin + Bổ sung thông tin, Đang theo dõi có thời hạn, hết hạn tự Hoàn thành); bỏ bước Xác nhận; nút chính trên thẻ + Duyệt hủy; Chi tiết tên hạng mục, chỉ nút Đóng. 669 test qua; ảnh Playwright máy tính 1366px + iPhone 13 | `b425f01`…`bde7b9d`, merge commit này |
| 22/12 | L034: đồng bộ Sửa chữa không tự thêm cột vào Sheet; thiếu cột thì dừng và báo tên cột. 681 test qua | nhánh `sua-chua-khong-them-cot` (merge commit này) |
| 22/12 | Sửa chữa: 7 câu chốt (quyền theo bộ phận, Thêm vật tư, Cập nhật nhà thầu, bộ phận kỹ thuật, giao / duyệt / trả lại, lỗi mới), form một ô, Nguồn dữ liệu + Đúng tên, L031–L033. 680 test qua; thử bằng Playwright máy tính 1366px + iPhone 13. Chưa đo RAM build release | `53b4a3b`, nhánh `sua-chua-chot-7` (merge commit này) |
| 22/12 | Sửa chữa: Sheet 15 cột không cần thêm cột (1c), nhận dòng theo nội dung; người báo và bộ phận họ thấy phiếu Đang theo dõi là "Đang sửa". Bảo trì: lọc có điều kiện ở hai trang Lịch sử, bỏ nhập CSV; ô ngày chung ở Quét mail và Thêm hồ sơ; Hồ sơ kiểm kết nối theo ô đang nhập (L031). Test đầy đủ 680 qua, 1 lỗi ở `security_audit` (danh sách còn tên hàm nhập CSV đã xóa), sửa danh sách và chạy lại file đó: qua. Thử bằng Playwright máy tính + iPhone; chưa thử Google thật | nhánh `bao-tri-loc-dieu-kien` (merge commit này) |
| 22/12 | Lịch tiệc: Lịch tuần theo bản vẽ (một hàng tiêu đề, xếp theo ngày, chỉ Hôm nay mở sẵn), Mô phỏng 2 cột, Khớp BEO, chữ thường, dọn `event-visual.css`. Hồ sơ: hàng tiêu đề gộp, bỏ chip và dòng đường dẫn, form điện thoại 2 cột, font chung. Thử bằng Playwright máy tính 1366px + iPhone 13 (Hồ sơ dùng dữ liệu giả ở trình duyệt). 681 test qua | nhánh `giao-dien-lt-hoso` (merge commit này) |
| 22/12 | Sửa chữa: nút Xuất Excel / CSV theo tab và bộ lọc, quyền `suachua.export`. 682 test qua; tải thử bằng Admin, bộ phận Bếp, Bar ở máy tính và iPhone 13 (dữ liệu giả) | nhánh `sua-chua-xuat` (merge commit này) |
| 22/12 | Sửa chữa: tách quyền Nhận sửa, Chi tiết, 7 dòng Kết quả (QT14, E5), chép quyền cũ (`0037`). Thử tắt từng quyền bằng tài khoản Người quản trị kỹ thuật (dữ liệu giả) | nhánh `sua-chua-tach-quyen` (merge commit này) |
| 23/12 | CHECKS-CC-DC bản điện thoại (cả 2 thẻ), thanh dưới tự cuộn tới tab đang mở. Chụp thử iPhone 13 giả lập, dữ liệu giả | nhánh `ccdc-dien-thoai` |
| 23/12 | Trang Tổng quan của MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ + mục menu; bảng 5 dòng ghi tổng số thật. 691 test qua; thử 4 tài khoản, máy tính 1366px + iPhone 13 giả lập, dữ liệu giả (Hồ sơ: số giả ở trình duyệt). Chưa thử Google thật, Render | nhánh `tong-quan-3-ung-dung` (merge commit này) |
| 23/12 | Trang chủ: ô "Cần xử lý hôm nay" + trang cài đặt `/settings/can-xu-ly` (chỉ Admin), migration `0038`. 697 test qua; thử 4 tài khoản, máy tính 1366px + iPhone 13 giả lập, dữ liệu giả: lưu, đọc lại, bỏ hết ô tick. Chưa thử Google thật, Render | nhánh `can-xu-ly-hom-nay` (merge commit này) |
| 23/12 | Ứng dụng Năng Lượng: đồng bộ 4 Sheet (chỉ đọc), Tổng quan, 4 trang số liệu, thẻ Trang chủ, Xuất Excel / CSV, Nguồn dữ liệu, Cài đặt ứng dụng, migration `0039` + `so_lieu_nang_luong/0001`. 717 test qua, 0 hỏng, 4 bỏ qua; thử app thật với Sheet giả, máy tính + khung iPhone, không lỗi trình duyệt; build release giới hạn 7 GB: tiến trình cao nhất 4.677 MB, gồm cache 6.450 MB, không chạm trần. Chưa thử Google thật, Render, điện thoại thật | nhánh `nang-luong` (merge commit này) |
| 23/12 | Nút Ẩn ▴ / Hiện ▾ cho biểu đồ và bảng số liệu Năng Lượng (anh nhắc: thiếu); ghi ngược lên Sheet + Chờ duyệt ghi Sheet (Bảo trì), xóa dòng Sheet B6 B7, trùng ID 3a, migration `0040`. 723 test qua, 0 hỏng, 4 bỏ qua; thử app thật với Sheet giả có nhận ghi (thêm, sửa, xóa, xung đột, thiếu quyền, Ghi lại), máy tính + khung iPhone, không lỗi trình duyệt; build release giới hạn 7 GB: tiến trình cao nhất 4.812 MB, gồm cache 6.643 MB, không chạm trần. Chưa thử Google thật, Render, điện thoại thật | nhánh `ghi-nguoc-sheet` (merge commit này) |
| 23/12 | Cài đặt ứng dụng: tách quyền theo form phụ, quyền Xuất file (Lịch tiệc, Hồ sơ, MAINTENANCE REQUIRED); Xuất Excel · CSV ở Lịch tháng, Lịch tuần, Danh sách hồ sơ; Người theo dõi xem và tải được phiếu BEO, Admin cấm từng người xem hoặc tải bằng Ngoại lệ; migration `0041`. 727 test qua, 0 hỏng, 4 bỏ qua; thử app thật bằng dữ liệu giả: 19 kiểm tra quyền và xuất file đều đúng, máy tính + khung iPhone, không lỗi trình duyệt; build release giới hạn 7 GB: tiến trình cao nhất 4.823 MB, gồm cache 6.484 MB, không chạm trần. Chưa thử Google thật, Render, điện thoại thật | nhánh `quyen-form-phu` (merge commit này) |
| 23/12 | Mất kết nối: giữ menu, báo tiếng Việt, tự nối lại (L035); tên app Quản Lý Vận Hành; mỗi người tự xếp thứ tự thẻ, migration `0042`. 730 test qua, 0 hỏng, 4 bỏ qua; cắt mạng thử 7 trang trên iPhone 13 giả lập, dữ liệu giả; build release đo RAM: cao nhất 4.847 MB (tính cả cache 6.402 MB), dưới 7 GB | nhánh `ket-noi-ten-thu-tu` (merge commit này) |
| 23/12 | Tổng quan Năng Lượng: so tổng với tổng, tên kỳ có năm (L036). Tổng quan Lịch tiệc theo kỳ, đếm phiếu BEO; Lịch tuần xem mọi tuần (L037). Xoá file BEO, layout của tiệc đã qua hơn 30 ngày, giữ thông tin. 730 test qua, kiểm trên app máy tính + iPhone giả lập; RAM build 4.834 MB | `42716de`, `ae8b891` + merge |
| 23/12 | Dữ liệu chung đợt 1: tạo danh sách, nguồn Sheet chỉ đọc, đồng bộ, xem / tìm mục (746 test qua; build bản phát hành đỉnh 5.016 MB trong trần 7 GB). Đã biết: 1.000.000 dòng thì trang cuối mở mất khoảng 6 giây | nhánh `du-lieu-chung` |
| 23/12 | Bấm Lưu xong ngay ở mọi form, Google chạy sau (L038); xuất file có đường thoát (L039); Người thực hiện / Người hỗ trợ ở form Bảo trì (L040); Thêm lần bảo trì cho Người theo dõi (L041); migration 0044–0046 | nhánh `luu-nhanh` |
| 23/12 | Tô màu theo nội dung ở thẻ Trang chủ và 5 trang Tổng quan, tên mục trên số dưới, bỏ dòng 60 ngày ở thẻ Hồ sơ (L042); quy tắc màu bắt buộc cho app mới + test; 750 test qua, 0 hỏng, 5 bỏ qua; xem trên app thử, máy tính + khung iPhone, dữ liệu giả; chưa đo lại RAM build (chỉ đổi giao diện, bản ngay trước đo 5.063 MB) | nhánh `trang-chu-mau` |
| 23/12 | Giảm thời gian chờ database ở Trang chủ, MAINTENANCE REQUIRED, Danh sách thiết bị; pool 5 → 10 (L043, có số đo); 750 test qua, 0 hỏng, 5 bỏ qua; chưa đo trên Render + Neon | nhánh `nhanh-hon` |
| 23/12 | Giao diện theo cỡ màn hình (máy tính bảng, màn hình lớn), hiệu ứng nổi khối toàn app, biểu đồ tô màu theo mức, file `docs/giao-dien/tieu-chuan-thiet-ke.md`, sửa menu "⋯" bị che (L044), giao diện theo mùa (bật tắt, thêm ngày lễ), trang đăng nhập sáng nổi khối; người dùng xem ảnh và chốt | đã merge `main` (nhánh `man-hinh`) |
| 23/12 | Bong bóng thông báo theo ứng dụng và tài khoản, migration `0048` (đã merge dev `main`): 760 test qua, 0 hỏng, 5 bỏ qua; chạy thử trên app thật bằng dữ liệu giả; RAM bản phát hành chưa đo |
| 24/12 | Giảm RAM dựng app: tách 3 khối `khoi_nen` → `khoi_the` → ứng dụng, `Dockerfile` dựng lần lượt. Dựng trọn trong giới hạn cứng 4 GB, cao nhất 2.967 MB (trước 5.913 MB), 33 phút; 792 test qua, 0 hỏng, 5 bỏ qua. Chưa dựng trên Render |

## 6. Cách làm việc (tóm tắt; đầy đủ ở `docs/quy-trinh-repo.md`)

- Trả lời tiếng Việt; người dùng là **anh**, AI xưng **em**. Nội dung chưa kiểm chứng gắn nhãn [Suy luận] / [Suy đoán] / [Chưa xác minh].
- **Đã có thông tin (docs, lựa chọn đã chốt) thì làm luôn, đọc lại file trước khi làm; không hỏi lại, không nhắc câu hỏi cũ.** Chỉ hỏi khi thật sự thiếu, gom một lần, có đề xuất.
- Code mới: điểm tự chọn phải ghi ra cho người dùng duyệt; xong mỗi phần test qua thì merge vào dev `main`, thêm dòng `> 🔒 **CHỐT …:** … · file, commit` trong docs. **Không tự đẩy repo deploy** (người dùng làm).
- Lỗi: ghi vào `read.md` Nhật ký lỗi (L0xx); "Đã xong" chỉ khi người dùng xác nhận; không xóa mục cũ.
- Bảo mật: repo public — không đưa ID thật, khóa, mật khẩu, email thật, tên khách thật, PDF BEO thật vào repo/docs.

## 7. Lệnh kiểm tra thường dùng (máy thử Linux)

- Test đầy đủ: `cargo test --workspace --no-default-features --features ssr --lib --bins --tests -- --test-threads=1` (thiếu `--workspace` thì chỉ chạy test của khối ứng dụng) với `TEST_DATABASE_URL`, `TEST_EXTRA_DATABASE_URL`, `TEST_TARGET_DATABASE_URL` trỏ tới 3 database Postgres thử (chi tiết `read.md` mục 10).
- Kiểm phần giao diện: `cargo check --no-default-features --features hydrate --lib --target wasm32-unknown-unknown`.
- Build như Render: `RUSTFLAGS="--cfg erase_components" CARGO_BUILD_JOBS=1 cargo leptos build --release` (đo RAM theo `quy-trinh-repo.md` mục 5.1).
- Crate đọc BEO `crates/beo-parser` không thuộc workspace: chạy `cargo test` trong thư mục đó.
