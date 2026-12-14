# Tech-gop-new — Ứng dụng phòng Kỹ thuật (Bảo trì, Sửa chữa, Lịch tiệc, Hồ sơ)

Ứng dụng web nội bộ của phòng Kỹ thuật: bảo trì thiết bị, báo và xử lý sửa chữa, lịch tiệc (Banquet + phiếu BEO lấy từ mail), hồ sơ kỹ thuật. Một server Rust (Leptos 0.8 + Axum) dùng database PostgreSQL trên Neon, chạy trên Render; đọc/ghi Google Sheet và Google Drive bằng tài khoản dịch vụ (Service Account).

> ⚠ **Đẩy (push) lên nhánh `main` = cập nhật bản web đang chạy thật.** Render tự build, mỗi lần khoảng 18–20 phút, và gói miễn phí chỉ có khoảng 500 phút build mỗi tháng (theo gói miễn phí, 12/2026 — kiểm lại trên trang Render). Đọc [C5](#c5-phút-build-giới-hạn-mỗi-tháng) trước khi push.

Tài liệu này viết cho người **không chuyên lập trình**, máy **Windows** là chính (có ghi thêm cách làm trên macOS). Các bước làm trên Windows mà chưa được chạy thử thật được đánh dấu **(chưa kiểm chứng trên Windows)**; các lệnh còn lại đã được kiểm trên macOS.

## Mục lục

- [Đọc nhanh: tôi muốn… thì xem mục nào](#đọc-nhanh-tôi-muốn-thì-xem-mục-nào)
- [A. Khởi tạo ứng dụng (làm một lần)](#a-khởi-tạo-ứng-dụng-làm-một-lần)
  - [A1. Hệ thống gồm những gì](#a1-hệ-thống-gồm-những-gì)
  - [A2. Tài khoản cần có](#a2-tài-khoản-cần-có)
  - [A3. Tạo database Neon](#a3-tạo-database-neon)
  - [A4. Lấy khóa Google Service Account](#a4-lấy-khóa-google-service-account)
  - [A5. Chuẩn bị Google Sheet và thư mục Drive](#a5-chuẩn-bị-google-sheet-và-thư-mục-drive)
  - [A6. Hộp thư nhận phiếu BEO (tuỳ chọn)](#a6-hộp-thư-nhận-phiếu-beo-tuỳ-chọn)
  - [A7. File .env và các biến môi trường](#a7-file-env-và-các-biến-môi-trường)
  - [A8. Tài khoản Admin đầu tiên và người dùng](#a8-tài-khoản-admin-đầu-tiên-và-người-dùng)
  - [A9. Database tự tạo bảng (migration) và luật khi thêm bảng](#a9-database-tự-tạo-bảng-migration-và-luật-khi-thêm-bảng)
  - [A10. Danh sách kiểm tra sau khi khởi tạo](#a10-danh-sách-kiểm-tra-sau-khi-khởi-tạo)
- [B. Chạy ứng dụng trên máy cá nhân](#b-chạy-ứng-dụng-trên-máy-cá-nhân)
  - [B1. Cài công cụ](#b1-cài-công-cụ)
  - [B2. Lấy code và đồng bộ code mới](#b2-lấy-code-và-đồng-bộ-code-mới)
  - [B3. File .env cho máy mình](#b3-file-env-cho-máy-mình)
  - [B4. Chạy và mở app](#b4-chạy-và-mở-app)
  - [B5. Chạy kiểm thử (test)](#b5-chạy-kiểm-thử-test)
  - [B6. Quản lý tài khoản bằng dòng lệnh](#b6-quản-lý-tài-khoản-bằng-dòng-lệnh)
  - [B7. Gửi thay đổi lên GitHub](#b7-gửi-thay-đổi-lên-github)
- [C. Chạy trên web (Render) cho người dùng](#c-chạy-trên-web-render-cho-người-dùng)
  - [C1. Đường đi của một lần cập nhật](#c1-đường-đi-của-một-lần-cập-nhật)
  - [C2. Tạo service Render lần đầu](#c2-tạo-service-render-lần-đầu)
  - [C3. Biến môi trường trên Render](#c3-biến-môi-trường-trên-render)
  - [C4. Auto-Deploy, Manual Deploy, xem Events và Logs](#c4-auto-deploy-manual-deploy-xem-events-và-logs)
  - [C5. Phút build (giới hạn mỗi tháng)](#c5-phút-build-giới-hạn-mỗi-tháng)
  - [C6. Gói miễn phí tự ngủ và cách giữ thức](#c6-gói-miễn-phí-tự-ngủ-và-cách-giữ-thức)
  - [C7. Cập nhật có migration: thứ tự an toàn](#c7-cập-nhật-có-migration-thứ-tự-an-toàn)
  - [C8. Quay lại bản cũ (rollback)](#c8-quay-lại-bản-cũ-rollback)
  - [C9. Sao lưu và khôi phục database Neon](#c9-sao-lưu-và-khôi-phục-database-neon)
  - [C10. Kiểm tra sau mỗi lần deploy](#c10-kiểm-tra-sau-mỗi-lần-deploy)
  - [C11. Bảo mật](#c11-bảo-mật)
- [D. Sử dụng giao diện](#d-sử-dụng-giao-diện)
  - [D1. Vai trò, bộ phận và quyền](#d1-vai-trò-bộ-phận-và-quyền)
  - [D2. Khung chung: thanh trên, menu, đổi ứng dụng, điện thoại](#d2-khung-chung-thanh-trên-menu-đổi-ứng-dụng-điện-thoại)
  - [D3. Từng màn hình: làm gì, ai thấy, dữ liệu lấy từ đâu](#d3-từng-màn-hình-làm-gì-ai-thấy-dữ-liệu-lấy-từ-đâu)
  - [D4. Bảo trì: kế hoạch tự tính, lịch sử, nhập/xuất](#d4-bảo-trì-kế-hoạch-tự-tính-lịch-sử-nhậpxuất)
  - [D5. Sửa chữa](#d5-sửa-chữa)
  - [D6. Lịch tiệc](#d6-lịch-tiệc)
  - [D7. Hồ sơ kỹ thuật](#d7-hồ-sơ-kỹ-thuật)
  - [D8. Quản trị (Cài đặt): từng tab](#d8-quản-trị-cài-đặt-từng-tab)
  - [D9. Nguồn dữ liệu và đồng bộ Google Sheet](#d9-nguồn-dữ-liệu-và-đồng-bộ-google-sheet)
  - [D10. Bật/tắt ứng dụng và tính năng; phân quyền theo bộ phận](#d10-bậttắt-ứng-dụng-và-tính-năng-phân-quyền-theo-bộ-phận)
  - [D11. Cách thay đổi giao diện](#d11-cách-thay-đổi-giao-diện)
- [E. Sửa lỗi](#e-sửa-lỗi)
  - [E0. Công cụ kiểm tra (dùng cho mọi lỗi)](#e0-công-cụ-kiểm-tra-dùng-cho-mọi-lỗi)
  - [E1. Lỗi khi khởi tạo (bước A)](#e1-lỗi-khi-khởi-tạo-bước-a)
  - [E2. Lỗi khi chạy trên máy mình (bước B)](#e2-lỗi-khi-chạy-trên-máy-mình-bước-b)
  - [E3. Lỗi khi triển khai và chạy trên Render (bước C)](#e3-lỗi-khi-triển-khai-và-chạy-trên-render-bước-c)
  - [E4. Lỗi khi sử dụng (bước D)](#e4-lỗi-khi-sử-dụng-bước-d)
  - [E5. Không tự sửa được: gửi gì cho nhóm](#e5-không-tự-sửa-được-gửi-gì-cho-nhóm)
- [Phụ lục](#phụ-lục)
  - [Tài liệu khác trong repo](#tài-liệu-khác-trong-repo)
  - [Cấu trúc thư mục code](#cấu-trúc-thư-mục-code)

## Đọc nhanh: tôi muốn… thì xem mục nào

| Tôi muốn… | Xem mục |
|---|---|
| Dựng lại hệ thống từ con số 0 (Neon, Google, Render) | [A1](#a1-hệ-thống-gồm-những-gì) đến [A10](#a10-danh-sách-kiểm-tra-sau-khi-khởi-tạo) |
| Chạy ứng dụng trên máy mình để xem/thử | [B1](#b1-cài-công-cụ) đến [B4](#b4-chạy-và-mở-app) |
| Đưa bản mới lên web cho mọi người dùng | [C1](#c1-đường-đi-của-một-lần-cập-nhật), [C4](#c4-auto-deploy-manual-deploy-xem-events-và-logs), [C5](#c5-phút-build-giới-hạn-mỗi-tháng) |
| Biết một menu/thẻ làm gì, ai thấy, dữ liệu lấy từ đâu | [D3](#d3-từng-màn-hình-làm-gì-ai-thấy-dữ-liệu-lấy-từ-đâu) |
| Thêm một Google Sheet làm nguồn dữ liệu | [D9](#d9-nguồn-dữ-liệu-và-đồng-bộ-google-sheet) |
| Đổi chữ, màu, tên app, thứ tự menu | [D11](#d11-cách-thay-đổi-giao-diện) |
| Web không vào được / chậm / deploy lỗi | [E3](#e3-lỗi-khi-triển-khai-và-chạy-trên-render-bước-c) |
| Đồng bộ Google Sheet báo lỗi | [E4](#e4-lỗi-khi-sử-dụng-bước-d) |
| Quên mật khẩu, tài khoản bị khoá | [E4](#e4-lỗi-khi-sử-dụng-bước-d) |
| Không tự sửa được, cần nhờ nhóm/bot | [E5](#e5-không-tự-sửa-được-gửi-gì-cho-nhóm) |

## A. Khởi tạo ứng dụng (làm một lần)

Phần này làm **một lần** khi dựng hệ thống từ đầu (hoặc dựng lại sau sự cố). Làm theo thứ tự A1 → A10.

### A1. Hệ thống gồm những gì

```text
Trình duyệt ──https──▶ Render (Docker, file chạy maintenance_dashboard) ──▶ Neon (PostgreSQL)
                               │  ├─▶ Google Sheets / Drive (Service Account)
                               │  └─▶ Hộp thư POP3 (phiếu BEO, khi Admin bấm Quét)
Máy cá nhân: cargo leptos watch ──▶ http://127.0.0.1:3000 ──▶ Neon (branch riêng) hoặc PostgreSQL trên máy
```

- **Code** nằm trên GitHub. **Render** lấy code về, build và chạy. **Neon** giữ dữ liệu (database). **Google** cho đọc/ghi Sheet và Drive.
- App **không** tự tạo database: database là Neon, Render chỉ chạy app (`render.yaml` không khai báo database; `doc.md` cũ từng nói khác nên đã bị xoá).
- App có 5 ứng dụng nhỏ trong một server: **Bảo trì thiết bị**, **Sửa chữa**, **Lịch tiệc**, **Hồ sơ kỹ thuật**, **Quét mail** (xem [D2](#d2-khung-chung-thanh-trên-menu-đổi-ứng-dụng-điện-thoại)).

### A2. Tài khoản cần có

| Dịch vụ | Dùng để | Bắt buộc? | Quyền cần |
|---|---|---|---|
| GitHub | Chứa code; Render đọc code từ đây | Bắt buộc | Chủ repo; người khác muốn đẩy code cần quyền ghi |
| Neon (neon.tech) | Database PostgreSQL | Bắt buộc | Chủ project (tạo branch, dùng SQL Editor) |
| Render (render.com) | Chạy bản web | Bắt buộc khi đưa lên web | Kết nối với GitHub |
| Google Cloud | Tạo Service Account + bật Sheets/Drive API | Cần nếu dùng Google Sheet/Drive | Tạo được project và khoá |
| Tài khoản Google sở hữu Sheet/Drive | Chia sẻ file cho Service Account | Cần nếu dùng Google | Chủ file hoặc người được quyền chia sẻ |
| Hộp thư POP3 | Nhận phiếu BEO (tiêu đề bắt đầu `[beo.np.vvk]`) | Tuỳ chọn | Tên đăng nhập + mật khẩu hộp thư |
| UptimeRobot (hoặc dịch vụ ping tương tự) | Giữ web không ngủ ([C6](#c6-gói-miễn-phí-tự-ngủ-và-cách-giữ-thức)) | Tuỳ chọn | Tài khoản miễn phí |

### A3. Tạo database Neon

1. Vào neon.tech → đăng nhập → **New Project** → đặt tên.
2. Ở ô **Region** chọn **Singapore** (cùng vùng với Render: `region: singapore` trong `render.yaml`) → **Create**.
3. Project mới có sẵn một branch (thường tên `main` hoặc `production`). Branch này dành **cho bản web**.
4. Tạo **branch riêng cho máy cá nhân**: menu **Branches** → **Create branch** → tên `dev` → tạo từ branch của bản web (lấy dữ liệu tại thời điểm đó). Mỗi branch có chuỗi kết nối riêng.
5. Lấy chuỗi kết nối: chọn branch → **Connect** → chọn database → chép chuỗi dạng `postgresql://USER:PASSWORD@HOST/DBNAME?sslmode=require`.
6. Khuyên chọn kết nối **trực tiếp** (tắt "Connection pooling", chuỗi không có `-pooler`), vì bộ đồng bộ nền dùng khoá của PostgreSQL gắn với phiên kết nối (`src/server/scheduler.rs`). Đây là khuyến nghị, **chưa kiểm chứng** với chuỗi pooler.
7. Chuỗi của branch web → biến `DATABASE_URL` trên Render ([C3](#c3-biến-môi-trường-trên-render)). Chuỗi của branch `dev` → file `.env` trên máy mình ([B3](#b3-file-env-cho-máy-mình)).

> ⚠ **Không cho máy mình và bản web dùng chung một database.** Khi bản mới chạy trên máy, nó tự thêm bảng (migration) vào database. Ngày 11/12 và 14/12/2026 bản web từng không khởi động được vì database đã có migration (số 10 và 18) mà bản web chưa có. Từ TASK-109 app không tắt nữa mà chỉ hiện băng vàng cho Admin, nhưng tính năng mới vẫn có thể lỗi.
> Dùng branch `dev` cho máy mình là cách an toàn nhất.

App tự tạo mọi bảng ở lần chạy đầu ([A9](#a9-database-tự-tạo-bảng-migration-và-luật-khi-thêm-bảng)); **không cần chạy SQL tay**.

### A4. Lấy khóa Google Service Account

Service Account là "tài khoản robot" của Google. Ứng dụng dùng nó để đọc/ghi Sheet và Drive. Làm một lần:

1. Mở console.cloud.google.com → chọn hoặc tạo một project.
2. **APIs & Services → Library**: tìm và bật **Google Sheets API**; tìm và bật **Google Drive API** (Drive cần cho Hồ sơ kỹ thuật và ảnh của Sửa chữa).
3. **IAM & Admin → Service Accounts → Create service account** → đặt tên → bỏ qua phần cấp vai trò → **Done**.
4. Bấm vào Service Account vừa tạo → thẻ **Keys** → **Add key → Create new key** → chọn **JSON** → file `.json` được tải về.
5. > ⚠ File này **là mật khẩu**: không gửi qua chat/email, không đưa vào repo.
6. **Máy mình:** tạo thư mục `secrets` ở gốc repo (cạnh `Cargo.toml`), chép file vào và đặt tên `google-sa.json`; trong `.env` ghi `GOOGLE_SA_KEY_FILE=secrets/google-sa.json`. Thư mục `secrets/` đã bị `.gitignore` chặn.
7. **Render:** mở file bằng Notepad, chọn tất cả, chép **toàn bộ** nội dung, dán vào biến `GOOGLE_SA_KEY_JSON` (không cần nháy). Nếu đặt `GOOGLE_SA_KEY_JSON` trong `.env` thì phải để **một dòng** và bọc bằng nháy đơn `'…'`.
8. Email của Service Account (dạng `…@….iam.gserviceaccount.com`) hiện ở đầu **QUẢN TRỊ → Nguồn dữ liệu** sau khi app chạy. Dùng email này để chia sẻ file ([A5](#a5-chuẩn-bị-google-sheet-và-thư-mục-drive)).

### A5. Chuẩn bị Google Sheet và thư mục Drive

Mỗi loại dữ liệu cần một file Google Sheet (hoặc thư mục Drive) **đã chia sẻ cho email Service Account**. Cách chia sẻ: mở file → **Chia sẻ** → dán email Service Account → chọn quyền → **Gửi**.

| Dữ liệu | File cần | Quyền chia sẻ | Cột cần có | Khai báo ở đâu |
|---|---|---|---|---|
| Danh sách thiết bị | Google Sheet | **Người xem** | Bắt buộc `ID THIẾT BỊ`, `NHÓM THIẾT BỊ`, `TÊN THIẾT BỊ`; thêm `LOẠI`, `MÃ THIẾT BỊ`, `VỊ TRÍ`, `MODEL`, `TẦN SUẤT BẢO TRÌ` | Nguồn dữ liệu → Google Sheet, loại "Danh sách thiết bị" |
| Lịch sử bảo trì | Google Sheet | **Người xem** | Bắt buộc `NGÀY BẢO TRÌ`, `ID THIẾT BỊ`; thêm `HÌNH THỨC`, `NỘI DUNG BẢO TRÌ`, `NGƯỜI THỰC HIỆN`, `NGƯỜI HỖ TRỢ`, `GHI CHÚ`… | loại "Lịch sử bảo trì" |
| Sửa chữa (lịch sử, ở app Bảo trì) | Google Sheet | **Người xem** | Bắt buộc `NGÀY GHI NHẬN`, `ID THIẾT BỊ`, `TÊN THIẾT BỊ`, `TÌNH TRẠNG/ MÃ LỖI` | loại "Sửa chữa" |
| Lịch Banquet | Google Sheet | **Người xem** | Theo **vị trí cột**: C ngày, D giờ, E sự kiện, F số khách, G sảnh | loại "Lịch Banquet" |
| Hồ sơ kỹ thuật | Google Sheet (tab `DANH MỤC HỒ SƠ`) + thư mục Drive gốc | **Người chỉnh sửa** (app ghi ngược) | `STT`, `Danh mục`, `Loại hồ sơ`, `Mức độ ưu tiên`, `Tần suất`, `Tình trạng`, `Ngày bắt đầu`, `Ngày kết thúc`, `Đơn giá`, `File`, `Ghi chú` | Nguồn dữ liệu → nhóm "Hồ sơ kỹ thuật" |
| Sửa chữa (app SỬA CHỮA) | Google Sheet + thư mục Drive chứa ảnh | **Người chỉnh sửa** | Cột nhận theo tiêu đề; cột còn thiếu được app tự thêm ở cuối | Nguồn dữ liệu → nhóm "Sửa chữa" |

Ghi chú:
- Tên cột so **không phân biệt hoa/thường và bỏ khoảng trắng** (riêng Lịch Banquet theo vị trí cột, không theo tên).
- File phải là **Google Sheet gốc**. File Excel (.xlsx) tải lên Drive thì mở ra → **Tệp → Lưu dưới dạng Google Trang tính** rồi dùng file mới.
- ⚠ Không ghi Sheet ID thật vào code/README/SQL (repo công khai). Chỉ nhập ID trên màn hình **Nguồn dữ liệu**.
- Service Account không có dung lượng Drive riêng. Nếu tải file/ảnh lên báo lỗi dung lượng (quota), hãy dùng thư mục nằm trong **Drive dùng chung (Shared drive)** và thêm Service Account làm thành viên. App đã hỗ trợ Drive dùng chung (`supportsAllDrives`). **Chưa kiểm chứng** với Google thật.

### A6. Hộp thư nhận phiếu BEO (tuỳ chọn)

Chỉ cần nếu dùng **Lịch tuần** của Lịch tiệc. App đọc hộp thư POP3 bằng các biến `MAIL_*` ([A7](#a7-file-env-và-các-biến-môi-trường)), chỉ lấy mail có tiêu đề bắt đầu bằng `MAIL_SUBJECT_PREFIX` (mặc định `[beo.np.vvk]`) và đọc file PDF phiếu.

- App **không tự quét theo lịch**. Admin bấm **Quét ngay** hoặc **Quét mail mới (3 ngày gần đây)** ở **QUẢN TRỊ → Nguồn dữ liệu → Mail**.
- Lần quét đầu lấy mail trong `MAIL_INITIAL_SINCE_DAYS` ngày gần nhất (mặc định 7).
- Không dùng mail thì để trống `MAIL_HOST`.

### A7. File .env và các biến môi trường

File `.env` ở gốc repo chứa cấu hình **cho máy mình**. Trên Render thì nhập các biến này ở mục Environment ([C3](#c3-biến-môi-trường-trên-render)).

1. Mở PowerShell tại thư mục repo, chạy: `Copy-Item .env.example .env` (macOS/Linux: `cp .env.example .env`).
2. Mở `.env` bằng Notepad (`notepad .env`) và điền theo bảng dưới.
3. ⚠ `.env` đã bị `.gitignore` chặn; **không gửi file này cho ai**, không dán nội dung vào chat.

Biến đã đặt sẵn trong terminal/hệ điều hành **thắng** giá trị trong `.env` (app đọc `.env` nhưng không ghi đè biến có sẵn).

| Biến | Loại | Mặc định | Ý nghĩa |
|---|---|---|---|
| `DATABASE_URL` | **Bắt buộc** | — | Chuỗi kết nối PostgreSQL (Neon). Thiếu thì app thoát với "Thiếu biến môi trường DATABASE_URL" |
| `ADMIN_USERNAME` | Bắt buộc **khi bảng `users` còn trống** | — | Tên ADMIN đầu tiên; tự đổi thành chữ thường; 3–32 ký tự `a-z 0-9 . _ -` |
| `ADMIN_PASSWORD` | Bắt buộc khi `users` trống | — | 10–128 ký tự; không chứa tên đăng nhập; không toàn chữ số/toàn một ký tự; không chứa mẫu dễ đoán (`password`, `matkhau`, `qwerty`, `12345678`, `admin123`, `changeme`…). Đã có người dùng thì **không đọc nữa** |
| `GOOGLE_SA_KEY_JSON` | Tuỳ chọn (cần cho mọi tính năng Google) | — | Cả nội dung file JSON khoá. **Ưu tiên** hơn `GOOGLE_SA_KEY_FILE`. Có giá trị mà JSON hỏng ⇒ coi như **không có khoá** (không thử file) |
| `GOOGLE_SA_KEY_FILE` | Tuỳ chọn (nên dùng trên máy mình) | — | Đường dẫn file JSON khoá, tính từ gốc repo (vd `secrets/google-sa.json`) hoặc đường dẫn đầy đủ |
| `GOOGLE_SHEET_ID`, `GOOGLE_SHEET_RANGE` | **Không còn dùng** | — | Giữ trống. Lịch Banquet nay khai báo ở **Nguồn dữ liệu** |
| `MAIL_HOST`, `MAIL_USER`, `MAIL_PASSWORD` | Bắt buộc nếu dùng quét mail | — | Hộp thư POP3. Thiếu ⇒ "Chưa cấu hình MAIL_HOST trên server." |
| `MAIL_TLS` | Tuỳ chọn | `ssl` | `ssl` / `starttls` (hoặc `stls`) / `none` (hoặc `plain`) |
| `MAIL_PORT` | Tuỳ chọn | 995 nếu `ssl`, 110 nếu khác | Cổng POP3 |
| `MAIL_SUBJECT_PREFIX` | Tuỳ chọn | `[beo.np.vvk]` | Chỉ lấy mail có tiêu đề bắt đầu bằng chuỗi này |
| `MAIL_ACCEPT_INVALID_CERTS` | Tuỳ chọn | `false` | `true`/`1`/`yes` = chấp nhận chứng chỉ TLS sai (chỉ khi máy chủ mail nội bộ) |
| `MAIL_INITIAL_SINCE_DAYS` | Tuỳ chọn | `7` | Lần quét đầu lấy mail bao nhiêu ngày gần đây |
| `COOKIE_SECURE` | Tuỳ chọn | `false` | `true` = cookie đăng nhập có cờ Secure và gửi HSTS. **Render: `true`. Máy mình (http): `false`** |
| `TRUST_PROXY`, `CLIENT_IP_HEADER` | Tuỳ chọn | `false`, trống | Lấy IP người dùng từ tiêu đề (Render: `true` và `cf-connecting-ip`). **Không bật ở máy mình** |
| `APP_ENV` | Tuỳ chọn | (không phải production) | `production` = tắt WebSocket tự tải lại của chế độ phát triển |
| `CSP_MODE` | Tuỳ chọn | `report` | Chính sách nội dung: `report` chỉ báo ở Console, `enforce` chặn, `off` tắt |
| `RUST_LOG` | Tuỳ chọn | `info` | Mức log |
| `PORT` | Render tự đặt | — | Có `PORT` thì app nghe trên `0.0.0.0:PORT`; không có thì dùng `127.0.0.1:3000` |
| `DB_IDLE_TIMEOUT_SECS` | Chỉ để thử | `240` (chấp nhận 5–3600) | Đóng kết nối rỗi trước khi Neon cắt |
| `TEST_DATABASE_URL` | Chỉ cho test | — | Database cho test tích hợp. ⚠ Test chạy `DROP SCHEMA public CASCADE` ([B5](#b5-chạy-kiểm-thử-test)) |
| `GOOGLE_SHEETS_API_BASE`, `GOOGLE_DRIVE_API_BASE` | Chỉ cho test | API thật của Google | Trỏ sang máy Google giả khi test. **Không đặt** khi chạy thật |
| `LEPTOS_*` (6 biến) | Đặt sẵn trong `Dockerfile` | | Không sửa trên Render |

### A8. Tài khoản Admin đầu tiên và người dùng

1. Lần chạy đầu với database **trống**, app tạo ADMIN từ `ADMIN_USERNAME` / `ADMIN_PASSWORD` (không bắt đổi mật khẩu lần đầu).
2. Tên và mật khẩu phải đúng quy tắc ở bảng [A7](#a7-file-env-và-các-biến-môi-trường). Sai thì app **không khởi động** và in "Không thể khởi tạo ADMIN: …" (xem [E1](#e1-lỗi-khi-khởi-tạo-bước-a)).
3. Đã có người dùng thì hai biến này **không còn tác dụng**. Muốn đổi mật khẩu: **QUẢN TRỊ → Tài khoản của tôi**, hoặc lệnh `reset` ở [B6](#b6-quản-lý-tài-khoản-bằng-dòng-lệnh). Sau khi đăng nhập được, nên xoá `ADMIN_PASSWORD` khỏi Render (tuỳ chọn).
4. Tạo người khác: **QUẢN TRỊ → Người dùng → Thêm tài khoản** → nhập tên đăng nhập, họ tên, vai trò → **Tạo tài khoản**. App hiện **"Mật khẩu tạm"** đúng **một lần** (chép lại rồi bấm **Tôi đã ghi lại**). Người đó đăng nhập lần đầu sẽ bị đưa tới trang **Đổi mật khẩu**.
5. Có thể tạo hàng loạt bằng dòng lệnh ([B6](#b6-quản-lý-tài-khoản-bằng-dòng-lệnh)).

### A9. Database tự tạo bảng (migration) và luật khi thêm bảng

Thư mục `migrations/` có các file `0001_…sql` đến `0022_…sql`. Mỗi lần khởi động, app tự chạy file nào database chưa có và ghi vào bảng `_sqlx_migrations`. **Không cần chạy tay.**

| Tình huống | App làm gì |
|---|---|
| Database thiếu migration | Tự chạy |
| Database có migration **mới hơn** code (vd máy mình chạy bản mới trên database chung) | Vẫn chạy; ghi WARN vào log; Admin thấy **băng vàng** ở QUẢN TRỊ |
| File migration đã chạy bị **sửa** (checksum lệch), hoặc migration chạy dở | **Dừng**, in "Chạy migration thất bại: …" |

Luật khi viết migration mới (người phát triển):
1. Database có thể bị dùng chung giữa bản mới và bản cũ, nên migration mới chỉ được **THÊM**: bảng, cột (có `DEFAULT` nếu `NOT NULL`), index.
2. Không xoá/đổi tên bảng hoặc cột trong cùng đợt thêm tính năng dùng nó; muốn xoá thì làm ở đợt sau, khi mọi nơi đã chạy bản mới.
3. Cột mới `NOT NULL` phải có `DEFAULT` (bản cũ INSERT không biết cột này).
4. Không sửa file migration đã chạy (đổi checksum ⇒ app dừng). Muốn sửa thì thêm file migration mới. File `.sql` trong `migrations/` luôn dùng dòng kết thúc LF (`.gitattributes` đã ép; Windows dùng CRLF sẽ làm lệch checksum nếu bỏ qua file này).
5. Gỡ một thay đổi có migration: gỡ phần **code**, **giữ lại file migration**.
6. Số migration tăng dần; luôn kéo code mới ([B2](#b2-lấy-code-và-đồng-bộ-code-mới)) trước khi thêm file mới.

> ⚠ **Không xoá dòng nào trong bảng `_sqlx_migrations`** để "cho hết lỗi": làm vậy app sẽ chạy lại migration và hỏng dữ liệu.

### A10. Danh sách kiểm tra sau khi khởi tạo

- [ ] Neon có 2 branch: một cho web, một (`dev`) cho máy mình.
- [ ] Khoá JSON để ở `secrets/google-sa.json` (máy) và trong biến `GOOGLE_SA_KEY_JSON` (Render).
- [ ] Đã bật **Google Sheets API** và **Google Drive API** trong đúng project của khoá.
- [ ] Đã chia sẻ đủ file/thư mục cho email Service Account, đúng quyền ([A5](#a5-chuẩn-bị-google-sheet-và-thư-mục-drive)).
- [ ] `.env` đủ biến bắt buộc; Render đủ biến ([C3](#c3-biến-môi-trường-trên-render)).
- [ ] Đăng nhập Admin được.
- [ ] **QUẢN TRỊ → Nguồn dữ liệu** thấy email Service Account và bấm **Kiểm tra kết nối** ra màu xanh.

## B. Chạy ứng dụng trên máy cá nhân

Mục tiêu: mở app ở `http://127.0.0.1:3000` trên máy mình để xem/thử trước khi đẩy lên web. **Windows là chính** (PowerShell); macOS ghi ngắn bên cạnh.

> **Về độ tin cậy:** các bước Windows dưới đây dựa trên tài liệu chính thức (rustup, aws-lc-rs, cargo-leptos) và **chưa được chạy thử trên máy Windows** (máy kiểm thử của nhóm là macOS). Nếu gặp lỗi khác, ghi lại câu lỗi và gửi nhóm ([E5](#e5-không-tự-sửa-được-gửi-gì-cho-nhóm)) để bổ sung vào [E2](#e2-lỗi-khi-chạy-trên-máy-mình-bước-b).
> Lệnh `cargo`, `git`, `rustup` giống nhau trên cả hai hệ.

### B1. Cài công cụ

Nguồn chính thức: [rustup trên Windows (MSVC)](https://rust-lang.github.io/rustup/installation/windows-msvc.html), [rustup.rs](https://rustup.rs), [yêu cầu của aws-lc-rs trên Windows](https://aws.github.io/aws-lc-rs/requirements/windows.html), [cargo-leptos](https://github.com/leptos-rs/cargo-leptos), [Git for Windows](https://git-scm.com/download/win).

**Windows (PowerShell) — chưa chạy thử trên Windows:**

1. Cài **Visual Studio 2022 Build Tools** (hoặc Community), tích chọn workload **"Desktop development with C++"**. Không có bước này, Rust không liên kết (link) được chương trình. Bước 2 có thể tự cài giúp. Bản Community miễn phí cho cá nhân; dùng cho công ty thì xem giấy phép của Microsoft.
2. Tải `rustup-init.exe` từ https://rustup.rs → chạy → chọn mặc định (phím `1`). **Đóng rồi mở lại PowerShell.** Kiểm: `rustc --version` và `cargo --version` đều in ra phiên bản.
3. Cài **Git for Windows** (hoặc GitHub Desktop). Kiểm: `git --version`.
4. Thư viện mã hoá (`aws-lc-rs`) cần **NASM** trên Windows. Chọn một trong hai cách:
   - Cài NASM từ https://www.nasm.us và thêm thư mục cài vào `PATH`; **hoặc**
   - Mỗi lần mở PowerShell để build, chạy trước: `$env:AWS_LC_SYS_PREBUILT_NASM = "1"` (dùng bản NASM dựng sẵn). Muốn đặt vĩnh viễn: Settings → System → About → Advanced system settings → Environment Variables → New, tên `AWS_LC_SYS_PREBUILT_NASM`, giá trị `1`.
   - Không cần CMake (chỉ chế độ FIPS mới cần).
5. Lấy code về ([B2](#b2-lấy-code-và-đồng-bộ-code-mới)), mở PowerShell **trong thư mục repo**, rồi: `rustup toolchain install nightly` và `rustup target add wasm32-unknown-unknown --toolchain nightly`. Repo có `rust-toolchain.toml` (`channel = "nightly"`) nên mọi lệnh `cargo` trong thư mục repo tự dùng bản nightly.
6. Cài cargo-leptos **đúng bản 0.3.12**: `cargo install cargo-leptos --version 0.3.12 --locked`. Lệnh này biên dịch tại chỗ, thường mất khoảng 5–15 phút (ước lượng, chưa đo trên Windows). Kiểm: `cargo leptos --version`. Lý do dùng `--locked` và đúng bản: `Dockerfile` trên Render cũng dùng 0.3.12.
7. (Khuyên) `git config --global core.longpaths true` — đường dẫn trong thư mục `target\` có thể rất dài (khuyến nghị chung, chưa gặp lỗi thật).
8. Về xuống dòng (CRLF/LF): Git for Windows mặc định đổi xuống dòng. File `.gitattributes` của repo ép `migrations/*.sql` dùng LF (vì checksum migration tính theo từng byte). ⚠ **Không xoá `.gitattributes`; không mở rồi lưu lại file trong `migrations\` bằng trình soạn thảo tự đổi xuống dòng.**
9. Tailwind (tạo CSS): **không cần cài**; lần build đầu cargo-leptos tự tải (cần Internet).

**macOS (đã chạy thử):** `xcode-select --install`; cài rustup theo https://rustup.rs; làm bước 5–6 như trên; không cần NASM. Nếu build báo thiếu `cmake`: `brew install cmake` (`Dockerfile` cài `cmake` trong ảnh build).

### B2. Lấy code và đồng bộ code mới

Lần đầu: `git clone https://github.com/<tài-khoản-GitHub>/tech-gop-new.git` rồi `cd tech-gop-new` (hoặc GitHub Desktop → File → Clone repository). Về sau, khi có bản code mới trên GitHub và muốn xem trên máy mình, chọn **một** trong ba cách (phím tắt dưới đây là của Windows; macOS dùng Cmd thay Ctrl).

**Trước khi kéo code:**
1. Nếu bạn có sửa gì trên máy mà chưa commit, hãy commit hoặc gửi cho nhóm trước.
2. Không chắc thì nhắn bot trong nhóm Code Together, đừng kéo vội.

**Cách 1 — GitHub Desktop:**
1. Mở GitHub Desktop, chọn repo `tech-gop-new`.
2. Bấm **Fetch origin**.
3. Nếu nút đổi thành **Pull origin** thì bấm tiếp.

**Cách 2 — VS Code:**
1. Mở thư mục repo bằng VS Code.
2. Góc dưới bên trái (cạnh tên nhánh `main`) bấm **Sync Changes**.
3. Hoặc mở Source Control (Ctrl+Shift+G), bấm `…` rồi chọn **Pull**.

**Cách 3 — dòng lệnh:**
1. Mở terminal, `cd` vào thư mục repo.
2. Chạy `git pull`.

**Chạy lại app sau khi kéo:**
1. Nếu `cargo leptos watch` đang chạy, nó tự build lại. Đợi dòng `listening on` rồi tải lại trình duyệt.
2. Nếu báo lỗi hoặc chưa chạy: bấm Ctrl+C rồi chạy lại `cargo leptos watch`.
3. Mở `http://127.0.0.1:3000`.

**Khi bị báo xung đột:**
1. Nếu thấy chữ "conflict", "would be overwritten" hoặc "diverged" thì dừng lại.
2. **Không xoá file, không bấm Discard.**
3. Chụp màn hình rồi gửi vào nhóm Code Together.

### B3. File .env cho máy mình

1. Windows: `Copy-Item .env.example .env`, rồi `notepad .env` (hoặc mở bằng VS Code). macOS: `cp .env.example .env`.
2. `DATABASE_URL` = chuỗi của branch **`dev`** trên Neon ([A3](#a3-tạo-database-neon)). Cách khác: PostgreSQL cài trên máy (Windows: bộ cài tại https://www.postgresql.org/download/windows/, tạo database `tech_dev` bằng pgAdmin; macOS: `brew install postgresql@17` rồi `createdb tech_dev`), chuỗi dạng `postgres://postgres:<mật-khẩu>@localhost:5432/tech_dev`.
   Cách Neon `dev` đơn giản hơn nên được khuyên.
3. `ADMIN_USERNAME`, `ADMIN_PASSWORD`: theo quy tắc ở [A7](#a7-file-env-và-các-biến-môi-trường).
4. `COOKIE_SECURE=false`; **không** bật `TRUST_PROXY`; `MAIL_*` để trống nếu không dùng quét mail.
5. Khoá Google: `GOOGLE_SA_KEY_FILE=secrets/google-sa.json` (dấu `/` dùng được trên Windows; đường dẫn tính từ thư mục chạy lệnh = gốc repo). Đường dẫn tuyệt đối nên viết dạng `C:/Users/ten/…/google-sa.json` (dùng `/` để tránh lỗi dấu `\` trong `.env`; chưa chạy thử trên Windows).
6. Lưu file đúng tên `.env` (Notepad có thể tự thêm `.txt` — xem [E2](#e2-lỗi-khi-chạy-trên-máy-mình-bước-b)).

### B4. Chạy và mở app

1. Mở PowerShell/Terminal **tại thư mục repo** (Windows: mở thư mục trong Explorer → chuột phải → **Open in Terminal**; hoặc `cd C:\đường\dẫn\tech-gop-new`).
2. (Windows, nếu chọn cách không cài NASM) chạy `$env:AWS_LC_SYS_PREBUILT_NASM = "1"`.
3. Chạy `cargo leptos watch`.
4. Lần đầu build **lâu** (thường 10–30 phút, ước lượng; Windows có thể lâu hơn; Windows Defender có thể làm chậm thêm). Lần sau nhanh hơn nhiều.
5. Thấy dòng `listening on http://127.0.0.1:3000` → mở trình duyệt `http://127.0.0.1:3000` → hiện trang **Đăng nhập**. Đăng nhập bằng `ADMIN_USERNAME`/`ADMIN_PASSWORD` trong `.env`. Windows có thể hiện hộp Firewall hỏi quyền mạng → chọn **Private networks** (có thể).
6. Sửa file và lưu (Ctrl+S): app tự build lại và trang tự tải lại (cổng phụ 3001).
7. Dừng app: **Ctrl+C** ở cửa sổ đó. ⚠ Không dùng lệnh tắt tiến trình hàng loạt (`taskkill /IM …`, `killall`, `pkill`) — có thể tắt nhầm chương trình khác.
8. (Tuỳ chọn) Chạy giống bản web: `cargo leptos build --release` rồi `cargo leptos serve --release`.

Các dòng log khi khởi động thành công (theo thứ tự):

| Dòng log | Nghĩa |
|---|---|
| `Pool database: idle_timeout=240s…` | Cấu hình kết nối database |
| `Kết nối database thành công: PostgreSQL …` | Đã kết nối được database (và đã chạy migration) |
| `Cấu hình bảo mật: …` | Chế độ cookie/HSTS/CSP đang dùng |
| `File giao diện: hash bật` | Tên file giao diện có hash |
| `listening on http://127.0.0.1:3000` | Sẵn sàng; mở trình duyệt |

### B5. Chạy kiểm thử (test)

```powershell
# Test không cần database (an toàn)
cargo test --features ssr --lib --bins --tests -- --test-threads=1
# Kiểm phần chạy trên trình duyệt (WASM)
cargo check --lib --no-default-features --features hydrate --target wasm32-unknown-unknown
# Build đầy đủ như Render
cargo leptos build --release
```

- **Đừng** dùng `cargo test --features ssr` (không có `--lib --bins --tests`): lệnh đó biên dịch cả `examples/import.rs` đang lỗi (công cụ nhập Excel cũ đã bỏ).
- `--test-threads=1`: các test database dùng chung một database, chạy song song sẽ báo lỗi giả.
- Test cần database chỉ chạy khi có `TEST_DATABASE_URL`; không đặt thì tự bỏ qua (vẫn báo đạt). Muốn chạy: tạo một database thử riêng (vd `tech_test`, hoặc một branch Neon riêng tên `test`), rồi chỉ trong cửa sổ đó:
  Windows `$env:TEST_DATABASE_URL = "postgres://postgres:<mật-khẩu>@localhost:5432/tech_test"`; macOS `export TEST_DATABASE_URL=postgres://localhost/tech_test`. Biến mất khi đóng cửa sổ (an toàn).
- > ⚠ **Test có database sẽ XOÁ SẠCH database được trỏ tới** (`DROP SCHEMA public CASCADE`). Chỉ đặt `TEST_DATABASE_URL` vào database thử tạo riêng. **Không bao giờ** trỏ vào database của bản web hay branch `dev` đang có dữ liệu, và **không** đặt biến này vĩnh viễn trong Environment Variables của Windows.
- GitHub Actions "Rust" (`.github/workflows/rust.yml`) chỉ build phần mặc định (không có `ssr`): dấu ✓ xanh trên GitHub **không** có nghĩa là Render build được. Phép thử thật là `cargo leptos build --release`.

### B6. Quản lý tài khoản bằng dòng lệnh

Chạy ở gốc repo (cần `.env` có `DATABASE_URL`). Ba vai trò: `ADMIN`, `EDITOR`, `VIEWER`.

```powershell
cargo run --features ssr --example users -- create --username <tên> --name "<họ tên>" --role <ADMIN|EDITOR|VIEWER>
cargo run --features ssr --example users -- list
cargo run --features ssr --example users -- reset --username <tên>
cargo run --features ssr --example users -- unlock --username <tên>
cargo run --features ssr --example users -- bulk
```

- `create`/`reset` in ra mật khẩu tạm; người dùng phải đổi khi đăng nhập. `unlock` mở khoá đăng nhập tạm thời. `bulk` đọc `data/users.csv` và ghi `data/mat_khau_tam.csv` (thư mục `data/` bị `.gitignore` chặn; file mật khẩu tạm không được đưa lên GitHub).
- ⚠ Lệnh tác động vào database trong `DATABASE_URL` của `.env`. Muốn sửa tài khoản trên **bản web**, tạm đặt `DATABASE_URL` = chuỗi Neon của branch web, làm xong đổi lại ngay.
- `examples/import.rs` (nhập Kế hoạch năm/Lịch tuần cũ) **không dùng được nữa**.

### B7. Gửi thay đổi lên GitHub

1. Chạy thử ở máy mình ([B4](#b4-chạy-và-mở-app)) và test ([B5](#b5-chạy-kiểm-thử-test)) trước.
2. VS Code → Source Control (Ctrl+Shift+G) → gõ nội dung ngắn vào ô Message (vd "Đổi tên app trên trang chủ") → **Commit** → **Sync Changes**. Hoặc GitHub Desktop: **Commit to main** → **Push origin**.
3. Nhắn nhóm "đã đẩy sửa giao diện" để bot thêm dòng vào `docs/nhat-ky-giao-dien.md`.

> ⚠ **Push lên `main` là deploy thật**, tốn một lần build trên Render (~18–20 phút) ([C5](#c5-phút-build-giới-hạn-mỗi-tháng)). Gom nhiều thay đổi rồi push một lần; sửa tài liệu cũng tốn một lần build.

## C. Chạy trên web (Render) cho người dùng

### C1. Đường đi của một lần cập nhật

1. Bạn (hoặc bot) push lên nhánh `main` của GitHub.
2. Render thấy commit mới (nếu **Auto-Deploy** bật) → build ảnh Docker theo `Dockerfile` (giai đoạn 1 biên dịch, khoảng 18–20 phút ở gói miễn phí; giai đoạn 2 là ảnh chạy nhỏ).
3. Render khởi động `/app/maintenance_dashboard`, rồi gọi `/healthz` (trả `ok`, **không** chạm database).
4. Đạt ⇒ người dùng chuyển sang bản mới. Không đạt ⇒ **bản cũ vẫn chạy**.
5. Khi khởi động, app tự chạy migration mới ([A9](#a9-database-tự-tạo-bảng-migration-và-luật-khi-thêm-bảng)).

### C2. Tạo service Render lần đầu

Chọn một trong hai cách (tên nút trên Render có thể khác chút theo thời gian):

- **(a) Blueprint:** **New → Blueprint** → chọn repo → Render đọc `render.yaml` (service `maintenance-dashboard`, Docker, gói free, vùng Singapore, healthcheck `/healthz`) → điền các biến đánh dấu `sync: false` ([C3](#c3-biến-môi-trường-trên-render)) → Apply.
- **(b) Web Service:** **New → Web Service** → chọn repo → Language **Docker** → Region **Singapore** → Instance **Free** → Health Check Path `/healthz` → nhập biến môi trường bằng tay.

`render.yaml` **không** tạo database (database là Neon). Sau khi tạo, vào **Settings** kiểm tra **Auto-Deploy** đang bật và nhánh là `main`. Render cấp địa chỉ dạng `https://ten-app-cua-ban.onrender.com` (địa chỉ minh hoạ — địa chỉ thật xem trong Render).

### C3. Biến môi trường trên Render

Vào service → **Environment**. Đổi biến xong lưu lại; Render tự khởi động lại.

| Nhóm | Biến | Giá trị |
|---|---|---|
| **Phải nhập tay** | `DATABASE_URL` | Chuỗi Neon của branch **web** ([A3](#a3-tạo-database-neon)) |
| | `ADMIN_USERNAME`, `ADMIN_PASSWORD` | Admin đầu tiên ([A8](#a8-tài-khoản-admin-đầu-tiên-và-người-dùng)); chỉ dùng khi bảng `users` trống |
| | `GOOGLE_SA_KEY_JSON` | Cả nội dung file JSON khoá ([A4](#a4-lấy-khóa-google-service-account)) |
| | `MAIL_HOST`, `MAIL_USER`, `MAIL_PASSWORD` | Chỉ khi dùng quét mail |
| **Có sẵn trong `render.yaml`** | `APP_ENV` | `production` |
| | `COOKIE_SECURE` | `true` |
| | `TRUST_PROXY` | `true` |
| | `CLIENT_IP_HEADER` | `cf-connecting-ip` |
| | `CSP_MODE` | `report` |
| | `RUST_LOG` | `info` |
| | `MAIL_PORT`, `MAIL_TLS`, `MAIL_SUBJECT_PREFIX`, `MAIL_ACCEPT_INVALID_CERTS`, `MAIL_INITIAL_SINCE_DAYS` | Mặc định như bảng [A7](#a7-file-env-và-các-biến-môi-trường) |
| **Không đặt** | `PORT` | Render tự đặt |
| | `GOOGLE_SA_KEY_FILE`, `TEST_DATABASE_URL`, `GOOGLE_*_API_BASE` | Chỉ dùng trên máy mình/test |
| | `GOOGLE_SHEET_ID`, `GOOGLE_SHEET_RANGE` | Không còn dùng — để trống |

### C4. Auto-Deploy, Manual Deploy, xem Events và Logs

- **Auto-Deploy:** Settings → Build & Deploy → **Auto-Deploy** = On Commit ⇒ mỗi commit mới của `main` tự deploy. Kiểm một lần sau khi tạo service.
- **Manual Deploy:** nút **Manual Deploy** → "Deploy latest commit" (deploy lại commit mới nhất) hoặc "Clear build cache & deploy" (khi build lỗi lạ do cache).
- Tab **Events:** lịch sử deploy, trạng thái Live/Failed, thông báo như "Build blocked…".
- Tab **Logs:** log của app; có ô tìm kiếm.

### C5. Phút build (giới hạn mỗi tháng)

Gói miễn phí có **500 phút build mỗi tháng** (theo gói miễn phí, 12/2026 — kiểm lại ở Render → Billing). Mỗi lần build app này mất khoảng 18–20 phút ⇒ chỉ khoảng 25 lần/tháng.

- Hết phút: Render báo "Build blocked … run out of pipeline minutes". **Bản đang chạy vẫn chạy**, nhưng không lên được bản mới tới tháng sau (hoặc đến khi nâng gói).
- Vì vậy: **gom nhiều thay đổi rồi push một lần**; không push chỉ để thử (thử ở máy mình — [B4](#b4-chạy-và-mở-app)); sửa README cũng tốn một lần build.
- Trong lúc hết phút vẫn có thể push `main`; xem bản mới bằng cách chạy ở máy mình, Render sẽ tự build commit mới nhất khi có lại phút.

### C6. Gói miễn phí tự ngủ và cách giữ thức

Gói miễn phí tự ngủ sau khoảng 15 phút không ai mở (theo gói miễn phí, 12/2026 — kiểm lại trên trang Render). Lần mở sau phải chờ khởi động lại (thường 30 giây đến vài phút); Neon cũng có thể đang ngủ (kết nối đầu chậm vài giây; quá 20 giây thì app thoát và Render tự thử lại).

Khi web ngủ, **đồng bộ Google Sheet tự động cũng dừng**; thức dậy sẽ chạy bù.

Giữ thức (tuỳ chọn, cách làm thường dùng, **chưa kiểm chứng** trong dự án): đăng ký UptimeRobot → **Add New Monitor** → loại HTTP(s) → URL `https://ten-app-cua-ban.onrender.com/healthz` → Interval 5 phút (theo gói miễn phí, 12/2026 — kiểm lại) → Create.
`/healthz` không đụng database nên ping không đánh thức Neon; nhưng khi web luôn thức, bộ đồng bộ nền kiểm tra database tối đa 10 phút một lần nên Neon ít được ngủ hơn — kiểm lại giới hạn giờ chạy của gói Render/Neon trên trang của họ.

### C7. Cập nhật có migration: thứ tự an toàn

1. Xem commit sắp đẩy có file mới trong thư mục `migrations/` không.
2. Nếu có: **sao lưu** database web ([C9](#c9-sao-lưu-và-khôi-phục-database-neon)).
3. Push → chờ Events báo **Live**.
4. Làm [C10](#c10-kiểm-tra-sau-mỗi-lần-deploy).
5. Nếu máy mình trỏ chung database với web (không khuyên): kéo code mới về ([B2](#b2-lấy-code-và-đồng-bộ-code-mới)) trước khi chạy app ở máy mình.

### C8. Quay lại bản cũ (rollback)

- Render → **Events** → chọn một deploy cũ → nút **Rollback** (hoặc tương đương; tên nút theo giao diện Render hiện có). Rollback có thể tốn thêm phút build nếu Render phải build lại.
- Bản cũ chạy được trên database mới nhờ TASK-109 (chỉ hiện băng vàng cho Admin).
- Gỡ một thay đổi trong code: `git revert` **phần code nhưng giữ lại file migration** (nếu xoá file migration, app báo thiếu migration). Không dùng `git revert` nguyên commit khi commit đó có file migration.

### C9. Sao lưu và khôi phục database Neon

- **Sao lưu nhanh:** Neon → Branches → tạo branch từ branch web, tên `backup-AAAAMMDD` (bản chụp tức thời).
- **Khôi phục:** dùng chức năng **Restore** của Neon về thời điểm trước (trong giới hạn lưu lịch sử của gói — kiểm lại trên trang Neon), hoặc trỏ `DATABASE_URL` trên Render sang branch backup.
- Tuỳ chọn: `pg_dump "<chuỗi kết nối>" > backup.sql` (cần cài PostgreSQL client).
- ⚠ File backup chứa dữ liệu thật — không để trong repo.

### C10. Kiểm tra sau mỗi lần deploy

1. Mở `https://ten-app-cua-ban.onrender.com/healthz` → thấy `ok`.
2. Mở trang chủ → bị đưa về `/login`; đăng nhập Admin được.
3. QUẢN TRỊ → không có băng vàng về migration.
4. Xem nguồn trang `/login` (Ctrl+U) có file dạng `maintenance_dashboard.<chuỗi>.wasm` (tên có hash).
5. Ai đang mở sẵn tab từ trước deploy: bấm F5 một lần. Thanh xanh mảnh ở đầu trang nghĩa là đang tải; băng "Ứng dụng gặp lỗi hoặc vừa được cập nhật. Tải lại trang" ⇒ bấm **Tải lại trang**.

### C11. Bảo mật

- Không commit `.env`; không đưa file khoá Google (JSON/private key) vào frontend hay vào repo; không gửi `DATABASE_URL` hoặc mật khẩu mail cho người khác.
- `GOOGLE_SA_KEY_JSON` chỉ nằm ở biến môi trường của Render.
- Repo **công khai**: không ghi Sheet ID, email thật, địa chỉ Render thật hay tên khách vào code/README/SQL.
- Đăng nhập: khoá tạm sau 5 lần sai cho một tên hoặc 30 lần cho một địa chỉ IP trong 15 phút; phiên đăng nhập 7 ngày.

## D. Sử dụng giao diện

*(Phần này được viết ở commit kế tiếp của cùng task.)*

### D1. Vai trò, bộ phận và quyền

### D2. Khung chung: thanh trên, menu, đổi ứng dụng, điện thoại

### D3. Từng màn hình: làm gì, ai thấy, dữ liệu lấy từ đâu

### D4. Bảo trì: kế hoạch tự tính, lịch sử, nhập/xuất

### D5. Sửa chữa

### D6. Lịch tiệc

### D7. Hồ sơ kỹ thuật

### D8. Quản trị (Cài đặt): từng tab

### D9. Nguồn dữ liệu và đồng bộ Google Sheet

### D10. Bật/tắt ứng dụng và tính năng; phân quyền theo bộ phận

### D11. Cách thay đổi giao diện
## E. Sửa lỗi

*(Phần này được viết ở commit kế tiếp của cùng task.)*

### E0. Công cụ kiểm tra (dùng cho mọi lỗi)

### E1. Lỗi khi khởi tạo (bước A)

### E2. Lỗi khi chạy trên máy mình (bước B)

### E3. Lỗi khi triển khai và chạy trên Render (bước C)

### E4. Lỗi khi sử dụng (bước D)

### E5. Không tự sửa được: gửi gì cho nhóm
## Phụ lục

*(Phần này được viết ở commit kế tiếp của cùng task.)*

### Tài liệu khác trong repo

### Cấu trúc thư mục code
