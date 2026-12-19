# Báo cáo đối chiếu giao diện (docs) với code

Ngày lập: 19/12/2026. Repo `techvvk2025/technical-dev`, nhánh `main`, commit `05e2be2`. Chỉ đọc code, không sửa.

- Bản cũ của file này (lập 15/12/2026, có kế hoạch viết code theo từng phần) đã lỗi thời; xem lại trong lịch sử git: commit `f807903`.
- Cách đối chiếu: danh sách trang trong `src/app.rs`, thư mục code của từng thẻ, tên các TASK đã merge vào `main`, tìm từng phần docs mô tả trong code.
- **Chưa chạy app để xem.** "Có code" nghĩa là có file và trang tương ứng, chưa kiểm tra hoạt động đúng bản vẽ [Chưa xác minh].

## 1. Đã có code

| Phần | Bằng chứng trong code |
|---|---|
| Khung chung: giao diện sáng, menu dọc trái, thanh trên/dưới điện thoại, ô chọn kỳ Tháng/Quý + Năm, ô ngày dd/mm/yyyy | TASK-116, 117, 121; `src/components/nav.rs`, `src/components/ui/date_input.rs` |
| Trang chủ: 4 thẻ Bảo trì, MAINTENANCE REQUIRED (có "Đang chờ duyệt"), Lịch tiệc, Hồ sơ | `src/home/card_bao_tri.rs`, `card_sua_chua.rs`, `card_lich_tiec.rs`, `card_ho_so.rs` (TASK-118, 119) |
| Bảo trì: Tổng quan, Danh sách thiết bị, Thêm/Sửa/Ẩn, Chi tiết + Lịch sử thay đổi, Kế hoạch năm, Lịch tháng, Lịch sử bảo trì, Lịch sử sửa chữa, bộ lọc có điều kiện | Trang `/bao-tri/tong-quan`, `/equipment`, `/equipment/:id`, `/maintenance/annual`, `/maintenance/monthly`, `/maintenance/history`, `/maintenance/repairs` (TASK-122→126, 160, 198, 211, 212) |
| MAINTENANCE REQUIRED: Danh sách, Báo sửa chữa, Chi tiết, Kết quả, ảnh | `src/sua_chua/giao_dien/` (`danh_sach.rs`, `bao_sua.rs`, `chi_tiet.rs`, `ket_qua.rs`, `anh.rs`) |
| Lịch tiệc: Lịch tháng (TASK-132), Lịch tuần, Chi tiết tiệc, Xem BEO / layout, Mô phỏng sân khấu, Khớp BEO | `src/event_visual/giao_dien/` (`lich_thang/`, `lich_tuan.rs`, `chi_tiet_tiec.rs`, `xem_pdf.rs`, `mo_phong/`, `khop_beo.rs`) |
| Hồ sơ: Danh sách, Chi tiết, cửa sổ Thêm file | `src/ho_so/giao_dien/` (`danh_sach.rs`, `chi_tiet.rs`, `them_file.rs`) |
| Quản trị: Người dùng (6 cửa sổ), Bộ phận, Nhật ký thay đổi, Nguồn dữ liệu, Cài đặt ứng dụng (ngoại lệ, xem thử), Tài khoản của tôi, Nhật ký đăng nhập / tải | `src/components/settings/` (TASK-139, 176, 177, 178, 144, 150, 214) |
| Quản trị › Cài đặt: A. Khóa Google, B. Ứng dụng dùng khóa, E. Cài đặt server mail | `src/components/settings/nguon_du_lieu/cai_dat/khoa_google/`, `ung_dung_khoa.rs`, `may_chu/` (TASK-215→218) |

## 2. Chưa có code

| Phần | Bằng chứng |
|---|---|
| Ô "Cần xử lý hôm nay" ở Trang chủ + màn hình cài đặt (⚙ chỉ Admin) | `src/home/mod.rs:71` chỉ có ghi chú "TASK-120" |
| Tổng quan của MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ | `src/app.rs` không có `/sua-chua/tong-quan`, `/events/tong-quan`, `/ho-so/tong-quan` |
| Năng Lượng: thẻ Trang chủ, Tổng quan, 4 trang dữ liệu, biểu đồ | Không có trang hay thư mục; chỉ có tên "Năng Lượng" trong danh sách ứng dụng dùng khóa Google |
| Lịch tiệc › Check thiết bị | `src/components/nav.rs:45` ghi "added by later tasks"; `docs/giao-dien/lich-tiec.md` ghi còn thiếu nguồn dữ liệu |
| Hồ sơ › Hướng dẫn vận hành | Không có trong code |
| MAINTENANCE REQUIRED › Bổ sung thông tin (bản vẽ `BaoSua_BoSung`) | Code có trạng thái `NEED_INFO` (`src/sua_chua/server/repo.rs`) nhưng chưa có màn hình |
| Quản trị › Cài đặt C. Database, D. Cài đặt database cho dữ liệu (kể cả luồng chuyển dữ liệu) | Mục C: đang viết trên nhánh `quan-tri-database` (migration `0030_data_databases.sql`), chưa vào main. Mục D: đợt 2 (hiện nhóm, đổi tên, migration `0032_data_groups.sql`) đang viết trên cùng nhánh; luồng Chuyển dữ liệu chưa có |
| Quản trị › Dữ liệu chung (11 khung `NguonDuLieu_DLC_*`) | `src/components/settings/nguon_du_lieu/cai_dat/chung.rs:50` ghi chờ "TASK-199" |
| Nguồn dữ liệu: "Ghi lên sheet" / Chờ duyệt ghi Sheet | Không có trong code |
| Tool hỗ trợ (Tạo mã QR code) | Không có; đúng kế hoạch (dự án sau, `docs/giao-dien/tool-ho-tro.md`) |

## 3. Còn chờ người dùng

- **Cập nhật 19/12/2026 (nhánh `chuyen-du-lieu`, chưa vào main):** mục D đợt 3–4 (Chuyển dữ liệu) đã có code cho nhóm Tiệc và Hồ sơ; các nhóm khác bị chặn có lý do (`read.md` mục 9h). Đã chạy thử bằng Playwright trên database thử (máy tính, điện thoại): chuyển đi, chuyển về, lỗi giả lập, khởi động lại giữa chừng, xóa bản cũ. Chưa chạy trên Neon/Render thật [Chưa xác minh].
- **Cập nhật 19/12/2026 (khung 1, nhánh `chuyen-du-lieu`, chưa vào main):** bảng của Tiệc, Hồ sơ từ nay cập nhật qua `migrations_nhom/` (chạy trên database đang giữ nhóm, lỗi thì nhóm chỉ xem); xóa bản cũ trên database chính xóa cả bảng (`read.md` mục 9i). Chưa chạy trên Neon/Render thật [Chưa xác minh].

- Năng Lượng, ghi chú G5: cách tính **Điều kiện kiểm tra** và **tên cột Chỉ số điện tòa nhà** (`docs/giao-dien/nang-luong.md`).
- Mỗi phần chưa có code: phải hỏi kỹ và được người dùng duyệt trước khi viết.
