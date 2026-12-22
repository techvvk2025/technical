# TIẾN ĐỘ VÀ BÀN GIAO (đọc file này đầu tiên)

> Mục đích: người mới (hoặc AI mới) đọc trong vài phút là biết **đã làm gì, đang làm gì, làm gì tiếp**, không làm trùng.
> **Quy tắc:** xong mỗi phần (merge vào `main`) hoặc người dùng trả lời một câu hỏi → **cập nhật file này ngay** (mục 1–4), ghi ngày và commit. Không xóa dòng cũ ở mục 5; chỉ chuyển việc từ mục 2/3 xuống mục 5.

**Cập nhật lần cuối:** 22/12/2026 · dev `main` = `5b042ab` (sau đó có thêm commit của file này).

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
| (không có việc đang làm dở) | | |

## 3. Việc tiếp theo (thứ tự người dùng đồng ý 22/12/2026)

Nhóm **D — code còn khác bản vẽ đã chốt** (đã có quyết định trong docs → làm luôn, không hỏi lại). Danh sách đã kiểm bằng ảnh chụp app bản `bc76473` (21/12/2026):

1. **Lịch tiệc + CHECKS-CC-DC** — giao diện sáng + Lịch tuần 1 cột xong; ô 13 + Có trong kho xong (mục 5). CHECKS-CC-DC còn: bản điện thoại; từ khóa BEO, ô BEO của nhóm (2b, để sau). Còn lại của Lịch tiệc (làm sau các nhóm dưới):
   - Chữ in hoa viết sẵn trong code ("XEM PHIẾU BEO ›", "◀ TUẦN TRƯỚC", "CHI TIẾT ›", "NGÀY ĐÃ QUA… BẤM ĐỂ XEM") — theo mục "Chữ" ở `lich-tiec.md` mục 1.
   - Dọn `public/event-visual.css`: biến màu/nền tối cũ, `.scanlines`, `.topbar`, `.theme-toggle`, nút cắt chéo `.btn` (`clip-path`), `letter-spacing`, bảng `table.week`/`table.month` không còn dùng, kiểu `label/input/select` chung (`.ccdc` đang `revert-layer`). Danh sách chi tiết: báo cáo merge `b98db22`.
2. **Hồ sơ** — nhóm D và trang Hướng dẫn vận hành xong (mục 5). Còn: các việc "Chưa làm" ở cuối `ho-so.md` mục 4.
3. **MAINTENANCE REQUIRED / Sửa chữa** (`sua-chua.md` mục 4): phần đủ thông tin xong 22/12/2026 (mục 5). Còn lại chờ người dùng trả lời (mục 4): cửa sổ Nhận sửa + Chờ duyệt, Thêm vật tư, Cập nhật nhà thầu, quyền E5 / theo bộ phận, mục con menu. Khác bản vẽ nhưng không nằm trong mục 4 của `sua-chua.md` (chưa làm): tab "Đang chờ duyệt", nút "+ Tạo yêu cầu sửa chữa" ở dòng tab, ô "Tên hạng mục / Thiết bị" (D5) thay ô "Đối tượng cần sửa", dòng phản hồi trên thẻ, bỏ "Liên kết ảnh trong Sheet cũ", Chi tiết trên điện thoại chia 2 cột.
4. **Bảo trì** (`bao-tri.md` mục 5) + **biểu đồ Tổng quan Bảo trì** cột chồng màu (chốt 22/12/2026, `tong-quan.md` mục 4 Bảo trì): bộ lọc có điều kiện · bỏ Nhập CSV (còn ở `/import-export`) · 3 ô `type="date"` chưa dùng ô dd/mm/yyyy chung (`event_visual/settings.rs:59`, `ho_so/giao_dien/them_file.rs` (2 ô); ô của `sua_chua/giao_dien/ket_qua.rs` đã đổi 22/12/2026) · xóa dòng trên Sheet sau khi Admin duyệt (B6, B7).

Nhóm **C — chưa có code, phải hỏi kỹ từng phần trước khi viết**: Trang chủ ô "Cần xử lý hôm nay" · trang Tổng quan của MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ · toàn bộ ứng dụng Năng Lượng (`nang-luong.md`) · Bảo trì màn hình Bổ sung thông tin · Quản trị › Dữ liệu chung (11 khung) · ghi ngược lên Sheet + màn hình Chờ duyệt · Cài đặt ứng dụng: quyền theo form phụ, quyền Xuất file · Tool hỗ trợ QR (dự án sau).

