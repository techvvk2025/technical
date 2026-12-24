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
- App **không** tự tạo database: database là Neon, Render chỉ chạy app (`render.yaml` không khai báo database; hướng dẫn cũ nói "Render tạo PostgreSQL" là sai).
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

Với bản web, dùng một database Neon **mới, trống**; đừng trỏ vào database của bản Event Visual cũ (bảng `users`/`sessions` cũ khác kiểu dữ liệu) nếu chưa sao lưu và chưa đối chiếu.

App tự tạo mọi bảng ở lần chạy đầu ([A9](#a9-database-tự-tạo-bảng-migration-và-luật-khi-thêm-bảng)); **không cần chạy SQL tay**.

### A4. Lấy khóa Google Service Account

Service Account là "tài khoản robot" của Google. Ứng dụng dùng nó để đọc/ghi Sheet và Drive. Làm một lần:

1. Mở console.cloud.google.com → chọn hoặc tạo một project.
2. **APIs & Services → Library**: tìm và bật **Google Sheets API**; tìm và bật **Google Drive API** (Drive cần cho Hồ sơ kỹ thuật và ảnh của Sửa chữa).
3. **IAM & Admin → Service Accounts → Create service account** → đặt tên → bỏ qua phần cấp vai trò → **Done**.
4. Bấm vào Service Account vừa tạo → thẻ **Keys** → **Add key → Create new key** → chọn **JSON** → file `.json` được tải về.
5. > ⚠ File này **là mật khẩu**: không gửi qua chat/email, không đưa vào repo.
6. **Thêm khóa vào app:** đăng nhập Admin → **QUẢN TRỊ › Nguồn dữ liệu › Cài đặt › A. Khóa Google › + Thêm khóa** → chọn file `.json` vừa tải (hoặc dán nội dung). Khóa lưu trong database (không nằm trong `.env`, không nằm trong repo). Máy mình và Render dùng database khác nhau thì thêm khóa ở mỗi nơi.
7. Email của Service Account (dạng `…@….iam.gserviceaccount.com`) hiện ở tab **Cài đặt** (mục A) và ở từng nguồn trong **QUẢN TRỊ → Nguồn dữ liệu**. Dùng email này để chia sẻ file ([A5](#a5-chuẩn-bị-google-sheet-và-thư-mục-drive)).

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

Chỉ cần nếu dùng **Lịch tuần** của Lịch tiệc. App đọc hộp thư POP3 theo cấu hình ở **QUẢN TRỊ › Nguồn dữ liệu › Cài đặt › E. Cài đặt server** (máy chủ, cổng, bảo mật, tài khoản, mật khẩu, tiền tố tiêu đề, số ngày lấy mail lần đầu; có nút **Kiểm tra kết nối**). Chỉ lấy mail có tiêu đề bắt đầu bằng tiền tố đã cấu hình (mặc định `[beo.np.vvk]`) và đọc file PDF phiếu.

- App **không tự quét theo lịch**. Admin bấm **Quét ngay** hoặc **Quét mail mới (3 ngày gần đây)** ở **QUẢN TRỊ → Nguồn dữ liệu → Mail**.
- Lần quét đầu lấy mail trong số ngày gần nhất đã đặt ở mục E (mặc định 7).
- Không dùng mail thì không cần cấu hình gì ở mục E.

### A7. File .env và các biến môi trường

File `.env` ở gốc repo chứa cấu hình **cho máy mình**. Trên Render thì nhập các biến này ở mục Environment ([C3](#c3-biến-môi-trường-trên-render)).

1. Mở PowerShell tại thư mục repo, chạy: `Copy-Item .env.example .env` (macOS/Linux: `cp .env.example .env`).
2. Mở `.env` bằng Notepad (`notepad .env`) và điền theo bảng dưới.
3. ⚠ `.env` đã bị `.gitignore` chặn; **không gửi file này cho ai**, không dán nội dung vào chat.

`.env` chỉ có **3 biến** ở bảng dưới. Biến đã đặt sẵn trong terminal/hệ điều hành **thắng** giá trị trong `.env` (app đọc `.env` nhưng không ghi đè biến có sẵn).

| Biến | Loại | Mặc định | Ý nghĩa |
|---|---|---|---|
| `DATABASE_URL` | **Bắt buộc** | — | Chuỗi kết nối PostgreSQL (Neon). Thiếu thì app thoát với "Thiếu biến môi trường DATABASE_URL" |
| `ADMIN_USERNAME` | Bắt buộc **khi bảng `users` còn trống** | — | Tên ADMIN đầu tiên; tự đổi thành chữ thường; 3–32 ký tự `a-z 0-9 . _ -` |
| `ADMIN_PASSWORD` | Bắt buộc khi `users` trống | — | 10–128 ký tự; không chứa tên đăng nhập; không toàn chữ số/toàn một ký tự; không chứa mẫu dễ đoán (`password`, `matkhau`, `qwerty`, `12345678`, `admin123`, `changeme`…). Đã có người dùng thì **không đọc nữa** |
| `PORT` | Render tự đặt | — | Có `PORT` thì app nghe trên `0.0.0.0:PORT`; không có thì dùng `127.0.0.1:3000` |
| `LEPTOS_*` (6 biến) | Đặt sẵn trong `Dockerfile` | | Không sửa trên Render |

**Giá trị kỹ thuật cố định trong code** (từ TASK-219, không còn là biến môi trường; là giá trị đang chạy trên Render):

| Việc | Giá trị cố định |
|---|---|
| Cookie đăng nhập và HSTS | Có cờ `Secure` + HSTS, **trừ khi** địa chỉ truy cập (Host) là `localhost`, `127.0.0.1` hoặc `[::1]` (máy mình chạy http) — khi đó không `Secure`, không HSTS |
| Địa chỉ IP người dùng | Kết nối đến từ chính máy (loopback) ⇒ dùng địa chỉ kết nối, không tin tiêu đề; kết nối từ nơi khác (proxy của Render) ⇒ tin tiêu đề `cf-connecting-ip` |
| Chính sách nội dung (CSP) | Chỉ báo (`Content-Security-Policy-Report-Only`); bản debug (`cargo leptos watch`) thêm WebSocket tự tải lại, bản release thì không |
| Mức log | `info` |
| Đóng kết nối rỗi của pool | 240 giây (Neon cắt sau ~300 giây) |

**Biến chỉ cho kiểm thử** (không ghi vào `.env.example`, không đặt khi chạy thật): `TEST_DATABASE_URL`, `GOOGLE_SHEETS_API_BASE`, `GOOGLE_DRIVE_API_BASE`, `FAKE_*`.

> Các biến cũ `GOOGLE_SA_KEY_JSON`, `GOOGLE_SA_KEY_FILE`, `MAIL_*`, `GOOGLE_SHEET_ID/RANGE`, `APP_ENV`, `COOKIE_SECURE`, `TRUST_PROXY`, `CLIENT_IP_HEADER`, `CSP_MODE`, `RUST_LOG`, `DB_IDLE_TIMEOUT_SECS` **không còn được đọc**: còn đặt hay đã xóa trên Render đều không ảnh hưởng.

### A8. Tài khoản Admin đầu tiên và người dùng

1. Lần chạy đầu với database **trống**, app tạo ADMIN từ `ADMIN_USERNAME` / `ADMIN_PASSWORD` (không bắt đổi mật khẩu lần đầu).
2. Tên và mật khẩu phải đúng quy tắc ở bảng [A7](#a7-file-env-và-các-biến-môi-trường). Sai thì app **không khởi động** và in "Không thể khởi tạo ADMIN: …" (xem [E1](#e1-lỗi-khi-khởi-tạo-bước-a)).
3. Đã có người dùng thì hai biến này **không còn tác dụng**. Muốn đổi mật khẩu: **QUẢN TRỊ → Tài khoản của tôi**, hoặc lệnh `reset` ở [B6](#b6-quản-lý-tài-khoản-bằng-dòng-lệnh). Sau khi đăng nhập được, nên xoá `ADMIN_PASSWORD` khỏi Render (tuỳ chọn).
4. Tạo người khác: **QUẢN TRỊ → Người dùng → Thêm tài khoản** → nhập tên đăng nhập, họ tên, vai trò → **Tạo tài khoản**. Admin **không** nhập mật khẩu. Người đó mở trang đăng nhập, gõ tên đăng nhập, bấm **Đăng nhập** rồi tự **đặt mật khẩu lần đầu** (nhập hai lần) và vào luôn app. Bảng Người dùng hiện nhãn **"Chưa đặt mật khẩu"** cho tới khi họ đặt.
   - **Đặt lại mật khẩu** (menu ⋯ của người dùng) = đưa tài khoản về "chưa đặt" và đăng xuất mọi thiết bị; người dùng tự đặt lại ở lần đăng nhập tới.
   - Áp cho mọi vai trò tạo trong app (kể cả Admin). Tài khoản cũ còn mật khẩu tạm chưa đổi vẫn đăng nhập bằng mật khẩu tạm đó và bị đưa tới trang Đổi mật khẩu.
   - ⚠ Không có mã kích hoạt (Tuấn chọn, 2026-12-17): **ai biết tên đăng nhập của tài khoản "chưa đặt mật khẩu" có thể đặt mật khẩu trước người đó.** Giảm nhẹ: đặt thử sai bị giới hạn theo địa chỉ IP (30 lần trong 15 phút, tính chung với đăng nhập sai); tên đã bị khóa vì đăng nhập sai thì không đặt được, việc đặt được ghi nhật ký, Admin thấy nhãn "Chưa đặt mật khẩu" và đặt lại được bất cứ lúc nào. Khuyến nghị: chỉ tạo tài khoản khi người dùng sẵn sàng đăng nhập ngay.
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
- [ ] Khoá JSON đã thêm ở **Cài đặt › A. Khóa Google** (mỗi database một lần: máy mình và Render).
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
4. Không cần biến nào khác: cookie, HSTS, IP và mức log đã cố định trong code (máy mình chạy http ở `localhost`/`127.0.0.1` thì app tự bỏ cờ Secure và HSTS).
5. Khoá Google và cấu hình mail: thêm trên giao diện, ở **QUẢN TRỊ › Nguồn dữ liệu › Cài đặt** của database máy mình ([A4](#a4-lấy-khóa-google-service-account)). Không cần file `secrets/` hay biến nào trong `.env`.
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
cargo test --workspace --features ssr --lib --bins --tests -- --test-threads=1
# Kiểm phần chạy trên trình duyệt (WASM)
cargo check --lib --no-default-features --features hydrate --target wasm32-unknown-unknown
# Build đầy đủ như Render
cargo leptos build --release
```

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

- `create` và `bulk` tạo tài khoản **chưa có mật khẩu**: người dùng tự đặt ở lần đăng nhập đầu trên trang `/login` (xem A8). `reset` vẫn in ra mật khẩu tạm (dùng khi cần cấp cứu, người dùng phải đổi khi đăng nhập). `unlock` mở khoá đăng nhập tạm thời. `bulk` đọc `data/users.csv` (thư mục `data/` bị `.gitignore` chặn).
- ⚠ Lệnh tác động vào database trong `DATABASE_URL` của `.env`. Muốn sửa tài khoản trên **bản web**, tạm đặt `DATABASE_URL` = chuỗi Neon của branch web, làm xong đổi lại ngay.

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

Vào service → **Environment**. Đổi biến xong lưu lại; Render tự khởi động lại. Chỉ cần **3 biến** (nhập tay, đánh dấu `sync: false` trong `render.yaml`):

| Biến | Giá trị |
|---|---|
| `DATABASE_URL` | Chuỗi Neon của branch **web** ([A3](#a3-tạo-database-neon)) |
| `ADMIN_USERNAME`, `ADMIN_PASSWORD` | Admin đầu tiên ([A8](#a8-tài-khoản-admin-đầu-tiên-và-người-dùng)); chỉ dùng khi bảng `users` trống |

`PORT` do Render tự đặt, không nhập. Khóa Google, cấu hình mail nhập ở **QUẢN TRỊ › Nguồn dữ liệu › Cài đặt**.

#### Dọn các biến cũ trên service đã chạy (làm đúng THỨ TỰ này)

Service chạy từ trước TASK-219 còn các biến cũ. Từ bản TASK-219 app **không đọc** chúng nữa, nên xóa hay giữ đều chạy được. Nhưng **chưa xóa vội**: nếu phải quay về bản cũ (trước TASK-215/218) thì bản cũ cần lại các biến này.

1. **Trước khi deploy:** mở `/settings?tab=sources&o=cai-dat` trên Render. Mục **A. Khóa Google** có khóa ("Khóa chính" hoặc khóa đã thêm) trạng thái ✔; mục **E. Cài đặt server** có cấu hình Mail, bấm **Kiểm tra kết nối** ✔. **Thiếu thì dừng**: thêm khóa/cấu hình trên giao diện trước.
2. **Deploy** bản TASK-219 (push `main`). **Chưa xóa biến nào.**
3. Sau khi bản mới chạy: đăng nhập lại được; **Đồng bộ** một nguồn Bảo trì ✔; **Quét mail mới** ✔ (hoặc **Kiểm tra kết nối** ✔).
4. Lúc đó mới xóa trên Render (tab Environment, xóa **một lần** rồi lưu để chỉ khởi động lại một lần): `GOOGLE_SA_KEY_JSON`, `GOOGLE_SA_KEY_FILE` (nếu có), `GOOGLE_SHEET_ID`, `GOOGLE_SHEET_RANGE`, `MAIL_HOST`, `MAIL_PORT`, `MAIL_TLS`, `MAIL_USER`, `MAIL_PASSWORD`, `MAIL_SUBJECT_PREFIX`, `MAIL_ACCEPT_INVALID_CERTS`, `MAIL_INITIAL_SINCE_DAYS`, `APP_ENV`, `COOKIE_SECURE`, `TRUST_PROXY`, `CLIENT_IP_HEADER`, `CSP_MODE`, `RUST_LOG`, `DB_IDLE_TIMEOUT_SECS` (nếu có). **Giữ** `DATABASE_URL`, `ADMIN_USERNAME`, `ADMIN_PASSWORD`.
5. Sau khi khởi động lại: lặp lại bước 3.

Máy mình: `.env` chỉ giữ 3 biến, sau khi đã thêm khóa + mail trên giao diện của database máy mình.

> Rollback sau khi đã xóa biến: nếu phải quay về bản **trước TASK-215/218** thì đặt lại `GOOGLE_SA_KEY_JSON`, `MAIL_*` và các biến kỹ thuật (`APP_ENV=production`, `COOKIE_SECURE=true`, `TRUST_PROXY=true`, `CLIENT_IP_HEADER=cf-connecting-ip`, `CSP_MODE=report`, `RUST_LOG=info`) trước. Quay về bản TASK-215/218 (trước 219) thì khóa/mail đã nằm trong database nên không cần biến cho khóa và mail, chỉ cần 6 biến kỹ thuật như trên.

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
- Khoá Google và mật khẩu mail chỉ nằm trong database (không bao giờ hiện lại trên giao diện sau khi lưu), không nằm trong biến môi trường.
- Repo **công khai**: không ghi Sheet ID, email thật, địa chỉ Render thật hay tên khách vào code/README/SQL.
- Đăng nhập: khoá tạm sau 5 lần sai cho một tên hoặc 30 lần cho một địa chỉ IP trong 15 phút; phiên đăng nhập 7 ngày.

## D. Sử dụng giao diện

### D1. Vai trò, bộ phận và quyền

| Mã trong database | Tên trên màn hình | Làm được gì (chung) |
|---|---|---|
| `ADMIN` | **Admin** | Mọi thứ, kể cả ứng dụng/tính năng đang tắt; vào được QUẢN TRỊ |
| `EDITOR` | **Người quản trị** | Thêm/sửa/xử lý (thiết bị, lịch sử, xử lý sửa chữa, thêm hồ sơ…) |
| `VIEWER` | **Người theo dõi** | Xem; báo sửa chữa |

Thứ tự xét quyền khi một người mở một ứng dụng hoặc một tính năng:
1. **Admin luôn được.**
2. Ứng dụng hoặc tính năng đang **Tắt** ⇒ chặn mọi người khác.
3. **Ngoại lệ theo người**: "Luôn ẩn" chặn, "Luôn hiện" cho dùng.
4. Không có ngoại lệ: phải đúng vai trò, và nếu tính năng giới hạn bộ phận thì phải đúng bộ phận (người chưa có bộ phận bị chặn).

Công tắc chỉ **thu hẹp** quyền, không cấp quá mức tối thiểu có trong code. Chi tiết kỹ thuật: `read.md`.

Đăng nhập: sai 5 lần với một tên (hoặc 30 lần từ một IP) trong 15 phút thì bị khoá tạm, thông báo "Đăng nhập sai quá nhiều lần. Vui lòng thử lại sau … phút."; phiên đăng nhập 7 ngày; tài khoản mới (hoặc vừa được đặt lại) tự đặt mật khẩu ở lần đăng nhập đầu. Phần Lịch tiệc dùng chung tài khoản, cookie `md_session`, bảng `users` và `sessions` với phần Bảo trì.

### D2. Khung chung: thanh trên, menu, đổi ứng dụng, điện thoại

- **Thanh trên** (mọi trang sau đăng nhập): logo tròn, tên app, phụ đề, giờ (chỉ màn rộng), tên người dùng (bấm để mở Cài đặt), **Đăng xuất**. Trang **Đăng nhập** và **Đổi mật khẩu** không có thanh này.
- **Menu chính (6 mục):** TRANG CHỦ · BẢO TRÌ · SỬA CHỮA · LỊCH TIỆC · HỒ SƠ · QUẢN TRỊ. Mục của ứng dụng bị tắt hoặc người dùng không có quyền thì **ẩn**. QUẢN TRỊ chỉ hiện với Admin.
- **Menu con của BẢO TRÌ (7 mục):** Tổng quan, Thiết bị, Kế hoạch năm, Lịch tháng, Lịch sử, Sửa chữa, Nhập / Xuất.
- **Menu con của QUẢN TRỊ (8 tab):** Tài khoản của tôi, Người dùng, Bộ phận, Nhật ký thay đổi, Nhật ký tải dữ liệu, Nhật ký đăng nhập, Nguồn dữ liệu, Ứng dụng ([D8](#d8-quản-trị-cài-đặt-từng-tab)).
- **Đổi ứng dụng:**
  1. **Máy tính:** bấm mục ở menu chính.
  2. **Điện thoại** (màn hình hẹp hơn 768 px): hai hàng menu ẩn đi, thay bằng một **thanh nằm ngang ở dòng cuối màn hình**. Nút bên trái ghi tên ứng dụng đang mở (kèm mũi tên): bấm để mở danh sách ứng dụng, chọn một ứng dụng để chuyển; bấm ra ngoài hoặc chọn xong thì đóng. Cuối danh sách có **"Tất cả ứng dụng"** (đi tới `/apps`).
     Bên phải nút là các mục con của ứng dụng đang mở, vuốt ngang để xem hết.
  3. **Trang `/apps`** ("Ứng dụng — Chọn một ứng dụng để bắt đầu."): các thẻ ứng dụng bạn được vào. Ứng dụng đang tắt chỉ Admin thấy, kèm nhãn **"Đang tắt · chỉ quản trị viên thấy"**.
  4. Bị chặn thì được đưa về `/apps` kèm thông báo: `"<Tên ứng dụng>" đang tắt. Liên hệ quản trị viên nếu bạn cần dùng.` hoặc `Bạn không có quyền dùng "<…>". Liên hệ quản trị viên nếu bạn cần dùng.`
- **Ô chọn Năm**: có ở Trang chủ, Tổng quan, Kế hoạch năm, Lịch sử. Năm mặc định = năm hiện tại (giờ Việt Nam).
- Thiết bị trên điện thoại hiện dạng **danh sách thẻ**; khi trang tải chậm hơn 2 giây có **vòng tròn xoay ở góc phải dưới**.

### D3. Từng màn hình: làm gì, ai thấy, dữ liệu lấy từ đâu

Cột "Ai thấy" ghi tên tính năng và vai trò tối thiểu mặc định (Admin đặt lại được ở [D10](#d10-bậttắt-ứng-dụng-và-tính-năng-phân-quyền-theo-bộ-phận)). Mọi đường dẫn dưới đây đều bắt đăng nhập.

| Màn hình | Đường dẫn | Ai thấy | Làm được gì | Dữ liệu lấy từ đâu |
|---|---|---|---|---|
| Đăng nhập / Đổi mật khẩu | `/login`, `/change-password` | Mọi người | Vào hệ thống; đổi mật khẩu | Bảng `users`, `sessions`, `login_attempts` |
| Danh sách ứng dụng | `/apps` | Mọi người | Chọn ứng dụng | Cài đặt `app_settings`, `feature_settings` |
| **TRANG CHỦ** | `/` (cũ: `/overview`) | Mọi người (khối nào hiện tuỳ tính năng) | Thẻ số, biểu đồ tuần, Sắp đến hạn, Quá hạn, Theo nhóm thiết bị; Lịch tiệc 7 ngày tới, Lịch tiệc tháng; Hoạt động gần đây | Thiết bị `equipment` + lịch sử `maintenance_log_entries` (tự tính); `banquet_events`; nhật ký thay đổi và nhật ký nhập |
| BẢO TRÌ → Tổng quan | `/bao-tri/tong-quan` | Tổng quan — Người theo dõi | Số liệu bảo trì năm/tháng | Như trên |
| BẢO TRÌ → Thiết bị | `/equipment`, `/equipment/<mã>` | Xem thiết bị — Người theo dõi; **Thêm thiết bị / Sửa / Ẩn thiết bị** — Người quản trị | Danh sách, bộ lọc, chi tiết, kế hoạch và lịch sử của một thiết bị | `equipment`, `equipment_groups` (từ Google Sheet "Danh sách thiết bị" hoặc thêm tay) |
| BẢO TRÌ → Kế hoạch năm | `/maintenance/annual` | Người theo dõi | Lưới 12 tháng, **tự tính, chỉ xem/xuất** | Tính từ tần suất và lịch sử bảo trì (không lưu) |
| BẢO TRÌ → Lịch tháng | `/maintenance/monthly` | Người theo dõi | Lưới theo tuần, tự tính | Như trên |
| BẢO TRÌ → Lịch sử | `/maintenance/history` | Xem — Người theo dõi; **Thêm lần bảo trì / Xoá** — Người quản trị | Các lần bảo trì đã làm | `maintenance_log_entries` (Google Sheet / file CSV / nhập tay) |
| BẢO TRÌ → Sửa chữa | `/maintenance/repairs` | Người theo dõi | Lịch sử sửa chữa **chỉ xem** | `repair_log_entries` (Google Sheet loại "Sửa chữa") |
| BẢO TRÌ → Nhập / Xuất | `/import-export` | Xuất — Người theo dõi; **nhập CSV — Admin** | Xuất CSV/Excel; nhập lịch sử từ CSV (xem trước rồi xác nhận) | `import_logs`, `export_logs`; tải file qua `/export/*` |
| **SỬA CHỮA** | `/sua-chua` | Xem, Báo — Người theo dõi; Xử lý — Người quản trị; Duyệt hủy — Admin | Báo sửa, xác nhận, nhận sửa, ghi kết quả ([D5](#d5-sửa-chữa)). **Khác** "Sửa chữa" trong menu con BẢO TRÌ | `facility_repairs` và các bảng `facility_repair_*`; ghi ra Google Sheet, ảnh lên Drive |
| **LỊCH TIỆC** | `/events` (LỊCH THÁNG), `/events/week` (LỊCH TUẦN) | Người theo dõi | Xem lịch tháng/tuần ([D6](#d6-lịch-tiệc)) | `banquet_events` (Sheet "Lịch Banquet"); `events` (phiếu BEO từ mail) |
| Chi tiết tiệc | `/events/<số>`, `/events/<số>/stage`, `/events/<số>/xem-beo`, `/events/<số>/xem-layout`, `/events/<số>/pdf` | Người theo dõi | Phiếu BEO, mô phỏng sân khấu, xem PDF | `events`, `event_layouts`; ghép: `banquet_event_links` |
| **HỒ SƠ** | `/ho-so`, `/ho-so/<khoá>` | Xem — Người theo dõi; thêm/gia hạn — Người quản trị | Hồ sơ theo hạn ([D7](#d7-hồ-sơ-kỹ-thuật)) | Google Sheet + Drive trực tiếp; cài đặt `ho_so_settings`, nhật ký `ho_so_log` |
| Bộ phận của tôi | `/my-department` | Trưởng bộ phận | Xem/thêm/gỡ thành viên | `departments`, `users` |
| **QUẢN TRỊ** | `/settings?tab=<khoá>` | Admin | 8 tab ([D8](#d8-quản-trị-cài-đặt-từng-tab)) | Theo từng tab |

Các đường dẫn cũ vẫn mở được nhưng chuyển hướng: `/events/admin` → `/settings?tab=sources`; `/maintenance/facility-repairs` → `/sua-chua`.

### D4. Bảo trì: kế hoạch tự tính, lịch sử, nhập/xuất

**Kế hoạch bảo trì tự động.** Kế hoạch năm, Lịch tháng, thẻ "Cần bảo trì" ở Tổng quan, mục "Sắp đến hạn" và khung "Kế hoạch bảo trì" ở trang chi tiết thiết bị đều được **tự tính mỗi lần xem**, không nhập tay và không lưu lại. Hai trang chỉ để xem và xuất Excel/CSV.

Quy tắc tính (code: `src/server/auto_plan.rs`, mọi quy tắc có test):
1. Chỉ thiết bị đang quản lý **có tần suất bảo trì** (1 tháng, 3 tháng, 6 tháng, 1 năm…) mới được lên kế hoạch. "Không áp dụng" và "Chưa đặt" thì bỏ qua.
2. Lấy **ngày bảo trì gần nhất** của thiết bị trong Lịch sử bảo trì (khớp theo ID thiết bị, không phân biệt hoa/thường). Kỳ đến hạn = ngày gần nhất + 1 × tần suất, + 2 × tần suất… Ví dụ gần nhất 01/01/2026, tần suất 6 tháng: đến hạn 01/07/2026, rồi 01/01/2027.
3. Mỗi ô (tháng ở Kế hoạch năm, tuần ISO ở Lịch tháng): nếu Lịch sử **đã có ngày bảo trì trong ô** thì hiện **ngày đó** (xanh, dd/mm); chưa có mà có kỳ đến hạn rơi vào ô thì hiện **X** (vàng = chưa quá hạn, đỏ = ngày dự kiến đã qua); còn lại để trống.
4. Kỳ đã quá hạn mà chưa làm thì các kỳ sau cộng dồn (ngày gần nhất + 1×, 2×, 3×… tần suất); kỳ nào chưa làm đều hiện X.
5. Thiết bị có tần suất nhưng **chưa có dòng nào** trong Lịch sử: không lên lịch, hiện ghi chú "Chưa bảo trì".
6. Kỳ đến hạn **trước** ngày bảo trì gần nhất không được dựng lại (không có căn cứ).
7. "Quá hạn" = ngày dự kiến nhỏ hơn hôm nay (giờ Việt Nam). **Mọi dòng Lịch sử có ngày đều được tính là đã bảo trì, kể cả ngày sau hôm nay** (gõ nhầm năm sẽ làm lệch kỳ — sửa ngay trong sheet). Riêng **Thêm tay** và **Nhập CSV** từ chối ngày sau hôm nay.
8. Lịch tháng chia theo tuần thứ Hai đến Chủ nhật (số tuần ISO 8601). Tuần vắt qua hai tháng hiện ở cả hai tháng, mỗi tháng chỉ tính các ngày thuộc tháng đó (02/01/2027 chỉ nằm ở tháng 1/2027, tuần 53).

**Cách dùng:** để kế hoạch đúng cần (a) đặt tần suất cho thiết bị (trang Thiết bị → Sửa, hoặc cột `TẦN SUẤT BẢO TRÌ` trong sheet danh sách thiết bị), (b) đồng bộ sheet Lịch sử bảo trì ở **QUẢN TRỊ → Nguồn dữ liệu** ([D9](#d9-nguồn-dữ-liệu-và-đồng-bộ-google-sheet)).
Bộ lọc ở hai trang **áp dụng ngay** khi chọn (không có nút "Xem kết quả"): ô Tháng, ô Nhóm thiết bị, nút **Xóa bộ lọc** và 4 nút trạng thái **Tất cả / Đã lên kế hoạch / Quá hạn / Hoàn thành** kèm số lượt.

**Lịch sử bảo trì** (`/maintenance/history`) liệt kê các lần bảo trì đã làm. Mỗi dòng có **Nguồn**: *Google Sheet* (đồng bộ), *File nhập* (CSV ở Nhập / Xuất) hoặc *Nhập tay* (nút "Thêm lần bảo trì"). Cả ba nguồn đổ vào một bảng nên Kế hoạch năm, Lịch tháng và Tổng quan tự cập nhật.
Cột "Kỳ kế tiếp" = ngày bảo trì gần nhất + tần suất, chỉ hiện ở dòng gần nhất của mỗi thiết bị có tần suất. ID chưa có trong danh sách thiết bị hiện màu vàng (vẫn lưu, tự khớp khi thiết bị được thêm).

- **Thêm tay** (Người quản trị trở lên): bấm "Thêm lần bảo trì", chọn thiết bị, ngày (không được sau hôm nay), hình thức, nội dung. Trùng một dòng đã có (cùng ngày, ID, hình thức, nội dung — kể cả từ sheet) thì bị từ chối. **Xoá** chỉ áp dụng cho dòng nhập tay và dòng từ file; dòng từ Google Sheet sẽ được đồng bộ lại nên hãy sửa trong sheet.
  Mỗi lần thêm/xoá ghi vào Nhật ký thay đổi (đối tượng "Lịch sử bảo trì").
- **Nhập CSV** (Nhập / Xuất, chỉ Admin; dùng khi chưa đồng bộ được Google Sheet): **Tải file mẫu (CSV)**, điền, chọn file, xem trước (chưa ghi gì), rồi xác nhận. Cột giống sheet Lịch sử bảo trì:
  `NGÀY BẢO TRÌ`, `ID THIẾT BỊ` (bắt buộc), `HÌNH THỨC`, `NỘI DUNG BẢO TRÌ`, `NGƯỜI THỰC HIỆN`, `NGƯỜI HỖ TRỢ`, `GHI CHÚ`… Dòng lỗi (ngày sai, thiếu ID, ngày tương lai) bị bỏ qua, các dòng hợp lệ vẫn nhập. Nhập lại cùng file không nhân đôi.

**Việc không còn dùng nữa:** các bảng cũ `maintenance_plans`, `plan_months`, `maintenance_schedules`, `maintenance_executions` vẫn nằm trong database (dữ liệu nhập tay cũ) nhưng không còn được đọc hay hiển thị. Loại nhập Kế hoạch năm và Lịch tuần cũ đã bỏ.

**Mã tài sản:** giá trị đang hiển thị ở nhãn "Mã tài sản" (cột `model_code`) là mã do kế toán quyết định; tiêu đề "MÃ THIẾT BỊ" trong file xuất/nhập CSV giữ nguyên để nhập lại file đã xuất vẫn chạy.

Muốn đổi cách tính hoặc giao diện phần này, xem bảng "Muốn đổi cách tính / bảng của phần Bảo trì" ở [D11](#d11-cách-thay-đổi-giao-diện).

### D5. Sửa chữa

Ứng dụng **SỬA CHỮA** (`/sua-chua`) quản lý yêu cầu sửa thiết bị **và cơ sở vật chất** (cửa, bàn…). Nút **+ Báo sửa** ở đầu trang.

1. **Báo sửa:** chọn *Hạng mục sửa chữa*, (không bắt buộc) chọn thiết bị trong danh sách, ghi *Đối tượng cần sửa*, *Khu vực*, *Vị trí cụ thể*, *Mô tả chi tiết tình trạng*, *Số lượng*, *Mức độ yêu cầu*, chụp/chọn tối đa 4 ảnh → **Gửi yêu cầu**.
2. **Kỹ thuật xác nhận** (Người quản trị trở lên): mở **Chi tiết** → **Xác nhận thông tin** / **Cần bổ sung** / **Từ chối** (cần bổ sung và từ chối bắt buộc ghi chú).
3. **Nhận sửa:** nút **Nhận sửa** — một người nhận, có thể **Trả lại hàng đợi**.
4. **Ghi kết quả** (hộp "Kết quả sửa chữa"): Hoạt động bình thường · Thiếu vật tư · Chờ nhà thầu ngoài · Không thực hiện · Hư hỏng, không sửa được, đề xuất hủy · Tiếp tục sửa. "Thiếu vật tư" bắt nhập danh sách vật tư/thiết bị cần mua; "Không thực hiện" và "đề xuất hủy" bắt nhập lý do.
5. **Admin** duyệt đề xuất hủy: **Duyệt hủy thiết bị** (thiết bị chuyển sang Ngưng sử dụng) hoặc **Từ chối hủy**.

Ai thấy gì: Người theo dõi chỉ thấy yêu cầu của mình và của bộ phận mình; Người quản trị/Admin thấy tất cả. Nhóm lọc: **Chờ xử lý / Đang sửa / Đang chờ / Đã đóng / Tất cả**, có ô tìm kiếm và lọc theo hạng mục. Mỗi yêu cầu luôn lưu trong app và được ghi ra Google Sheet theo mẫu tiêu đề của bộ phận.
Cài đặt (Sheet, tab, thư mục ảnh, chu kỳ tự đồng bộ, hạng mục, khu vực): **Nguồn dữ liệu → nhóm "Sửa chữa"** (Admin).

### D6. Lịch tiệc

- Hai thẻ ở đầu trang: **LỊCH THÁNG** (từ Google Sheet "Lịch Banquet") và **LỊCH TUẦN** (phiếu BEO lấy từ mail, xem được mọi tuần; file BEO và layout của tiệc đã qua hơn 30 ngày thì tự xoá, thông tin vẫn giữ). Mục HÔM NAY luôn hiện đầu; Lịch tuần thu gọn các ngày đã qua (bấm mới mở).
- Tiệc trong Sheet **tự ghép** với phiếu BEO cùng ngày khi điểm khớp trên 80 % (giờ 20 + sảnh 30 + tên 50). Chưa ghép được thì hiện nhãn **"Tiệc chưa gửi beo"**. Admin bấm chip "khớp %" của tiệc để xem điểm, xác nhận hoặc đổi phiếu thủ công.
- Trang chi tiết có **CHI TIẾT BEO ▸**, **XEM LAYOUT ▸**, **MÔ PHỎNG SÂN KHẤU ▸**. Sân khấu lệch có dòng đỏ "Sân khấu lệch, xem kỹ layout sân khấu."
- Dữ liệu vào bằng **quét mail** ([A6](#a6-hộp-thư-nhận-phiếu-beo-tuỳ-chọn)) và **đồng bộ Sheet Banquet** ([D9](#d9-nguồn-dữ-liệu-và-đồng-bộ-google-sheet)); mỗi lần đồng bộ **thay toàn bộ** lịch Banquet (hộp xem trước liệt kê dòng sẽ bị xoá).
- Chỉ Admin quét mail/đồng bộ. Các trang Lịch chỉ để xem.

### D7. Hồ sơ kỹ thuật

- Trang **HỒ SƠ KỸ THUẬT** (`/ho-so`) liệt kê hồ sơ (giấy phép, kiểm định, hợp đồng, bảo hành) theo hạn, có 4 nhóm: **ĐÃ HẾT HẠN**, **SẮP HẾT HẠN (≤ N ngày)**, **CÒN HIỆU LỰC**, **CHƯA CÓ HẠN**, cùng **TỔNG HỒ SƠ**; có ô tìm theo tên và lọc **Loại hồ sơ**. Bấm **XEM HỒ SƠ ▸** để xem file lưu trên Drive.
- Nút **＋ THÊM FILE / HỒ SƠ** (Người quản trị trở lên): chọn hạng mục cần gia hạn hoặc tạo hạng mục mới, chọn file (tối đa 20 MB), ngày bắt đầu/kết thúc. App lưu file vào Drive (file cũ giữ lại thành BẢN CŨ) và ghi ngược vào Sheet. **App không bao giờ ghi cột Tình trạng** (là công thức của Sheet).
- Cài đặt (Admin): **QUẢN TRỊ → Nguồn dữ liệu → nhóm "Hồ sơ kỹ thuật"**: link Sheet (tab `DANH MỤC HỒ SƠ`), thư mục Drive gốc, ngưỡng "sắp hết hạn" (mặc định 60 ngày), nút kiểm tra kết nối. Cần quyền **Người chỉnh sửa** trên cả Sheet và thư mục ([A5](#a5-chuẩn-bị-google-sheet-và-thư-mục-drive)).

### D8. Quản trị (Cài đặt): từng tab

Chọn tab bằng `?tab=` trên đường dẫn (vd `/settings?tab=sources`). Người không phải Admin chỉ thấy "Tài khoản của tôi".

| Tab | `?tab=` | Làm gì | Dữ liệu |
|---|---|---|---|
| Tài khoản của tôi | `account` | Đổi mật khẩu của chính mình | `users` |
| Người dùng (mặc định) | `users` | Thêm tài khoản; sửa họ tên/vai trò/bộ phận/trưởng bộ phận; khoá/mở khoá; đặt lại mật khẩu; xoá (chỉ tài khoản chưa có lịch sử thao tác) | `users` |
| Bộ phận | `departments` | Thêm/sửa/ngừng/xoá bộ phận; xem trưởng và thành viên | `departments` |
| Nhật ký thay đổi | `audit` | Ai đổi gì, lúc nào (cả thay đổi cài đặt ứng dụng, nguồn Google Sheet, đồng bộ tự động) | `maintenance_history` |
| Nhật ký tải dữ liệu | `exports` | Các lần tải CSV/Excel | `export_logs` |
| Nhật ký đăng nhập | `logins` | Các lần đăng nhập (đúng/sai, IP), giữ 60 ngày | `login_attempts` |
| Nguồn dữ liệu | `sources` | Khai báo Google Sheet, Hồ sơ, Sửa chữa, Mail; đồng bộ ([D9](#d9-nguồn-dữ-liệu-và-đồng-bộ-google-sheet)) | `sheet_sources` và các bảng cài đặt riêng |
| Ứng dụng | `apps` | Bật/tắt ứng dụng, tính năng; vai trò, bộ phận, ngoại lệ ([D10](#d10-bậttắt-ứng-dụng-và-tính-năng-phân-quyền-theo-bộ-phận)) | `app_settings`, `feature_settings`, `feature_user_overrides` |

Đầu trang Cài đặt có thể hiện **băng vàng** "Database mới hơn bản app đang chạy (migration …). Cần deploy bản code mới nhất; một số chức năng mới có thể chưa dùng được." — xem [E3](#e3-lỗi-khi-triển-khai-và-chạy-trên-render-bước-c).

### D9. Nguồn dữ liệu và đồng bộ Google Sheet

Tab **Nguồn dữ liệu** là nơi duy nhất lấy dữ liệu vào ứng dụng. Chỉ Admin thấy. Có 4 nhóm: **Google Sheet** (thiết bị, lịch sử bảo trì, sửa chữa và lịch Banquet), **Hồ sơ kỹ thuật**, **Sửa chữa**, **Mail** (kèm "Ghép Banquet ↔ phiếu BEO"). Các trang Lịch tiệc chỉ để xem, không có nút đồng bộ.

Nhóm **Google Sheet** chỉ **đọc** sheet (không ghi ngược). Hồ sơ kỹ thuật và Sửa chữa thì **ghi** vào Sheet/Drive nên cần quyền **Người chỉnh sửa**.

**Chuẩn bị một lần:** khoá Google đã cấu hình; đã bật Google Sheets API; mỗi file là Google Sheet gốc ([A4](#a4-lấy-khóa-google-service-account), [A5](#a5-chuẩn-bị-google-sheet-và-thư-mục-drive)).

**Cách thêm một nguồn:**
1. **QUẢN TRỊ → Nguồn dữ liệu**. Đầu tab có khung ghi **email Service Account** (bôi đen để chép).
2. Mở file Google Sheet → **Chia sẻ** → thêm email đó với quyền **Người xem**.
3. Bấm **+ Thêm nguồn** và điền:
   - **Loại dữ liệu:** Danh sách thiết bị / Lịch sử bảo trì / Sửa chữa / Lịch Banquet. Lịch Banquet đọc theo **vị trí cột** (C = ngày, D = giờ, E = sự kiện, F = số khách, G = sảnh).
   - **Nhãn:** tên gọi tự đặt, không trùng nhãn khác (tối đa 60 ký tự).
   - **ID hoặc đường link Google Sheet:** dán nguyên link hoặc chỉ phần ID.
   - **Tên tab / vùng đọc:** `A:Z` (tab đầu tiên) hoặc ghi tên tab, ví dụ `Sheet1!A:Z`. Tên tab có dấu cách thì ghi trong nháy đơn, ví dụ `'Danh sách'!A:Z`.
   - **Hàng tiêu đề:** số dòng chứa tên cột (thường là 1; ghi 0 nếu không có tiêu đề; từ 0 đến 50).
4. Bấm **Kiểm tra kết nối** (kiểm tra được cả khi chưa lưu). Thành công hiện "Các cột ứng dụng đọc được" và "Dòng mẫu". Đúng thì bấm **Lưu**.

**Nút trên mỗi thẻ nguồn:** **Kiểm tra kết nối**, **Đồng bộ**, **Sửa**, **Tắt/Bật** (tạm dừng, không mất khai báo), **Xóa** (chỉ xoá khai báo; dữ liệu đã nhập không bị xoá).

**Đồng bộ (bấm tay):**
1. Bấm **Đồng bộ** trên thẻ → hộp "Đồng bộ: <nhãn>" đọc sheet và **xem trước** ("Đây là bản xem trước, chưa lưu gì"): số dòng Thêm mới / Cập nhật / Không đổi / Bỏ qua (lỗi), danh sách cảnh báo/lỗi từng dòng.
2. Xem kỹ rồi bấm **Đồng bộ** trong hộp để lưu. Xem trước chạy đủ các bước nhưng hoàn tác, nên số liệu xem trước là số thật sẽ ghi.
3. Nếu hộp hiện **"Thay đổi lớn: …"** (sẽ sửa hơn 50 % thiết bị trùng ID, hoặc thêm hơn 50 % so với số thiết bị đang có), phải tick ô **"Tôi đã xem danh sách thay đổi và đã sao lưu dữ liệu (nếu cần)."** mới bấm được **Đồng bộ**. Nên sao lưu Neon trước ([C9](#c9-sao-lưu-và-khôi-phục-database-neon)).

**Tự đồng bộ theo chu kỳ:** ô **Tự đồng bộ** trên thẻ: Tắt (chỉ khi bấm Đồng bộ) hoặc mỗi 5, 15, 30 phút, 1, 3, 6, 12 giờ, 1 ngày, 7 ngày. Dòng "Lần tới: …" và "Lần gần nhất (tự động/bấm tay) …" cho biết kết quả. Bộ lập lịch chỉ chạy khi server đang thức ([C6](#c6-gói-miễn-phí-tự-ngủ-và-cách-giữ-thức)); nguồn quá hạn được chạy bù.
Lượt tự động **không bao giờ tự xác nhận** thay đổi lớn: nó dừng và ghi **"Lượt tự động dừng: … Hãy đồng bộ tay và xác nhận."**

**Quy tắc từng loại:**
- **Danh sách thiết bị:** khoá là ID (cột `ID THIẾT BỊ`, tự đổi sang chữ hoa; 2–32 ký tự chữ không dấu, số, `.`, `_`, `-`). Thêm mới hoặc cập nhật theo ID; **thiết bị có trong app mà không còn trong sheet chỉ được liệt kê, giữ nguyên**. **Thiết bị đang ẩn trong app bị bỏ qua** (không tạo lại). Dòng có mã sai bị **bỏ dòng** (không đồng bộ); mã trùng trong sheet thì giữ dòng đầu.
- **Lịch sử bảo trì:** thêm theo "vân tay" (ngày, ID, hình thức, nội dung) nên đồng bộ lại không nhân đôi; ID lạ vẫn nhập và tự khớp khi thiết bị được thêm sau.
- **Sửa chữa (lịch sử):** cập nhật các cột tiến độ của dòng cũ thay vì tạo dòng mới.
- **Lịch Banquet:** **xoá rồi nạp lại toàn bộ** lịch trong một giao dịch; hộp xem trước liệt kê rõ những dòng "SẼ BỊ XÓA". Sheet không có dòng ngày hợp lệ thì bị chặn.
- **An toàn:** nếu nguồn "Danh sách thiết bị" trỏ nhầm sang sheet khác loại (vd có cột `NGÀY BẢO TRÌ`), app chặn: "Sheet này có cột … không phải Danh sách thiết bị…". Nếu chỉ dưới 50 % dòng hợp lệ: "Chỉ X/Y dòng hợp lệ (dưới 50 %)…". Nếu sheet đổi giữa lúc xem trước và lúc bấm Đồng bộ: "Sheet đã thay đổi sau khi xem trước. Đóng hộp thoại và mở lại…".
  Hai lượt đồng bộ cùng loại dữ liệu không chạy chồng nhau ("Đang có một lượt đồng bộ khác…").

**Nhóm Hồ sơ kỹ thuật, Sửa chữa, Mail:** xem [D7](#d7-hồ-sơ-kỹ-thuật), [D5](#d5-sửa-chữa), [A6](#a6-hộp-thư-nhận-phiếu-beo-tuỳ-chọn). Nhóm Mail có nút **Quét ngay**, **Quét mail mới (3 ngày gần đây)** và ô "Quét lại từ ngày".

**Lưu ý an toàn:** repo công khai nên **không ghi Sheet ID thật vào code hay file SQL**; chỉ nhập ID trên màn hình này. Mỗi lần thêm/sửa/bật-tắt/xoá nguồn ghi vào **Nhật ký thay đổi** (đối tượng "Nguồn Google Sheet"). Có thể quản lý nguồn bằng SQL trên Neon qua `docs/sql/sheet_sources.sql`, nhưng cách này **không ghi nhật ký** nên nên ưu tiên giao diện.

### D10. Bật/tắt ứng dụng và tính năng; phân quyền theo bộ phận

Tab **QUẢN TRỊ → Ứng dụng** (Admin):
- Mỗi **ứng dụng** có công tắc "Đang bật · Bấm để tắt" và ô **"Được dùng"** (Người quản trị / Người theo dõi). Tắt một ứng dụng thì mọi người trừ Admin không vào được; ứng dụng khác vẫn chạy.
- Mỗi **tính năng** trong ứng dụng có công tắc và ô vai trò riêng; ô thấp hơn mức tối thiểu của code bị khoá.
- **Bộ phận được dùng:** giới hạn một tính năng cho một số bộ phận.
- **Ngoại lệ theo người:** "Luôn hiện" / "Luôn ẩn", lý do bắt buộc (tối đa 200 ký tự).
- **Xem thử như…:** liệt kê người đó thấy/dùng được gì (chỉ xem, không đăng nhập thay).
- Trang đăng nhập, `/apps` và Cài đặt luôn bật. Admin luôn dùng được mọi thứ.

Danh mục ứng dụng và tính năng (tên + vai trò tối thiểu) nằm ở `src/apps.rs`; mô tả chi tiết ở `read.md`.

| Ứng dụng | Tính năng (vai trò tối thiểu) |
|---|---|
| Bảo trì thiết bị | Tổng quan, Xem thiết bị, Xem kế hoạch năm, Xem lịch tháng, Xem lịch sử bảo trì, Sửa chữa, Tải file CSV/Excel (Người theo dõi); Thêm/sửa/ẩn thiết bị, Thêm/xóa lịch sử bảo trì (Người quản trị); Nhập dữ liệu CSV, Đồng bộ Google Sheet (Admin) |
| Sửa chữa | Xem yêu cầu, Báo sửa chữa (Người theo dõi); Xử lý yêu cầu (Người quản trị); Duyệt hủy thiết bị, Cài đặt Sửa chữa (Admin) |
| Lịch tiệc | Lịch tháng và Lịch tuần, Chi tiết sự kiện, Màn hình sân khấu, Xuất PDF (Người theo dõi); Ghép tiệc với phiếu BEO, Đồng bộ lịch tiệc (Admin) |
| Hồ sơ kỹ thuật | Xem hồ sơ (Người theo dõi); Thêm / gia hạn file hồ sơ (Người quản trị); Nguồn dữ liệu Hồ sơ (Admin) |
| Quét mail | Quét mail theo ngày, Làm mới kết quả quét (Admin) |

### D11. Cách thay đổi giao diện

Phần này dành cho việc tự sửa chữ, màu, thứ tự menu… trên máy mình. Trước khi sửa: **kéo code mới về** ([B2](#b2-lấy-code-và-đồng-bộ-code-mới)) và báo nhóm để bot không sửa cùng file lúc đó.

Mẹo: trong VS Code bấm **Ctrl+P** gõ tên file để mở; trong file bấm **Ctrl+F** gõ đoạn cần tìm. **Số dòng chỉ để tham khảo, có thể lệch khi code đổi — hãy tìm bằng Ctrl+F.**

**Giao diện hiện tại:**
- Thanh trên và hai hàng menu dùng chung cho mọi trang (`src/components/app_header.rs`; chữ và thứ tự menu ở `src/components/nav.rs`).
- Trang chủ `/` nền tối. **Bảo trì, Sửa chữa** và **Quản trị** nền **trắng ấm** `#faf7f2` (bảng màu `.theme-warm` trong `style/tailwind.css`). **Lịch tiệc** có CSS riêng `public/event-visual.css` (khối "giao diện sáng", các biến `--bg`, `--text`…). **Hồ sơ** có CSS riêng `public/ho-so.css`.
- Đăng nhập / Đổi mật khẩu giữ nền tối, không có thanh trên.

**Cách đọc tên lớp màu (Tailwind):** màu, nền, cỡ chữ viết bằng các "lớp" trong `class="…"`.
- `text-…` = màu chữ, `bg-…` = màu nền, `border-…` = màu viền, `stroke-…`/`fill-…` = màu nét/màu tô hình vẽ.
- Tên màu + độ đậm: `text-cyan-300` = chữ **xanh ngọc** độ đậm 300; số càng nhỏ càng nhạt (50 … 950). Màu hay dùng: `slate` (xám xanh), `cyan` (xanh ngọc), `sky` (xanh trời), `blue`, `emerald` (xanh lá), `orange` (cam), `amber` (vàng cam), `rose` (đỏ hồng), `violet` (tím).
- `/60` ở cuối = độ đậm 60 %. `bg-[#0a0f1c]` = nền theo **mã màu hex** tự chọn.
- Cỡ chữ (to dần): `text-[11px]`, `text-xs`, `text-sm`, `text-base`, `text-xl`, `text-3xl`. `uppercase` = IN HOA; `tracking-…` = giãn chữ; `font-semibold` = đậm.
- Trong phần Bảo trì (nền sáng), tên màu trong code vẫn là tên cũ của giao diện tối; màu thật xem bảng `.theme-warm`. Bảng màu đầy đủ: https://tailwindcss.com/docs/colors

**Bảng tra nhanh.** Muốn đổi gì thì tìm dòng tương ứng: mở file (Ctrl+P), bấm Ctrl+F dán đoạn ở cột "Tìm đoạn này", sửa theo cột "Sửa thành", lưu (Ctrl+S), xem lại ở `http://127.0.0.1:3000`.

*A. Nền*

| Muốn đổi gì | Mở file | Tìm đoạn này | Sửa thành (ví dụ) | Ảnh hưởng |
|---|---|---|---|---|
| Nền trang chủ | `src/home/mod.rs` | `bg-[#0a0f1c] text-slate-100` | `bg-[#0b1530] text-slate-100` | Chỉ trang chủ |
| Nền các trang Bảo trì, Sửa chữa, Quản trị | `src/components/layout.rs` | `min-h-screen bg-[#faf7f2]` | `min-h-screen bg-[#fffaf0]` | Mọi trang trong khung sáng |
| Bảng màu sáng (thẻ, chữ, viền, màu nhấn) | `style/tailwind.css` | `.theme-warm {` | sửa một dòng như `--color-slate-900: #fffaf3;` bên trong | Mọi trang khung sáng |
| Nền Đăng nhập / Đổi mật khẩu | `src/components/auth_shell.rs` | `bg-[#0a0f1c] px-4 py-10` | `bg-[#0b1530] px-4 py-10` | `/login`, `/change-password` |
| Nền lót lúc trang đang tải | `style/tailwind.css` | `background-color: #0a0f1c;` | `background-color: #0b1530;` | Mọi trang |
| Nền thanh trên + menu | `src/components/app_header.rs` | `shrink-0 bg-[#0a0f1c] text-slate-100` | `shrink-0 bg-[#0b1530] text-slate-100` | Thanh trên và menu ở mọi trang |
| Nền mục menu chính đang chọn | `src/components/app_header.rs` | `"bg-cyan-400/20 text-white"` | `"bg-orange-400/20 text-white"` | Hàng menu chính |
| Nền khung thẻ số / khung biểu đồ | `src/components/cards.rs` | `rounded-2xl border border-white/10 bg-slate-900/60 p-5` | `bg-slate-900/60` → `bg-slate-900/90` | Thẻ số và khung biểu đồ (2 chỗ trong file: `StatCard`, `ChartCard`) |
| Nền trang Lịch tiệc | `public/event-visual.css` | `--bg: #faf7f2;` | `--bg: #fffaf0;` (đổi cả `--bg2: #faf7f2;`) | `/events…` |

*B. Font chữ*

| Muốn đổi gì | Mở file | Tìm đoạn này | Sửa thành (ví dụ) | Ảnh hưởng |
|---|---|---|---|---|
| Font chung | `style/tailwind.css` | `@theme {` | **thêm** dòng ngay dưới: `  --font-sans: "Chakra Petch", system-ui, sans-serif;` | Trang chủ, Bảo trì, Đăng nhập |
| Font Lịch tiệc | `public/event-visual.css` | `--font: "Chakra Petch"` | `--font: system-ui, sans-serif;` | `/events…` |
| Font số của đồng hồ | `src/components/app_header.rs` | `font-mono text-slate-400` | bỏ `font-mono` | Đồng hồ trên thanh trên |
| Tên app IN HOA + giãn chữ | `src/components/app_header.rs` | `uppercase tracking-[0.2em] text-cyan-300` | bỏ `uppercase`; `tracking-[0.1em]` | Tên app (mọi trang) |
| Chữ mục menu chính | `src/components/app_header.rs` | `text-xs font-semibold uppercase tracking-[0.18em]` | `text-sm font-semibold uppercase tracking-[0.1em]` | Hàng menu chính |

Lưu ý font: chỉ dùng được font **máy đã có** hoặc font **app đã nạp sẵn** ("Chakra Petch", "JetBrains Mono", nạp ở `src/app.rs`, tìm `family=Chakra+Petch`). Muốn font khác thì nhờ bot thêm link nạp font.

*C. Tên / chữ hiển thị*

| Muốn đổi gì | Mở file | Tìm đoạn này | Sửa thành (ví dụ) | Ảnh hưởng |
|---|---|---|---|---|
| **Tên app** | `src/home/config.rs` | `APP_NAME: &str = "Quản Lý Vận Hành"` | `"Kỹ Thuật Khách Sạn"` | Một chỗ duy nhất: menu trái, thanh trên điện thoại, trang đăng nhập, tab trình duyệt, tên biểu tượng khi thêm vào màn hình chính |
| Phụ đề cạnh tên app | `src/home/config.rs` | `"// BẢO TRÌ & SỰ KIỆN"` | `"// PHÒNG KỸ THUẬT"` | Thanh trên (ẩn trên điện thoại) |
| Chữ góc phải chân trang chủ | `src/home/config.rs` | `FOOTER_RIGHT` | sửa chữ trong ngoặc kép | Chân trang chủ |
| Chữ góc trái chân trang chủ | `src/home/mod.rs` | `HỆ THỐNG ỔN ĐỊNH • CẬP NHẬT` | `ĐANG HOẠT ĐỘNG • CẬP NHẬT` (giữ nguyên `{}`) | Chân trang chủ |
| Nhãn thẻ số trang chủ | `src/home/blocks.rs` | `label="Tổng số thiết bị"` | `label="TỔNG THIẾT BỊ"` | 1 trong 6 thẻ số (cùng file còn "Công việc đã hoàn thành", "Công việc chưa hoàn thành", "Công việc quá hạn"…) |
| Tiêu đề khối trang chủ | `src/home/blocks.rs` | `title="Sắp đến hạn"` | `title="Việc sắp tới"` | Khối "Sắp đến hạn" |
| Mục menu chính | `src/components/nav.rs` | `label: "BẢO TRÌ"` | `label: "BẢO DƯỠNG"` (không đổi `href`) | Menu chính |
| Mục menu con BẢO TRÌ | `src/components/nav.rs` | `label: "Lịch sử"` | `label: "Thực hiện"` (không đổi `href`) | Menu con |
| Thứ tự thẻ mặc định | `src/components/nav.rs` | `CARD_KEYS` và `SECTIONS` | đổi chỗ các dòng ở cả hai | Trang chủ, menu của người chưa tự xếp. Từng người tự đổi ở Quản trị › Tài khoản của tôi › Thứ tự thẻ |

*D. Màu chữ*

| Muốn đổi gì | Mở file | Tìm đoạn này | Sửa thành (ví dụ) | Ảnh hưởng |
|---|---|---|---|---|
| Màu chữ chung trang chủ | `src/home/mod.rs` | `bg-[#0a0f1c] text-slate-100` | `… text-slate-200` | Trang chủ |
| Màu chữ chung khung sáng | `src/components/layout.rs` | `theme-warm relative overflow-x-hidden text-slate-100` | `… text-slate-300` (trong khung sáng `text-slate-100` = chữ đậm) | Mọi trang khung sáng |
| Màu tên app | `src/components/app_header.rs` | `tracking-[0.2em] text-cyan-300` | `tracking-[0.2em] text-orange-300` | Tên app |
| Màu logo tròn | `src/components/app_header.rs` | `stroke-cyan-400` | `stroke-orange-400` (và `fill-cyan-400` → `fill-orange-400`) | Logo |
| Màu phụ đề | `src/components/app_header.rs` | `tracking-widest text-slate-400` | `text-slate-300` | Phụ đề |
| Màu chữ menu chính | `src/components/app_header.rs` | `"text-slate-400 hover:text-white"` | `"text-slate-300 hover:text-white"` | Menu chính (2 chỗ: máy tính và điện thoại) |
| Màu chữ chân trang chủ | `src/home/mod.rs` | `tracking-widest text-slate-500` | `tracking-widest text-slate-400` | Chân trang chủ |
| Màu chữ Lịch tiệc | `public/event-visual.css` | `--text: #1c1917;` | `--text: #111827;` | `/events…` (cũng có `--cyan: #0369a1;`, `--pink: #1d4ed8;`) |

Đổi màu nhấn **xanh ngọc → xanh dương** hàng loạt: VS Code **Ctrl+Shift+H** → "Find": `cyan-`, "Replace": `sky-`, "files to include": `src/home` (chỉ trang chủ) hoặc `src/components/app_header.rs` (thanh trên và menu, mọi trang). Xem danh sách trước rồi bấm **Replace All**. Không thay trong cả `src/` vì phần Bảo trì cũng dùng `cyan-` ở nhiều chỗ.

**Đổi chữ trên trang chủ.** File `src/home/config.rs` có 3 hằng: `APP_NAME` (tên app), `SUBTITLE` (phụ đề), `FOOTER_RIGHT` (chữ góc phải chân trang). Ví dụ:

```rust
// trước
pub const APP_NAME: &str = "Quản Lý Vận Hành";
// sau
pub const APP_NAME: &str = "Kỹ Thuật Khách Sạn";
```

Chỉ sửa chữ **bên trong** ngoặc kép `"…"`; giữ nguyên ngoặc, dấu phẩy và dấu `;` cuối dòng. Các khối của trang chủ (6 thẻ số, biểu đồ tuần, Sắp đến hạn, Quá hạn, Theo nhóm, Lịch tiệc, Hoạt động gần đây) nằm ở `src/home/blocks.rs`; mỗi khối gắn với một tính năng và tự ẩn khi tính năng bị tắt — thêm/bớt khối là việc cho bot.

**Đổi mục menu.** Chữ và đường dẫn: `src/components/nav.rs` — `SECTIONS` (6 mục chính), `MAINTENANCE_SUB` (7 mục con), `SETTINGS_TABS` (8 tab Cài đặt). Chỉ đổi `label`, **không đổi `href`**. Muốn thêm/xoá mục: nhờ bot, vì mảng có ghi sẵn số mục (`[Section; 6]`, `[SubItem; 7]`, `[SubItem; 8]`) và bộ kiểm tra tự động đếm.
Giao diện menu (màu, cỡ chữ, khối xiên) ở `src/components/app_header.rs`: `MainMenu`, `SubMenu`, `TopRow`, `BottomNav` (điện thoại).

**Đổi tiêu đề lớn của trang** (chữ `title="…"`):

| Trang | File |
|---|---|
| Tổng quan `/bao-tri/tong-quan` | `src/pages/dashboard.rs` (`title="Tổng quan"`) |
| Thiết bị | `src/pages/equipment.rs` (`title="Quản lý thiết bị"`) |
| Kế hoạch năm | `src/pages/annual.rs` (`title="Kế hoạch bảo trì năm"`) |
| Lịch tháng | `src/pages/monthly.rs` (`title="Lịch bảo trì tháng"`) |
| Lịch sử | `src/pages/history.rs` (`title="Lịch sử bảo trì"`) |
| Sửa chữa (BẢO TRÌ) | `src/pages/repairs.rs` (`title="Sửa chữa"`) |
| Nhập / Xuất | `src/pages/import_export.rs` (`title="Nhập / Xuất dữ liệu"`) |
| Sửa chữa (thẻ chính) | `src/sua_chua/giao_dien/danh_sach.rs` (`title="Sửa chữa"`) |
| Đăng nhập, Đổi mật khẩu | `src/pages/login.rs`, `src/pages/change_password.rs` |
| Lịch tiệc | `src/event_visual/giao_dien/` |
| Hồ sơ | `src/ho_so/giao_dien/` (`HỒ SƠ KỸ THUẬT`) |

Chữ khác trên trang: mở file của trang, **Ctrl+F** gõ đúng chữ đang thấy trên màn hình.

**Giao diện điện thoại — mỗi phần nằm ở đâu:**

| Chức năng | File / tên trong code | Ghi chú |
|---|---|---|
| Thanh ứng dụng dưới cùng + danh sách chọn ứng dụng | `src/components/app_header.rs`, hàm `BottomNav` | Chỉ hiện dưới 768 px (`md:hidden`) |
| Tên, biểu tượng, thứ tự các ứng dụng | `src/components/nav.rs`, mảng `SECTIONS` (`label`, `icon`) | Không đổi `href`; thanh trên máy tính dùng chung mảng này |
| Tab Cài đặt (= menu con QUẢN TRỊ) | `src/components/nav.rs`: `SETTINGS_TABS`; `src/pages/settings.rs`: khối `match` theo khoá | Đổi chữ: sửa `label`. Thêm tab: thêm một dòng vào `SETTINGS_TABS` (đổi số phần tử `[SubItem; 8]`) và một nhánh `match` cùng khoá |
| Biểu tượng | `src/components/icons.rs`, `IconKind` | Thêm biểu tượng: thêm một dòng vào `IconKind` và đường vẽ |
| Khung trang (lề, bo góc) | `src/components/layout.rs`, `Frame` | Điện thoại tràn hết bề ngang; từ 640 px khung bo tròn |
| Tiêu đề trang gọn | `src/components/page.rs`, `PageHeader` | Điện thoại: chữ nhỏ hơn, ẩn dòng mô tả |
| Ô chọn **Năm** | `src/components/year_select.rs`, `YearSelect` | Ở Trang chủ, Tổng quan, Kế hoạch năm, Lịch sử |
| Danh sách năm, năm mặc định | `src/state.rs`: `YEARS`, `current_year()` | Mặc định = năm hiện tại giờ Việt Nam |
| Thanh tab Cài đặt kéo ngang được | `src/components/segmented.rs` | Quá bề ngang thì vuốt ngang |
| Bảng thiết bị ↔ thẻ trên điện thoại | `src/components/equipment_table.rs` | |
| Vòng tròn tải chậm | `src/components/slow_hint.rs`: `SlowSpinner` | Hiện khi phần tử `data-slow-hint` nằm đó liên tục ≥ 2 giây; kiểu dáng `.slow-spinner` trong `style/tailwind.css` |

Mốc điện thoại: Tailwind `sm:` = từ 640 px, `md:` = từ 768 px, `lg:` = từ 1024 px; "điện thoại" trong code là **dưới 768 px**; `hidden md:flex` = ẩn trên điện thoại. Ví dụ chỉnh nhanh:
- **Thêm năm vào ô chọn:** sửa `YEARS` trong `src/state.rs` (số trong `[i32; N]` phải bằng số năm); chạy test sau đó ([B5](#b5-chạy-kiểm-thử-test)).
- **Bỏ ô chọn năm ở một trang:** xoá dòng `<YearSelect />` trong file trang đó.
- **Đổi độ cao thanh dưới:** đổi **cùng lúc** `h-14` trong `BottomNav` (`app_header.rs`) và số `3.5rem` trong `style/tailwind.css`.
- **Đổi mốc 768 px:** phải đổi đồng bộ các `md:` ở `BottomNav`, `MainMenu`, `SubMenu` và hai khối `@media` trong `style/tailwind.css`; không chắc thì nhờ bot.
- Xem thử giao diện điện thoại ngay trên máy: Chrome → **F12** → biểu tượng điện thoại/máy tính bảng (Toggle device toolbar).

**Muốn đổi cách tính / bảng của phần Bảo trì — Sửa ở đâu:**

| Muốn đổi | Sửa ở đâu |
|---|---|
| Công thức kế hoạch, cách tính quá hạn, ô trống/X/ngày | `src/server/auto_plan.rs` (`due_dates`, `compute_cells`, `stats`) |
| Màu ô ngày (xanh), X vàng, X đỏ, chú thích | `src/components/plan_cell.rs` (`PlanCellView`, `PlanLegend`) |
| Dòng tóm tắt "đã làm / chưa làm / quá hạn" | `src/components/plan_cell.rs` (`PlanSummary`) |
| Tên 4 nút lọc trạng thái | `src/components/plan_filters.rs` (mảng `PILLS`) |
| Thẻ "Cần bảo trì" ở Tổng quan | `src/components/cards.rs` (`PlanLines`), `src/pages/dashboard.rs` |
| Mục "Sắp đến hạn" (30 ngày tới) | `src/api/dashboard.rs` (`horizon`) |
| Thẻ "Quá hạn" ở trang chủ | `src/server/auto_plan.rs` (`overdue_dues`), `src/api/dashboard.rs` (`overdue`), `src/home/blocks.rs` |
| Nội dung file xuất | `src/server/export/data.rs` (`annual`, `monthly`, `history`) |
| Cột, bộ lọc, "Kỳ kế tiếp" của bảng Lịch sử | `src/components/history_table.rs`, `src/pages/history.rs`, `src/server/history.rs` (`list`) |
| Biểu mẫu thêm tay, xác nhận xoá | `src/components/history_forms.rs`; kiểm tra dữ liệu ở `src/server/history.rs` (`add_entry`, `delete_entry`) |
| Quy tắc nhập file CSV | `src/server/history.rs` (`import_file`), `src/server/sheet_sync/parse.rs` (`parse_maintenance`) |
| File CSV mẫu | `src/api/import.rs` (`TEMPLATE_CSV`) |
| Khung xem trước nhập file | `src/components/import_panels.rs`, `src/pages/import_export.rs` |
| Nhãn "Mã tài sản" | `src/components/equipment_table.rs`, `equipment_form.rs`, `equipment_detail.rs` (cột `model_code` trong database giữ nguyên) |

**Sau khi sửa:**
1. **Xem kết quả:** nếu `cargo leptos watch` đang chạy, lưu file (Ctrl+S) là nó tự build lại; đợi dòng `listening on` rồi tải lại `http://127.0.0.1:3000`.
2. **Thấy chữ đỏ `error` trong terminal:** thường do thiếu/thừa dấu `"`, `,`, `;`. Sửa lại hoặc hoàn tác.
3. **Hoàn tác:** VS Code → Source Control (Ctrl+Shift+G) → chuột phải tên file → **Discard Changes**. Không chắc thì chụp màn hình nhắn bot.
4. **Giữ lại và gửi:** làm theo [B7](#b7-gửi-thay-đổi-lên-github).
5. **Kiểm tra bắt buộc:** sửa xong hãy **mở thẳng trang đó** (gõ địa chỉ) và bấm **F5**. Nếu trang hiện nhưng không bấm được, F12 → Console báo `hydration` ⇒ hoàn tác và nhờ bot.
6. Sửa chữ có thể làm **bộ kiểm tra tự động** (`cargo test`) báo sai vì nó ghi nhớ chữ/cách sắp xếp cũ — bình thường; khi đẩy code nhắn bot "cập nhật test".

**Khi nào nhờ bot thay vì tự sửa:** thêm loại thẻ/khối/trang mới; thêm/xoá mục menu; đổi cách tính số liệu hay nhập/xuất file; đổi quyền (ai thấy nút gì), đăng nhập, mật khẩu; mọi thứ liên quan database, file `.env`, Render/Neon; terminal báo lỗi đỏ mà hoàn tác vẫn không hết.
Khi nhắn, gửi kèm: ảnh chụp màn hình, đường dẫn trang, tên khối, muốn thành thế nào, tài khoản đang đăng nhập là Admin/Người quản trị/Người theo dõi.

## E. Sửa lỗi

Cách dùng: tìm **bước** bạn đang làm (A khởi tạo, B máy mình, C Render, D sử dụng) → tìm dòng giống **điều bạn thấy** → làm theo cột "Làm gì". Công cụ kiểm tra ở [E0](#e0-công-cụ-kiểm-tra-dùng-cho-mọi-lỗi). Không tự sửa được thì xem [E5](#e5-không-tự-sửa-được-gửi-gì-cho-nhóm).

### E0. Công cụ kiểm tra (dùng cho mọi lỗi)

1. **`/healthz`:** mở `https://ten-app-cua-ban.onrender.com/healthz` (địa chỉ minh hoạ — dùng địa chỉ thật của bạn) → thấy chữ `ok` = server đang chạy. Trang này **không** kiểm tra database.
2. **Render → service → Events:** lịch sử deploy (Live/Failed, "Build blocked…"). **Logs:** log app; gõ từ khoá vào ô tìm: `LỖI`, `thất bại`, `Không`, `WARN`.
3. **Trình duyệt:** bấm **F12** → thẻ **Console** (chữ đỏ, `hydration`, `panicked`) và thẻ **Network** (yêu cầu `/api/...` trả 403/500).
4. **Neon → SQL Editor** (chọn đúng branch) — **chỉ chạy câu `SELECT`**:
   ```sql
   SELECT version, description, success, installed_on FROM _sqlx_migrations ORDER BY version DESC LIMIT 5;
   SELECT username, role, is_active, must_change_password FROM users ORDER BY username;
   SELECT username, ip, success, created_at FROM login_attempts ORDER BY created_at DESC LIMIT 20;
   SELECT kind, label, is_active, sync_interval_minutes, last_sync_at, last_sync_ok, last_sync_message FROM sheet_sources ORDER BY kind, label;
   SELECT count(*) FROM equipment;
   ```
   > ⚠ Không chạy `UPDATE`/`DELETE`/`DROP` trên Neon nếu chưa sao lưu ([C9](#c9-sao-lưu-và-khôi-phục-database-neon)) và chưa hỏi nhóm.
5. **Terminal máy mình:** log của `cargo leptos watch`.
6. **QUẢN TRỊ → Nguồn dữ liệu:** dòng "Kiểm tra kết nối" và "Lần gần nhất" của từng nguồn.

### E1. Lỗi khi khởi tạo (bước A)

| Bạn thấy gì | Vì sao | Kiểm tra thế nào | Làm gì |
|---|---|---|---|
| Log "Không kết nối được database: …" rồi app thoát | Sai `DATABASE_URL`, thiếu `?sslmode=require`, project/branch Neon bị xoá hoặc đang ngủ quá 20 giây | Neon → Connect: chép lại chuỗi của đúng branch; xem Neon project còn hoạt động | Chép lại chuỗi vào `.env` (máy) hoặc Environment (Render); chạy lại |
| "…Thiếu biến môi trường DATABASE_URL" | `.env` chưa có/không nằm ở gốc repo, hoặc chạy lệnh ở thư mục khác | Mở thư mục có `Cargo.toml`: có file `.env` không? | Tạo `.env` ở gốc repo ([A7](#a7-file-env-và-các-biến-môi-trường)), chạy lệnh trong thư mục đó |
| "Không thể khởi tạo ADMIN: Database chưa có tài khoản. Cần cấu hình ADMIN_USERNAME." (hoặc "… ADMIN_PASSWORD.") | Database trống mà thiếu biến | Xem `.env` / Environment | Thêm biến theo [A8](#a8-tài-khoản-admin-đầu-tiên-và-người-dùng) |
| "Không thể khởi tạo ADMIN: Mật khẩu không được chứa tên đăng nhập" (hoặc "…chỉ gồm chữ số", "…toàn ký tự giống nhau", "Mật khẩu chứa mẫu quá dễ đoán…", "…ít nhất 10 ký tự") | Mật khẩu vi phạm quy tắc | Đối chiếu bảng [A7](#a7-file-env-và-các-biến-môi-trường) | Đặt `ADMIN_PASSWORD` mạnh hơn |
| Đã đổi `ADMIN_PASSWORD` nhưng mật khẩu cũ vẫn dùng / mật khẩu mới không vào được | Biến chỉ dùng khi bảng `users` **trống** | SQL: `SELECT username, role FROM users;` | Đặt lại bằng lệnh `reset` ([B6](#b6-quản-lý-tài-khoản-bằng-dòng-lệnh)) hoặc ở QUẢN TRỊ → Người dùng |
| QUẢN TRỊ → Nguồn dữ liệu báo khóa Google lỗi (✖ "Khóa của ứng dụng bị lỗi") hoặc chưa có khóa | Chưa thêm khóa, khóa bị xóa/vô hiệu, hoặc JSON hỏng | **Cài đặt › A. Khóa Google**: khóa có trạng thái lỗi không; bấm **Kiểm tra** | Thêm/đổi khóa ở tab Cài đặt ([A4](#a4-lấy-khóa-google-service-account)); không cần khởi động lại app |
| "Dự án Google Cloud của khóa này chưa bật Google Sheets API…" (hoặc "…Google Drive API") | API chưa bật trong **đúng project** của khoá | Mở file JSON, xem `project_id`; vào Google Cloud project đó → Library | Bật API. Chia sẻ lại sheet **không** hết lỗi này |
| "Sheet chưa được chia sẻ cho Service Account. Mở sheet, bấm Chia sẻ, thêm email … với quyền Người xem." (Hồ sơ/Sửa chữa: "Chưa có quyền với Google Sheet… Người chỉnh sửa") | Chưa chia sẻ, hoặc quyền thấp hơn cần | Mở Sheet → Chia sẻ: có email Service Account không, quyền gì | Chia sẻ đúng email, đúng quyền ([A5](#a5-chuẩn-bị-google-sheet-và-thư-mục-drive)) |
| "File này là Excel (.xlsx) lưu trên Drive, không phải Google Sheet gốc…" | File tải lên là Excel | Mở file trên Drive: có đuôi .xlsx | Tệp → Lưu dưới dạng Google Trang tính, dùng ID file mới |
| Tải file/ảnh lên Drive báo lỗi dung lượng | Service Account không có dung lượng Drive riêng | Xem thư mục đích có nằm trong Drive dùng chung không | Dùng thư mục trong Drive dùng chung và thêm Service Account làm thành viên (chưa kiểm chứng với Google thật) |

### E2. Lỗi khi chạy trên máy mình (bước B)

| Bạn thấy gì | Vì sao | Kiểm tra thế nào | Làm gì |
|---|---|---|---|
| `error: toolchain 'nightly…' is not installed`, hoặc lần đầu tải toolchain rất lâu | Chưa có Rust nightly | `rustup toolchain list` | `rustup toolchain install nightly` (đợi) |
| Báo thiếu target `wasm32-unknown-unknown` | Chưa thêm target | `rustup target list --toolchain nightly --installed` | `rustup target add wasm32-unknown-unknown --toolchain nightly` (chạy trong thư mục repo) |
| `cargo leptos` không có / sai phiên bản | Chưa cài hoặc cài bản khác 0.3.12 | `cargo leptos --version` | `cargo install cargo-leptos --version 0.3.12 --locked` |
| (Windows) `linker 'link.exe' not found` hoặc thiếu Windows SDK | Chưa cài "Desktop development with C++" | Mở Visual Studio Installer xem workload | Cài workload đó ([B1](#b1-cài-công-cụ) bước 1) rồi build lại |
| (Windows) build `aws-lc-sys` báo không tìm thấy NASM (câu lỗi thật có thể khác) | Thiếu NASM | `nasm -v` | Cài NASM vào `PATH`, hoặc `$env:AWS_LC_SYS_PREBUILT_NASM = "1"` rồi build lại ([B1](#b1-cài-công-cụ) bước 4) |
| (Windows) `cargo`/`rustc` "is not recognized…" sau khi cài | PowerShell đang mở chưa nhận `PATH` mới | Mở PowerShell mới, gõ `cargo --version` | Đóng và mở lại PowerShell (hoặc khởi động lại máy) |
| (Windows) Biến trong `.env` không ăn, "Thiếu biến môi trường DATABASE_URL" | Notepad lưu file thành `.env.txt` | Explorer → View → bật "File name extensions" | Đổi tên thành đúng `.env` |
| Build báo thiếu `cmake` hoặc lỗi biên dịch C (macOS) | Thiếu công cụ | — | macOS: `xcode-select --install`, `brew install cmake` |
| Lỗi tải Tailwind (mạng/DNS) | Máy chặn mạng lúc cargo-leptos tải Tailwind | Đọc terminal có "tailwind" và lỗi tải | Thử mạng khác; cargo-leptos tải lại lần build sau |
| "Address already in use" / cổng 3000 hoặc 3001 đang bận (câu lỗi chính xác có thể khác) | Đã có một `cargo leptos watch` khác đang chạy | Windows: `netstat -ano \| findstr :3000`; macOS: `lsof -i :3000` | Quay lại cửa sổ đang chạy và **Ctrl+C**; đóng cửa sổ cũ. ⚠ Không dùng lệnh tắt hàng loạt (`killall`, `pkill`, `taskkill /IM`) |
| Hết dung lượng ổ đĩa khi build | Thư mục `target\` có thể 3–11 GB | Xem dung lượng ổ | `cargo clean` hoặc xoá thư mục `target` |
| Máy treo hoặc tiến trình bị tắt khi build | Thiếu RAM | — | Windows: `$env:CARGO_BUILD_JOBS = "1"; $env:CARGO_INCREMENTAL = "0"` rồi build lại; macOS: `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 cargo leptos watch` |
| Test báo lỗi lạ khi chạy song song | Test database dùng chung một database | — | Thêm `-- --test-threads=1` |
| Đăng nhập xong lại bị đẩy về `/login` trên máy mình | Truy cập bằng địa chỉ khác `localhost`/`127.0.0.1` qua http (vd IP trong mạng LAN): app coi là web thật nên đặt cookie `Secure`, trình duyệt bỏ cookie trên http | Thanh địa chỉ có đang là `http://<IP-khác>` không | Mở app bằng `http://127.0.0.1:3000` hoặc `http://localhost:3000` |
| Trang trên máy không đổi sau khi sửa | `cargo leptos watch` chưa build xong hoặc có lỗi đỏ | Xem terminal | Đợi `listening on`, sửa lỗi nếu có, rồi F5 |
| "Chạy migration thất bại: … was previously applied but has been modified" chỉ ở máy mình | File trong `migrations\` bị đổi (xuống dòng CRLF hoặc sửa) | `git status` thấy `migrations/` bị sửa | `git checkout -- migrations/` lấy lại bản gốc; không sửa `.gitattributes` |
| `git pull` báo conflict / "would be overwritten" | Có sửa đổi cục bộ trùng file | `git status` | Dừng, **không xoá file/Discard**, chụp màn hình gửi nhóm ([B2](#b2-lấy-code-và-đồng-bộ-code-mới)) |

### E3. Lỗi khi triển khai và chạy trên Render (bước C)

Render chỉ chuyển người dùng sang bản mới khi app đã in `listening on …` và `/healthz` trả `ok`. Nếu deploy đứng lâu ở bước khởi động (vd "Finalizing…"/"Deploying…") rồi Failed, mở **Logs** tìm một trong các dòng dưới.

| Bạn thấy gì | Vì sao | Kiểm tra thế nào | Làm gì |
|---|---|---|---|
| Log "Không kết nối được database: …" lặp lại, deploy không Live | `DATABASE_URL` sai, hoặc Neon ngủ quá 20 giây | Render → Environment so với Neon → Connect | Sửa biến; Render tự thử lại; nếu Neon ngủ thì deploy lại |
| Log "Chạy migration thất bại: … was previously applied but has been modified" | File migration đã chạy bị sửa | Xem `git log -- migrations/` | Khôi phục file đúng như cũ rồi push; ⚠ không xoá dòng `_sqlx_migrations` |
| Log "Chạy migration thất bại: … dirty" | Migration chạy dở | SQL: `SELECT version, success FROM _sqlx_migrations ORDER BY version DESC LIMIT 5;` | **Nhờ nhóm/bot**, không tự xoá |
| Log "Không thể khởi tạo ADMIN: …" / "Không thể khởi tạo cài đặt ứng dụng: …" | Thiếu/sai `ADMIN_*` khi `users` trống; hoặc lỗi database | Log dòng đó | Theo [E1](#e1-lỗi-khi-khởi-tạo-bước-a); lỗi database thì kiểm Neon |
| Log "LỖI: …" về file giao diện / hash | Build thiếu `hash.txt` hoặc file giao diện | Log dòng "LỖI:" | Manual Deploy → **Clear build cache & deploy** |
| Log WARN "Database có migration mới hơn bản app đang chạy (version: …)…" và băng vàng ở QUẢN TRỊ | Một bản code mới hơn (thường máy cá nhân dùng chung database) đã chạy migration | SQL xem `_sqlx_migrations`; so với thư mục `migrations/` | Deploy bản mới nhất; về lâu dài tách branch Neon ([A3](#a3-tạo-database-neon)). ⚠ Không xoá dòng `_sqlx_migrations`. Câu cũ "migration N was previously applied but is missing" + app tắt nghĩa là Render đang chạy bản **cũ hơn 14/12/2026** ⇒ deploy bản mới |
| Events: "Build blocked … run out of pipeline minutes" | Hết 500 phút build tháng này | Render → Billing | Chờ tháng sau hoặc nâng gói ([C5](#c5-phút-build-giới-hạn-mỗi-tháng)); bản cũ vẫn chạy; kiểm bản mới ở máy mình |
| Build Failed (lỗi biên dịch) | Code lỗi ở commit đó | Events → deploy lỗi → xem log build | Chạy `cargo leptos build --release` ở máy mình đúng commit; gửi nhóm |
| Deploy treo ở "Finalizing startup" rồi Failed | App không in `listening on` hoặc `/healthz` không đạt | Logs: tìm dòng "Không…"/"LỖI" ở trên | Xử lý theo dòng lỗi; thử Manual Deploy → Deploy latest commit |
| Mở web rất chậm lần đầu (30 giây đến vài phút) | Web ngủ và/hoặc Neon ngủ ([C6](#c6-gói-miễn-phí-tự-ngủ-và-cách-giữ-thức)) | Mở lại lần 2 có nhanh không | Chờ; hoặc dùng UptimeRobot |
| Web báo 502 / "Service unavailable" kéo dài trên 5 phút | App đang khởi động lại hoặc sập | Events/Logs | Manual Deploy → Deploy latest commit; gửi nhóm nếu vẫn lỗi |
| Đồng bộ tự động không chạy đúng giờ | Web đang ngủ ([C6](#c6-gói-miễn-phí-tự-ngủ-và-cách-giữ-thức)); hoặc nguồn đang Tắt/chu kỳ "Tắt" | Nguồn dữ liệu → "Lần tới" và "Lần gần nhất" | Chờ web thức (chạy bù) hoặc đặt UptimeRobot |
| Đổi biến môi trường mà không thấy tác dụng | Chưa lưu/chưa khởi động lại; `ADMIN_*` chỉ dùng khi `users` trống | Events có deploy mới sau khi lưu không | Lưu lại và chờ khởi động |
| Đăng nhập sai vài lần là cả công ty bị khoá / sai địa chỉ IP | Proxy không gửi tiêu đề `cf-connecting-ip` (app tin đúng tiêu đề này khi kết nối không phải từ chính máy) | QUẢN TRỊ → Nhật ký đăng nhập: cột IP có giống nhau cho mọi người / là "unknown" không | Kiểm tra service đứng sau Cloudflare/Render như thường lệ; báo nhóm Code Together nếu đổi nhà cung cấp (hằng số trong code `CLIENT_IP_HEADER`) |

### E4. Lỗi khi sử dụng (bước D)

| Bạn thấy gì | Vì sao | Kiểm tra thế nào | Làm gì |
|---|---|---|---|
| Trang hiện ra nhưng bấm không được; sau deploy trang đơ; băng "Ứng dụng gặp lỗi hoặc vừa được cập nhật. Tải lại trang" | Trình duyệt giữ bản cũ sau khi deploy, hoặc lỗi hydrate | F12 → Console có `hydration`/`panicked` không | Bấm **Tải lại trang** / F5 (Ctrl+Shift+R). Vẫn lỗi ở **một trang cụ thể** sau F5: chụp Console + đường dẫn gửi nhóm |
| Bị đưa về `/apps` kèm `"…" đang tắt. Liên hệ quản trị viên…` hoặc `Bạn không có quyền dùng "…"` | Ứng dụng/tính năng bị tắt hoặc không đủ vai trò/bộ phận | Admin: QUẢN TRỊ → Ứng dụng → "Xem thử như…" người đó | Admin bật lại hoặc cấp vai trò/bộ phận/ngoại lệ ([D10](#d10-bậttắt-ứng-dụng-và-tính-năng-phân-quyền-theo-bộ-phận)) |
| Menu/nút biến mất | Tính năng bị tắt hoặc không đủ quyền ([D1](#d1-vai-trò-bộ-phận-và-quyền)) | Như dòng trên | Như dòng trên |
| "Đăng nhập sai quá nhiều lần. Vui lòng thử lại sau … phút." | Khoá tạm (5 lần sai/tên, 30 lần/IP trong 15 phút) | Nhật ký đăng nhập; SQL `login_attempts` | Chờ hết thời gian; Admin khác có thể mở khoá ở Người dùng; Admin duy nhất: lệnh `unlock` ([B6](#b6-quản-lý-tài-khoản-bằng-dòng-lệnh)) |
| "Sai tên đăng nhập hoặc mật khẩu." | Gõ sai hoặc tài khoản bị khoá | SQL `users`: `is_active` | Gõ lại; Admin đặt lại mật khẩu |
| Quên mật khẩu | — | — | Admin đặt lại: QUẢN TRỊ → Người dùng → **Đặt lại mật khẩu**. Admin duy nhất quên: lệnh `reset` ([B6](#b6-quản-lý-tài-khoản-bằng-dòng-lệnh)), cần máy có code và chuỗi Neon của web |
| Đồng bộ: "Sheet chưa được chia sẻ…", "…chưa bật Google Sheets API…", "File này là Excel (.xlsx)…" | Xem [E1](#e1-lỗi-khi-khởi-tạo-bước-a) | Nút **Kiểm tra kết nối** trên thẻ nguồn | Làm theo [E1](#e1-lỗi-khi-khởi-tạo-bước-a) |
| "Không tìm thấy sheet có ID …. Kiểm tra lại link hoặc ID." | Sai ID/link | So với thanh địa chỉ của Sheet | Dán lại nguyên link |
| "Tên tab hoặc vùng đọc không đúng: …" | Tên tab sai chính tả/đã đổi (app đã tự tìm tab gần đúng, không phân biệt hoa/thường, dấu) | Mở Sheet xem tên tab thật | Sửa ô "Tên tab / vùng đọc" |
| "Khóa Service Account thiếu hoặc sai." | Khoá hỏng/hết hiệu lực | E1 dòng khung vàng | Thêm khóa mới ở **Cài đặt › A. Khóa Google** ([A4](#a4-lấy-khóa-google-service-account)) |
| "Sheet không có dữ liệu trong vùng …" | Vùng đọc trống | Mở tab/vùng đó | Sửa tab/vùng |
| Đồng bộ thiết bị báo thiếu cột bắt buộc | Tiêu đề thiếu `ID THIẾT BỊ`, `NHÓM THIẾT BỊ` hoặc `TÊN THIẾT BỊ`, hoặc "Hàng tiêu đề" sai | Xem ô "Hàng tiêu đề" và dòng tiêu đề thật | Sửa tiêu đề/ô hàng tiêu đề |
| "Đang có một lượt đồng bộ khác cho loại dữ liệu này (tự động hoặc người khác vừa bấm). Vui lòng thử lại sau ít phút." | Có lượt khác đang chạy cùng loại dữ liệu | Nhật ký thay đổi / "Lần gần nhất" | Chờ 1–3 phút rồi bấm lại |
| Cảnh báo "…thiết bị này đang ẩn trong ứng dụng nên bị bỏ qua (không tạo lại)…" | Mã trong sheet trùng một thiết bị đã bị ẩn | Trang Thiết bị (lọc thiết bị ẩn) | Đổi ID trong sheet hoặc nhờ quản trị khôi phục thiết bị |
| Lỗi từng dòng "…: Mã thiết bị dài 2 đến 32 ký tự, chỉ gồm chữ cái không dấu, số, dấu chấm, gạch dưới, gạch ngang. Dòng này không được đồng bộ." | Mã sai quy tắc | Dòng ghi trong hộp xem trước | Sửa mã trong sheet |
| "Sheet này có cột "…" … không phải Danh sách thiết bị. Kiểm tra lại Sheet ID và tên tab của nguồn. Chưa ghi gì." | Nguồn trỏ nhầm sheet | So loại nguồn và sheet | Sửa Sheet ID/tab của nguồn |
| "Chỉ X/Y dòng hợp lệ (dưới 50 %)…" | Sheet sai hoặc lỗi hàng loạt | Đọc danh sách lỗi từng dòng | Sửa sheet rồi xem trước lại |
| "Thay đổi lớn: …" (và nút Đồng bộ không bấm được) | Sẽ sửa/thêm quá nửa số thiết bị | Đọc danh sách thay đổi | Sao lưu Neon ([C9](#c9-sao-lưu-và-khôi-phục-database-neon)), xem kỹ, tick "Tôi đã xem danh sách thay đổi…" rồi Đồng bộ |
| "Sheet đã thay đổi sau khi xem trước. Đóng hộp thoại và mở lại để xem trước bản mới. Chưa ghi gì." | Có người sửa sheet giữa lúc xem trước và lúc bấm | — | Đóng hộp, mở lại, xem trước và đồng bộ lại |
| Nguồn ghi "Lượt tự động dừng: … Hãy đồng bộ tay và xác nhận." | Lượt tự động gặp thay đổi lớn nên dừng | "Lần gần nhất" của nguồn | Bấm Đồng bộ tay, xem và tick xác nhận |
| Đồng bộ Banquet xoá dòng ngoài ý muốn | Mỗi lần **thay toàn bộ** lịch theo sheet | Hộp xem trước "SẼ BỊ XÓA" | Sửa sheet đủ dòng rồi đồng bộ lại |
| Lịch tuần "Chưa có phiếu trong tuần này" | Tuần đó chưa có phiếu BEO, hoặc chưa quét mail | Admin xem Nguồn dữ liệu → Mail | Bấm **Quét ngay** |
| Quét mail: "Chưa cấu hình mail — mở tab Cài đặt → E. Cài đặt server." hoặc lỗi đăng nhập POP3/chứng chỉ | Chưa có/sai cấu hình mail | **Cài đặt › E. Cài đặt server**, bấm **Kiểm tra kết nối** | Điền đủ máy chủ, tài khoản, mật khẩu; chứng chỉ nội bộ: bật "chấp nhận chứng chỉ không hợp lệ" |
| "Chưa có PDF cho tiệc này. Admin quét lại từ ngày cần xem (trang Quản trị) để lưu PDF." | Phiếu quét trước khi có tính năng lưu PDF | — | Nguồn dữ liệu → Mail → **Quét lại từ ngày** |
| Hồ sơ: "Chưa khai báo nguồn dữ liệu cho Hồ sơ kỹ thuật. Admin vào Cài đặt → Nguồn dữ liệu → Hồ sơ kỹ thuật…" | Chưa nhập Sheet/Drive | — | Admin khai báo ([D7](#d7-hồ-sơ-kỹ-thuật)) |
| Hồ sơ: "Dòng này trong Sheet vừa bị đổi … Tải lại trang rồi thử lại, chưa có gì bị ghi." | Sheet đổi giữa lúc mở và lúc lưu | — | Tải lại trang, làm lại |
| Hồ sơ: "Cần bật Google Drive API cho dự án chứa tài khoản dịch vụ." | Drive API chưa bật | — | Bật Drive API ([A4](#a4-lấy-khóa-google-service-account)) |
| Sửa chữa: "Không kết nối được máy chủ. Vui lòng thử lại." | Mạng, web đang ngủ, hoặc tab cũ sau deploy | Mở `/healthz` | F5; chờ web thức |
| Sửa chữa: "Chỉ Admin hoặc Editor (bộ phận kỹ thuật) được thực hiện thao tác này." | Vai trò không đủ | Vai trò ở Người dùng | Nhờ Admin cấp vai trò Người quản trị |
| Ảnh sửa chữa có nhãn "chờ tải lên Drive" | Chưa tải lên Drive được (Drive API/quyền/dung lượng) | Nguồn dữ liệu → Sửa chữa → Kiểm tra kết nối | Sửa theo [E1](#e1-lỗi-khi-khởi-tạo-bước-a); mở yêu cầu và bấm "Thêm ảnh" nếu ảnh chưa gửi |
| Kế hoạch năm/Lịch tháng không có X cho một thiết bị | Chưa có tần suất, hoặc ghi chú "Chưa bảo trì" (chưa có dòng Lịch sử) | Trang chi tiết thiết bị | Đặt tần suất / thêm Lịch sử ([D4](#d4-bảo-trì-kế-hoạch-tự-tính-lịch-sử-nhậpxuất)) |
| Thêm tay/nhập CSV báo ngày sau hôm nay ("Ngày bảo trì (…) không được sau hôm nay (…).") | Quy tắc chặn ngày tương lai | — | Sửa ngày (Thêm tay/CSV). Dòng từ Google Sheet có ngày tương lai vẫn được tính |
| Băng vàng "Database mới hơn bản app đang chạy (migration …)…" ở Cài đặt | Xem [E3](#e3-lỗi-khi-triển-khai-và-chạy-trên-render-bước-c) | SQL `_sqlx_migrations` | Như [E3](#e3-lỗi-khi-triển-khai-và-chạy-trên-render-bước-c) |
| Trang chậm, vòng xoay góc phải dưới | Web/Neon vừa thức | F12 → Network → một yêu cầu → Timing có dòng "app" (Server-Timing) | Nếu **luôn** chậm: gửi nhóm ảnh Timing |

### E5. Không tự sửa được: gửi gì cho nhóm

Nhắn bot trong nhóm Code Together, kèm:
- ảnh chụp màn hình và **đường dẫn trang**;
- thời điểm xảy ra, tài khoản đang đăng nhập là Admin/Người quản trị/Người theo dõi;
- commit đang chạy (Render → Events) hoặc "máy mình";
- dòng log lỗi (che mật khẩu và chuỗi kết nối), ảnh Console (F12).

> ⚠ **Không gửi** file `.env`, file khoá JSON, chuỗi `DATABASE_URL`, mật khẩu.

## Phụ lục

### Tài liệu khác trong repo

| File | Nội dung |
|---|---|
| `read.md` | Tài liệu logic kỹ thuật cho người phát triển: hub ứng dụng, công tắc, phân quyền, đồng bộ Google Sheet, các gói đóng kín |
| `docs/nhat-ky-giao-dien.md` | Nhật ký thay đổi giao diện (mỗi lần đẩy code thêm một dòng ở trên cùng) |
| `docs/sql/sheet_sources.sql` | Quản lý nguồn Google Sheet bằng SQL (không ghi nhật ký) |
| `.env.example` | Mẫu file `.env` ([A7](#a7-file-env-và-các-biến-môi-trường)) |

### Cấu trúc thư mục code

```text
src/            nen.rs, the.rs, ho_tro.rs, lib.rs = gốc của 4 khối dựng lần lượt (docs/quy-trinh-repo.md mục 5.1)
                app.rs (đường dẫn)  main.rs (khởi động)  apps.rs (danh mục ứng dụng/tính năng)
  pages/        các trang        components/  thành phần dùng chung (menu, thẻ, hộp)
  home/         trang chủ        api/         hàm server (giao diện gọi)
  server/       logic phía máy chủ (đồng bộ, kế hoạch tự tính, đăng nhập…)
  event_visual/ Lịch tiệc        ho_so/       Hồ sơ kỹ thuật      sua_chua/  Sửa chữa
migrations/     file tạo/sửa bảng database (0001…0022)
public/         CSS riêng (event-visual.css, ho-so.css), favicon
style/          tailwind.css
tests/          test tích hợp    examples/    users.rs (quản lý tài khoản)
crates/beo-parser/   đọc PDF phiếu BEO    crates/nen, crates/the, crates/ho_tro: khai báo thư viện của khối nền, khối thẻ, khối hỗ trợ
docs/  Dockerfile  render.yaml  Cargo.toml  rust-toolchain.toml
```
