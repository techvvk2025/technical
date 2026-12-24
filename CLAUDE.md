# CLAUDE.md — đọc trước khi làm bất cứ việc gì

Dự án: app nội bộ quản lý kỹ thuật (Rust, Leptos 0.8, axum, sqlx 0.8 Postgres/Neon, deploy Render gói free).

## Đọc theo thứ tự
1. `docs/tien-do.md` — đã làm / đang làm / làm tiếp gì. Không làm trùng việc ở mục "Đã xong".
2. `docs/quy-trinh-repo.md` — quy tắc bắt buộc (repo, deploy, ghi lỗi, tối ưu code mục 5.1, cách làm việc mục 7).
3. `read.md` — kiến trúc code và Nhật ký lỗi (L001…).
4. `docs/giao-dien/tieu-chuan-thiet-ke.md` — **tiêu chuẩn thiết kế chung, đọc trước khi vẽ hoặc viết giao diện**; rồi `docs/giao-dien/<ứng dụng>.md` — giao diện đã chốt của phần sắp làm.

## Quy tắc cứng (chi tiết ở các file trên)
- Trả lời tiếng Việt; người dùng là **anh**, AI xưng **em**. Nội dung chưa kiểm chứng gắn nhãn [Suy luận] / [Suy đoán] / [Chưa xác minh].
- Đã có thông tin trong docs thì làm luôn, đọc lại file trước khi làm; không hỏi lại, không nhắc câu hỏi cũ. Điểm tự chọn phải ghi ra cho người dùng duyệt.
- Repo này là repo dev. **Không tự đẩy repo deploy** `techvvk2025/technical` (người dùng tự đồng bộ). Không push `--force` / `--mirror`.
- Repo public: không đưa ID thật, khóa, mật khẩu, email thật, tên khách thật, PDF BEO thật vào repo/docs.
- **Không tự tạo thông tin, không báo cáo sai sự thật:** chỉ báo "đã xong" khi đã kiểm thật và ghi rõ kiểm bằng gì; đọc docs đúng chữ, chữ chưa rõ thì hỏi.
- Lỗi ghi vào `read.md` Nhật ký lỗi; "Đã xong" chỉ khi người dùng xác nhận.
- **Thẻ ở Trang chủ và ô, khối ở mọi trang Tổng quan đều phải tô màu và thống nhất một kiểu, kể cả app mới, làm ngay từ đầu** (người dùng chốt 23/12/2026): **màu theo nội dung của từng ô, không tô cả trang một màu** (trễ hạn đỏ, đã hoàn thành xanh lá…), tên mục ở trên, số ở dưới. Cách làm: `docs/giao-dien/tieu-chuan-thiet-ke.md` mục 1.
- **Hiệu ứng nổi khối thống nhất toàn app** (người dùng chốt 23/12/2026): thẻ nhỏ thêm lớp `the-noi`, dòng/ô/cột biểu đồ dùng `noi-3d` + `thanh-3d`; nút, dòng bảng, khung lớn có sẵn. Quy tắc: `docs/giao-dien/tieu-chuan-thiet-ke.md` mục 2.
- **Kích thước trong class viết bằng rem, không viết px** (chữ to dần từ màn hình 1600 px; 13px = `0.8125rem`).
- Code tối ưu ngay khi viết; giữ `RUSTFLAGS="--cfg erase_components"` trong `Dockerfile` và hai bước dựng lần lượt (người dùng yêu cầu RAM khi dựng tối đa **4 GB**, phần code lớn phải đo trước khi merge). App chia 4 khối `src/nen.rs` → `src/the.rs`, `src/ho_tro.rs` → `src/lib.rs`, khối dưới không gọi ngược lên khối trên: `docs/quy-trinh-repo.md` mục 5.1.
- **Xong mỗi phần (merge vào `main`) hoặc có câu trả lời mới của người dùng: cập nhật `docs/tien-do.md` ngay.**