## 4. Chờ người dùng (không nhắc lại trong chat; chỉ ghi ở đây)

- Đẩy dev `main` sang repo deploy và kiểm tra Render (mục 1).
- Xác nhận các lỗi "Đã sửa, chờ người dùng xác nhận" trong `read.md`: L005, L007–L022, L025–L030. L006 chờ thử chạy local. L023 (Google 403) chờ kiểm chia sẻ Sheet/Drive; L024 (ExclusiveLock) chờ xem `DATABASE_URL` trên Render có `-pooler` không.
- Năng Lượng G5: cách tính "Điều kiện kiểm tra", tên cột "Chỉ số điện tòa nhà".
- Bảo vệ khóa JSON trong repo (so nhánh cũ `banquet-source-in-settings`): (6) `classify` coi lỗi HTML 400 là `BadRange` (`src/server/sheets.rs`); (7) `.dockerignore` thêm `secrets`, `google-sa*.json`, `*service-account*.json`; (8) `.gitignore` thêm `*service-account*.json`. Người dùng chưa chọn.

- Duyệt 6 điểm tự chọn Hồ sơ nhóm D (`ho-so.md` mục 4).
- Duyệt điểm tự chọn Hướng dẫn vận hành (15 điểm, `ho-so.md` mục 2 "Hướng dẫn vận hành").
- Duyệt điểm tự chọn khung ảnh dùng chung (12 điểm, `read.md` mục 9n "Điểm tự chọn").
- **Sửa chữa — câu hỏi (22/12/2026, kèm đề xuất):**
  1. Thiếu vật tư / Chờ nhà thầu: người báo được cập nhật bằng quyền nào (hiện chỉ người nhận sửa + Admin)? Đề xuất: người tạo phiếu và người nhận sửa, không cần quyền mới.
  2. Cửa sổ Thêm vật tư: cột "Đã có" lưu theo từng dòng vật tư (có / chưa) và "Đủ vật tư, chuyển sửa" chỉ bấm được khi mọi dòng "Đã có"? Đề xuất: ô tick mỗi dòng, nút luôn bấm được.
  3. Cửa sổ Cập nhật nhà thầu: phản hồi và ngày hẹn ghi vào cột Sheet nào? Đề xuất: ghép vào cột phản hồi kỹ thuật ("Nhà thầu: … · hẹn dd/mm/yyyy"), không thêm cột.
  4. Cửa sổ Nhận sửa (giao người theo dõi, Chờ duyệt · <kết quả>, Duyệt / Trả lại) và quyền theo bộ phận kỹ thuật: cần chốt "bộ phận kỹ thuật" là bộ phận nào (chọn ở Cài đặt?). Đề xuất: ô chọn bộ phận kỹ thuật ở Cài đặt ứng dụng › MAINTENANCE REQUIRED.
  5. Quyền E5 "Kết quả: Đang theo dõi": hiện tạm cho người nhận sửa + Admin. Đề xuất giữ tới khi làm Cài đặt ứng dụng (nhóm C).
  6. Nhãn trạng thái WAITING_VENDOR trên thẻ: giữ "Chờ nhà thầu" (bảng nút chính) hay đổi "Chờ nhà thầu phản hồi" (dòng "Nhãn trạng thái … cũng phải đổi theo")? Hiện giữ "Chờ nhà thầu". Đề xuất: giữ.
  7. Bộ lọc kỳ mặc định tháng này nên phiếu còn mở của tháng trước bị ẩn. Đề xuất: tab Chờ xử lý / Đang sửa / Đang chờ bỏ qua kỳ, chỉ tab Đã đóng lọc kỳ.
  8. Nhãn trên trang Danh sách thiết bị hiện "Đang theo dõi" cho mọi người (phiếu chỉ kỹ thuật thấy). Đề xuất: người ngoài kỹ thuật thấy "Đang sửa".
  9. Mục con menu Sửa chữa: chờ trang Tổng quan (nhóm C).
  10. Duyệt điểm tự chọn Sửa chữa (`sua-chua.md` mục 4, các dòng "Điểm tự chọn" ngày 22/12/2026).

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
| 22/12 | L030 CHECKS-CC-DC: app tự đọc lại PDF BEO đã lưu lúc khởi động (`beo_ban_doc`, `tiec/0005`), ô "Chưa đủ dữ liệu", đọc số khách ở ô cao, bỏ ký tự 0x00 trong PDF. 671 test qua; thử app với 3 BEO thật ở máy thử: đủ số khách, lần khởi động 2 không đọc lại | nhánh `beo-doc-lai-so-khach` (merge commit này) |
| 22/12 | Khung ảnh dùng chung `src/components/anh/` (chọn + nén 1600 px, dải ảnh, phóng to: máy tính rê chuột / bấm giữ / ✕ / Esc, điện thoại chạm / chạm ngoài / ✕); Sửa chữa (Báo sửa, Kết quả, Chi tiết, Thêm ảnh) chuyển sang dùng, ảnh không còn mở tab mới; Danh sách thiết bị, vật tư gắn sau khi có cột ảnh (cách gắn: `read.md` 9n). 669 test qua; kiểm hành vi bằng Playwright máy tính 1366px + iPhone 13 | `fe9f5d2`, merge `5b042ab` |
| 22/12 | Sửa chữa (`sua-chua.md` mục 4, phần đủ thông tin): bộ lọc Tháng/Quý + Năm; Báo sửa bỏ Khu vực, ô "Vị trí"; bỏ dòng "Tối đa N ảnh"; Kết quả 7 lựa chọn (đổi tên, bỏ Tiếp tục sửa, Không nhận phiếu này về Chờ xử lý, Cần bổ sung thông tin + Bổ sung thông tin, Đang theo dõi có thời hạn, hết hạn tự Hoàn thành); bỏ bước Xác nhận; nút chính trên thẻ + Duyệt hủy; Chi tiết tên hạng mục, chỉ nút Đóng. 669 test qua; ảnh Playwright máy tính 1366px + iPhone 13 | `b425f01`…`bde7b9d`, merge commit này |

