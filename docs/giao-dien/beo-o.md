# Mã ô phiếu BEO: O01 – O28

Bảng mã chung để người dùng, Claude và code cùng gọi một ô của phiếu BEO (người dùng chốt 21/12/2026: "1a").
Số ô theo file BEO đã đánh dấu ngày 19/12/2026 (file có tên khách thật nên **không lưu trong repo**; chỉ ghi cách trình bày).
Từ nay docs và trao đổi gọi ô theo mã `Oxx`, ví dụ "O14 hiện sai món chay".

Cột "Trong code": trường của `Beo` trong `crates/beo-parser/src/parse.rs` → cột của bảng `events` (nhóm dữ liệu Tiệc).
"—" = code chưa đọc ô này.

| Mã | Ô trên BEO | Trong code (trường đọc → cột lưu) | App đang đọc | Dùng cho (đã chốt) |
|---|---|---|---|---|
| O01 | Phiếu đặt tiệc lần N | `revision` → `revision` | Có | Bản mới nhất ghi đè bản cũ |
| O02 | Ngày xuất BEO | — | Không | — |
| O03 | Hợp đồng dịch vụ số | `contract_no`, `appendix_no` → cùng tên | Có | Khóa nhận biết phiếu |
| O04 | Khách mời | — | Không | — |
| O05 | Ngày | `event_date` → `event_date` | Có | Tính |
| O06 | Loại hình sự kiện | `event_type`, `event_name` → cùng tên | Có | Tính (tìm dòng tiêu chuẩn) |
| O07 | Thông tin hướng dẫn | `guide_info` → `guide_info` | Có | Hiện ở chi tiết tiệc |
| O08 | Thời gian (Set up / Sự kiện) | `setup_time`, `event_time`, `event_start`, `event_end` → cùng tên | Có | Tính buổi (8h, 11h sáng; 18h chiều) |
| O09 | Vị trí | `location` → `location` | Có | Tính số line, sảnh |
| O10 | Khách đảm bảo | `guests_guaranteed` → cùng tên | Có | Tính |
| O11 | Khách dự phòng | `guests_reserve` → cùng tên | Có | Tính |
| O12 | Giá trị dự tính | — | Không | — |
| O13 | Cụ thể (set mặn ×N, set chay ×N) | — | **Không** | Đã chốt cho Kit (19/12/2026) nhưng code chưa đọc; số khách Mặn / Chay hiện lấy từ dòng đầu O14 |
| O14 | Thực đơn | `menu` → `menu_text` | Có | Kit: bảng từ khóa món, tách Mặn / Chay |
| O15 | Chi phí khác | — | Không | — |
| O16 | Thức uống | `drinks` → `drinks_text` | Có | F&B: bảng từ khóa thức uống |
| O17 | Ưu đãi | — | Không | — |
| O18 | Sắp xếp | `arrangement` → `arrangement_text`; `layout_code` | Có | F&B: số bàn (gồm dự phòng); mã layout |
| O19 | Lobby | — | Không | — |
| O20 | Hình thức phục vụ | `service_style` → `service_text` | Có | F&B: Portion / chia món tại bàn |
| O21 | Thu ngân / Kế toán | — | Không | — |
| O22 | Kỹ thuật | `technical` → `technical` | Có | Kỹ thuật; số tấm sân khấu / catwalk |
| O23 | Bếp hậu cần | — | Không | — |
| O24 | Shop hoa | — | Không | Gợi ý màu hồng lúc đánh dấu, chưa chốt dùng |
| O25 | Chương trình | — | Không | — |
| O26 | Biểu ngữ & phông màn | `banner` → `banner` | Có | Kỹ thuật |
| O27 | Security | — | Không | — |
| O28 | Ghi chú (ảnh) | — | Không | — |

## Chọn lại từng ô

Người dùng chọn lại từng ô (dùng hay không, cho bộ phận nào, đọc nội dung gì, hiện ở đâu) trên bảng chọn "Chọn ô BEO O01–O28": https://claude.ai/artifact/U5P2ynerf5r28kcyYCzKqD (chỉ chủ sở hữu xem được). Kết quả chọn ghi vào mục dưới, từng ô một, kèm ngày.

### Kết quả người dùng chọn

21/12/2026: bảng chọn để trống; Claude điền sẵn cột "dùng?" và "bộ phận" theo các lựa chọn đã chốt (19/12, 21/12); người dùng: "Có thông tin rồi thì làm" → áp dụng như dưới.

| Mã | Dùng | Bộ phận |
|---|---|---|
| O01, O03 | Giữ như hiện tại | Mọi bộ phận |
| O05, O06, O08, O09, O10, O11 | Dùng để tính | Mọi bộ phận |
| O07 | Chỉ hiện thông tin | Mọi bộ phận |
| O13, O14 | Dùng để tính | Kit |
| O16, O18, O20 | Dùng để tính | F&B |
| O22, O26 | Dùng để tính | Kỹ thuật |
| O02, O04, O12, O15, O17, O19, O21, O23, O24, O25, O27, O28 | Không dùng | — |

- **O13 (làm code):** đọc số khách set mặn / set chay từ ô "CỤ THỂ" (ví dụ "Set menu mặn - share (x400)", "Set menu chay - portion (x01)"), dùng thay cho dòng đầu O14; O13 không đọc được thì vẫn lấy từ dòng đầu O14 như cũ.
- Cột "hiện ở đâu": chưa chọn, giữ như app hiện tại.