## 6. Cách làm việc (tóm tắt; đầy đủ ở `docs/quy-trinh-repo.md`)

- Trả lời tiếng Việt; người dùng là **anh**, AI xưng **em**. Nội dung chưa kiểm chứng gắn nhãn [Suy luận] / [Suy đoán] / [Chưa xác minh].
- **Đã có thông tin (docs, lựa chọn đã chốt) thì làm luôn, đọc lại file trước khi làm; không hỏi lại, không nhắc câu hỏi cũ.** Chỉ hỏi khi thật sự thiếu, gom một lần, có đề xuất.
- Code mới: điểm tự chọn phải ghi ra cho người dùng duyệt; xong mỗi phần test qua thì merge vào dev `main`, thêm dòng `> 🔒 **CHỐT …:** … · file, commit` trong docs. **Không tự đẩy repo deploy** (người dùng làm).
- Lỗi: ghi vào `read.md` Nhật ký lỗi (L0xx); "Đã xong" chỉ khi người dùng xác nhận; không xóa mục cũ.
- Bảo mật: repo public — không đưa ID thật, khóa, mật khẩu, email thật, tên khách thật, PDF BEO thật vào repo/docs.

## 7. Lệnh kiểm tra thường dùng (máy thử Linux)

- Test đầy đủ: `cargo test --no-default-features --features ssr --lib --bins --tests -- --test-threads=1` với `TEST_DATABASE_URL`, `TEST_EXTRA_DATABASE_URL`, `TEST_TARGET_DATABASE_URL` trỏ tới 3 database Postgres thử (chi tiết `read.md` mục 10).
- Kiểm phần giao diện: `cargo check --no-default-features --features hydrate --lib --target wasm32-unknown-unknown`.
- Build như Render: `RUSTFLAGS="--cfg erase_components" CARGO_BUILD_JOBS=1 cargo leptos build --release` (đo RAM theo `quy-trinh-repo.md` mục 5.1).
- Crate đọc BEO `crates/beo-parser` không thuộc workspace: chạy `cargo test` trong thư mục đó.
