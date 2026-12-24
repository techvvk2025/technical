# Tài liệu kỹ thuật: Hub ứng dụng, công tắc theo tính năng, đồng bộ Google Sheet

Dành cho người tiếp tục phát triển. `README.md` hướng dẫn khởi tạo, chạy, triển khai, sử dụng và sửa lỗi; file này mô tả **logic bên trong**:
(1) hub ứng dụng với công tắc bật/tắt theo app, theo tính năng, theo bộ phận và theo người, (2) đồng bộ Google Sheet (TASK-105) và đồng bộ định kỳ, (3) các gói đóng kín (Lịch tiệc, Hồ sơ kỹ thuật, Sửa chữa).

Mỗi mục ghi rõ phần nào **đã được test** và phần nào **chưa kiểm chứng** (xem mục 11).

---

## 1. Ý tưởng chính

Hệ thống gồm ba lớp:

| Lớp | Là gì | Bật/tắt được? |
|---|---|---|
| **Lõi** | Đăng nhập, đổi mật khẩu, trang danh sách ứng dụng `/apps`, Cài đặt `/settings`, các hàm dùng chung (`current_user`, `current_month`, …) | Không. Để quản trị viên không tự khóa mình ra khỏi hệ thống |
| **App** | Một nhóm trang + một nhóm hàm server. Hiện có 5: `maintenance`, `suachua`, `events`, `hoso`, `mail` | Có, và có vai trò được dùng |
| **Tính năng** | Một phần nhỏ trong app (ví dụ "Sửa lịch tháng", "Đồng bộ Google Sheet") | Có, và có vai trò được dùng |

Quy tắc quyết định. Hàm gộp duy nhất là `evaluate` (`src/server/apps.rs`; lớp chặn `guard`, menu và màn "Xem thử như…" đều dùng nó), dựa trên `decide` cho từng mức app/tính năng. Thứ tự đầy đủ (từ migration 0018/0019 có thêm bộ phận và ngoại lệ theo người):

1. ADMIN luôn được.
2. App hoặc tính năng đang **tắt** thì chặn mọi người khác (kể cả khi có ngoại lệ "luôn hiện").
3. Ngoại lệ theo người (`feature_user_overrides`, bắt buộc có lý do): "luôn ẩn" chặn; "luôn hiện" cho dùng, bất kể vai trò và bộ phận.
4. Không có ngoại lệ: đúng vai trò của app, đúng vai trò của tính năng, và nếu tính năng có `allowed_departments` thì phải thuộc bộ phận được phép; người chưa có bộ phận bị chặn (QT15, TASK-180). `min_role` trong code vẫn do từng hàm server tự kiểm.

Phần dưới là bản mô tả gốc theo công tắc + vai trò (vẫn đúng ở các bước 1, 2, 4):

1. **ADMIN luôn được vào và xem được mọi thứ**, kể cả app/tính năng đang tắt (công tắc chỉ dành cho người khác). Trên `/apps`, app đang tắt vẫn hiện cho admin kèm nhãn "Đang tắt · chỉ quản trị viên thấy".
2. Mục đang **tắt** thì chặn mọi vai trò khác.
3. Vai trò khác chỉ được vào nếu có trong danh sách `allowed_roles` của mục đó.
4. Chưa biết người dùng (`None`, chưa đăng nhập): chỉ bị chặn khi mục tắt. Việc bắt đăng nhập do lớp `require_login` và các hàm `require_*` lo.
5. Một yêu cầu phải qua **app trước, rồi tính năng**. Tắt cả app thắng mọi công tắc tính năng bên trong.
6. Hệ quả: tắt một tính năng **không** ngăn admin dùng nó (kể cả tính năng ghi như "Sửa lịch tháng"). Công tắc nhằm khóa người dùng khác; quyền hạn của admin vẫn do `require_admin` và các hàm `require_*` quyết định như cũ. Nếu sau này cần "tắt cho cả admin" hoặc "admin chỉ xem, không sửa", đổi trong `decide` và `guard`.

**Công tắc chỉ thu hẹp quyền, không mở rộng.** Mỗi tính năng có `min_role` (mức thấp nhất mà code cho phép). Ví dụ "Đồng bộ Google Sheet" có `min_role = ADMIN`: dù ai đặt EDITOR vào danh sách, server sẽ bỏ vai trò đó khi lưu (`clean_feature_roles`), và chính hàm server vẫn gọi `require_admin()`. Công tắc là lớp chặn **thêm**, không thay thế `require_*` trong từng hàm.

Hai lớp bảo vệ độc lập:
- **Lớp ngoài (middleware `guard`)**: chặn theo đường dẫn, theo công tắc.
- **Lớp trong (`require_user/editor/admin` trong từng hàm server)**: chặn theo vai trò cố định của code. Giữ nguyên, không được bỏ.

---

## 2. Luồng một yêu cầu

Thứ tự lớp trong `src/main.rs` (lớp thêm sau thì nằm ngoài):

```
yêu cầu → security_layer → require_login → guard → route/hàm server
```

`tests/security_audit.rs::main_layers_are_in_the_right_order` kiểm tra thứ tự này. Không đổi thứ tự: `guard` cần chạy sau `require_login`.

`guard` làm:

1. Lấy `path`. Tìm app: `apps::app_for_path(path)`. Không thuộc app nào (lõi) → cho qua.
2. Tìm tính năng: `apps::feature_for_path(path)`.
   - Với `/api/<app>/<tên hàm><hash>`: bỏ các chữ số cuối (hash xxh64 dạng số thập phân) để lấy tên hàm, tra trong `FEATURE_FNS`.
   - Với trang: tra `FEATURE_ROUTES` (luật đứng trước thắng, hỗ trợ `:param`).
3. Đọc `snapshot` (cài đặt mọi app và tính năng, cache 10 giây).
4. Chỉ tra phiên đăng nhập khi **thật sự cần biết vai trò** (xem `open_to_all` / `open_from`). Mặc định hầu hết yêu cầu không phải tra thêm database.
5. `decide` cho app, rồi cho tính năng. Bị chặn thì:
   - **Trang**: chuyển hướng 303 tới `/apps?app=<khóa app>&why=off|role` (thêm `&feature=<khóa tính năng>` nếu bị chặn ở mức tính năng). Trang hub hiện thông báo.
   - **Hàm server `/api/...`**: trả 403 kèm câu tiếng Việt.
6. Nếu **không đọc được cài đặt** (lỗi database), `guard` **cho qua** (fail-open): các hàm phía sau cũng cần database nên sẽ tự báo lỗi. Đây là lựa chọn có chủ đích; nếu muốn an toàn hơn thì đổi thành chặn, nhưng khi database lỗi cả hệ thống cũng không dùng được.

Sau khi đổi cài đặt, cache được xóa ngay trên tiến trình đó. Nếu chạy nhiều bản server song song thì bản khác có thể chậm tối đa 10 giây mới thấy thay đổi. [Suy luận từ code; chưa chạy nhiều bản để thử.]

---

## 3. Danh mục app

Nguồn duy nhất: `src/apps.rs` (`APPS`, `ROUTE_RULES`). Phần dưới là bản sao để đọc, nếu lệch thì **code là đúng**.

| Khóa | Tên | Trang mở | Vai trò mặc định |
|---|---|---|---|
| `maintenance` | Bảo trì thiết bị | `/bao-tri/tong-quan` (`/dashboard` chuyển hướng sang đây) | ADMIN, EDITOR, VIEWER |
| `suachua` | MAINTENANCE REQUIRED (hằng số `SUACHUA_NAME` trong `src/apps.rs`, tên tạm; menu và hub cùng dùng) | `/sua-chua` | ADMIN, EDITOR, VIEWER |
| `events` | Lịch tiệc | `/events` | ADMIN, EDITOR, VIEWER |
| `hoso` | Hồ sơ kỹ thuật | `/ho-so` | ADMIN, EDITOR, VIEWER |
| `mail` | Quét mail | `/events/admin` (chuyển hướng tới Cài đặt → Nguồn dữ liệu) | chỉ ADMIN |

Đường dẫn → app (`ROUTE_RULES`, khớp theo đoạn đường dẫn, `/events` khớp `/events/12` nhưng không khớp `/eventsx`):
`/events/admin`→mail, `/events`→events, `/ho-so`→hoso, `/sua-chua`→suachua, và `/bao-tri`, `/dashboard`, `/equipment`, `/maintenance`, `/import-export`, `/export` → maintenance.
`/api/<khóa app>/...` → app có khóa đó. Mọi đường dẫn khác (kể cả `/`, `/login`, `/settings`, `/api/<hàm lõi>`) là lõi.

Trang chủ `/` là **Tổng quan KPI** (`src/home`), như trước khi có hub. Danh sách ứng dụng (hub) ở `/apps` (`src/pages/hub.rs`); `/overview` đã bỏ (ra trang không tìm thấy).

---

## 4. Danh mục tính năng

Nguồn duy nhất: `src/apps.rs` (`FEATURES`, `FEATURE_FNS`, `FEATURE_ROUTES`). Bảng dưới sinh từ code lúc viết tài liệu.
"Mức tối thiểu" là `min_role`. Khi mới tạo, vai trò được dùng = mọi vai trò từ mức tối thiểu trở lên.

App `banquet` đã bỏ (13/12/2026): trang `/events/banquet` bị xóa; thẻ lịch tiệc 7 ngày ở trang chủ (`upcoming_banquet`) thuộc `events.month`; đồng bộ Google Sheet lịch tiệc thuộc `events.sync`. Các dòng `banquet` / `banquet.*` còn trong `app_settings` / `feature_settings` trên database cũ bị bỏ qua khi nạp cấu hình (`snapshot` chỉ lấy khóa có trong code), không cần xóa. Bảng dưới (27 tính năng) được sinh từ `FEATURES`, `FEATURE_FNS`, `FEATURE_ROUTES` ngày 15/12/2026; nếu lệch thì **code là đúng**.

#### Bảo trì thiết bị (`maintenance`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `maintenance.overview` | Tổng quan | Người theo dõi trở lên | `/bao-tri/tong-quan`, `/dashboard` (chuyển hướng) | `dashboard_data` |
| `maintenance.equipment_view` | Danh sách thiết bị | Người theo dõi trở lên | `/equipment` | `list_equipment`, `equipment_filter_options` |
| `maintenance.equipment_add` | Thêm thiết bị | Người quản trị trở lên | — | `create_equipment` |
| `maintenance.equipment_detail` | Chi tiết thiết bị | Người theo dõi trở lên | `/equipment/:id` | `get_equipment_detail`, `equipment_maintenance_log` |
| `maintenance.equipment_update` | Sửa thiết bị | Người quản trị trở lên | — | `update_equipment` |
| `maintenance.equipment_hide` | Ẩn thiết bị | Người quản trị trở lên | — | `hide_equipment` |
| `maintenance.equipment_edit` | (đã tách, không còn dùng) | Người quản trị trở lên | — | — |
| `maintenance.annual_view` | Xem kế hoạch năm | Người theo dõi trở lên | `/maintenance/annual` | `list_annual_plan`, `annual_status_counts` |
| `maintenance.monthly_view` | Xem lịch tháng | Người theo dõi trở lên | `/maintenance/monthly` | `monthly_status_counts`, `list_monthly_grid`, `month_calendar` |
| `maintenance.history_view` | Xem lịch sử bảo trì | Người theo dõi trở lên | `/maintenance/history` | `list_history` |
| `maintenance.history_add` | Thêm lần bảo trì | Người quản trị trở lên | — | `history_device_options`, `add_history_entry` |
| `maintenance.history_delete` | Xóa lần bảo trì | Người quản trị trở lên | — | `delete_history_entry` |
| `maintenance.history_edit` | (đã tách, không còn dùng) | Người quản trị trở lên | — | — |
| `maintenance.repairs` | Xem lịch sử sửa chữa | Người theo dõi trở lên | `/maintenance/repairs` | `list_repairs` |
| `maintenance.export` | Xuất file (CSV/Excel) | Người theo dõi trở lên | `/export/*` | — |
| `maintenance.import` | Nhập dữ liệu CSV | Chỉ quản trị viên | — | `preview_import`, `commit_import`, `list_imports` |
| `maintenance.sheet_sync` | Đồng bộ Google Sheet | Chỉ quản trị viên | — | `preview_sheet_sync`, `commit_sheet_sync` |

#### Sửa chữa (`suachua`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `suachua.overview` | Tổng quan | Người theo dõi trở lên | `/sua-chua/tong-quan` | `suachua_overview`, `suachua_summary` |
| `suachua.view` | Xem yêu cầu sửa chữa | Người theo dõi trở lên | `/sua-chua/anh/:id`, `/sua-chua/*` | `suachua_list`, `suachua_detail`, `suachua_badges` |
| `suachua.report` | Báo sửa chữa | Người theo dõi trở lên | `/sua-chua/anh` | `suachua_options`, `suachua_search_devices`, `suachua_report`, `suachua_note` |
| `suachua.claim` | Nhận sửa | Người quản trị trở lên | — | `suachua_claim`, `suachua_assign`, `suachua_assignees`, `suachua_result_decide`, `suachua_release` |
| `suachua.detail` | Chi tiết yêu cầu sửa chữa | Mọi vai trò | — | `suachua_detail` tự kiểm (phiếu có việc phải làm thì vẫn mở được cửa sổ xử lý) |
| `suachua.result_*` (7 khóa) | Kết quả: … | Mọi vai trò (Người theo dõi: phiếu được giao, chờ duyệt) | — | `suachua_result` tự kiểm theo kết quả (`OUTCOME_FEATURES`) |
| `suachua.handle` | (đã tách, 0037) | — | — | Không còn hàm nào dùng, giữ dữ liệu cũ |
| `suachua.approve` | Duyệt hủy thiết bị | Chỉ quản trị viên | — | `suachua_scrap_decide` |
| `suachua.settings` | Cài đặt Sửa chữa | Chỉ quản trị viên | — | `suachua_settings_get`, `suachua_settings_save`, `suachua_settings_check`, `suachua_sync_now`, `suachua_category_save`, `suachua_area_save` |

#### Lịch tiệc (`events`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `events.overview` | Tổng quan | Người theo dõi trở lên | `/events/tong-quan` | `events_overview`, `events_summary` |
| `events.week` | Lịch tuần | Người theo dõi trở lên | `/events/week` | `load_week`, `load_beo_week` |
| `events.month` | Lịch tháng | Người theo dõi trở lên | `/events` | `load_party_month`, `load_banquet_month`, `upcoming_banquet` |
| `events.match` | Khớp BEO | Chỉ quản trị viên | — | `match_detail`, `confirm_party_match`, `match_overview` |
| `events.match_pick` | Chọn phiếu BEO | Chỉ quản trị viên | — | `set_party_match`, `clear_party_match` |
| `events.detail` | Chi tiết tiệc | Người theo dõi trở lên | `/events/:id` | `get_event` |
| `events.stage` | Mô phỏng sân khấu | Người theo dõi trở lên | `/events/:id/stage` | `get_stage` |
| `events.beo` | Xem phiếu BEO / layout | Người theo dõi trở lên | `/events/:id/pdf`, `/events/:id/layout-pdf`, `/events/:id/xem-beo`, `/events/:id/xem-layout` | — |
| `events.beo_download` | Tải phiếu BEO / layout | Người theo dõi trở lên | hai đường dẫn PDF với `?dl=1` (hàm tự kiểm) | — |
| `events.ccdc` | CHECKS-CC-DC | Người theo dõi trở lên | `/events/checks-cc-dc` | `ccdc_so_luong`, `ccdc_cai_dat` |
| `events.ccdc_edit` | Nhập thông số tiêu chuẩn | Người theo dõi trở lên (và quy tắc 9a) | — | `ccdc_luu_*`, `ccdc_xoa_thiet_bi`, `ccdc_nguoi_sua`, `ccdc_xac_nhan_doi_ma` |
| `events.export` | Xuất file (CSV/Excel) | Người theo dõi trở lên | `/events/xuat` (tự kiểm thêm quyền xem lịch đó) | `ccdc_xuat_excel` |
| `events.pdf` | (đã thay, 0041) | — | — | Không còn hàm nào dùng, giữ dữ liệu cũ |
| `events.sync` | Đồng bộ lịch tiệc | Chỉ quản trị viên | — | `preview_banquet_sync`, `commit_banquet_sync` |

#### Hồ sơ kỹ thuật (`hoso`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `hoso.overview` | Tổng quan | Người theo dõi trở lên | `/ho-so/tong-quan` | `hoso_overview`, `hoso_summary` |
| `hoso.view` | Danh sách hồ sơ | Người theo dõi trở lên | `/ho-so` | `hoso_list`, `hoso_add_options` (tự kiểm quyền thêm) |
| `hoso.detail` | Chi tiết hồ sơ | Người theo dõi trở lên | `/ho-so/:key…`; `/ho-so/tep/:id` tự kiểm: Chi tiết hồ sơ hoặc Hướng dẫn | `hoso_item` |
| `hoso.add` | Thêm file / hồ sơ: Gia hạn | Người quản trị trở lên | `/ho-so/them` tự kiểm theo việc đang làm | — |
| `hoso.add_new` | Thêm file / hồ sơ: Hạng mục mới | Người quản trị trở lên | `/ho-so/them` (như trên) | — |
| `hoso.guide` | Hướng dẫn vận hành | Người theo dõi trở lên | `/ho-so/huong-dan…` | `hoso_hd_list`, `hoso_hd_file` |
| `hoso.guide_add` | Thêm hướng dẫn | Người quản trị trở lên | `/ho-so/huong-dan/them` | `hoso_hd_options` |
| `hoso.export` | Xuất file (CSV/Excel) | Người theo dõi trở lên | `/ho-so/xuat` (tự kiểm thêm Danh sách hồ sơ) | — |
| `hoso.settings` | Nguồn dữ liệu Hồ sơ | Chỉ quản trị viên | — | `hoso_settings_get`, `hoso_settings_save`, `hoso_check` |

#### Quét mail (`mail`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `mail.scan` | Quét mail theo ngày | Chỉ quản trị viên | — | `scan_mail` |
| `mail.refresh` | Làm mới kết quả quét | Chỉ quản trị viên | — | `refresh_mail` |

Ghi chú:
- Tính năng nào có "Trang/đường dẫn" là `—` thì chỉ chặn ở mức hàm server (nút vẫn hiện nhưng bấm sẽ nhận lỗi).
- `/events/admin` và `/import-export` **không gắn tính năng** nào ở mức trang (chỉ xét ở mức app). `/import-export` chứa cả nhập lẫn tải file nên chặn ở mức hàm server.
- Hàm lõi không thuộc tính năng nào: `current_month` (lấy tháng hiện tại; dùng ở trang lịch tháng và các nút tải file, không còn dùng ở thanh trên), `current_user` (Event Visual), toàn bộ `auth.rs`, `settings.rs`, `sheet_sources.rs`, `apps.rs`.
- "Đồng bộ Google Sheet" nằm trong app Bảo trì (theo tiền tố mã nguồn), còn **quản lý nguồn Google Sheet** (thêm/sửa link sheet) vẫn ở lõi Cài đặt.

---

## 5. Cơ sở dữ liệu

| Migration | Nội dung |
|---|---|
| `0009_sheet_sources.sql` | Bảng `sheet_sources` (nguồn sheet; `kind` ∈ `equipment`, `maintenance_log`, `repair_log`) |
| `0010_sheet_sync.sql` | Cột `equipment.device_code`; bảng `maintenance_log_entries`, `repair_log_entries` |
| `0011_app_hub.sql` | Bảng `app_settings(app_key PK, enabled, allowed_roles text[], updated_by, updated_at)` |
| `0012_feature_settings.sql` | Bảng `feature_settings(feature_key PK, …)` cùng cấu trúc |
| `0013_banquet_source.sql` | Cho phép `kind = 'banquet'` trong `sheet_sources` |
| `0014_history_origin.sql` | `maintenance_log_entries.origin/created_by`; `import_logs.kind` thêm `HISTORY` |
| `0015_banquet_links.sql` | Bảng `banquet_event_links` (ghép tay Banquet ↔ phiếu BEO) |
| `0016_stage_layout.sql` | `events.banner/layout_code`, bảng `event_layouts` |
| `0017_ho_so.sql` | Bảng `ho_so_settings`, `ho_so_log` |
| `0018_departments.sql` | Bảng `departments`, cột bộ phận/trưởng bộ phận của `users` |
| `0019_feature_scope.sql` | `feature_settings.allowed_departments`, bảng `feature_user_overrides` |
| `0020_facility_repairs.sql` | Bảng `facility_repairs`, `facility_repair_events` (Sửa chữa v1) |
| `0021_sync_schedule.sql` | Cột chu kỳ/kết quả đồng bộ trong `sheet_sources` |
| `0022_sua_chua_v2.sql` | Sửa chữa v2: `repair_categories`, `repair_areas`, `facility_repair_parts/photos/settings`, thiết bị ngưng sử dụng |

Các migration 0001–0008 tạo nền (người dùng, thiết bị, kế hoạch cũ, nhật ký, phiên, cài đặt, đăng nhập, Lịch tiệc); xem thư mục `migrations/`.

Cả hai bảng cài đặt có `CHECK (allowed_roles <@ ARRAY['ADMIN','EDITOR','VIEWER'])`.

- **Danh sách app/tính năng nằm trong code**, không nằm trong database. Database chỉ lưu **cài đặt**. Mục chưa có dòng thì dùng mặc định trong code.
- Khi khởi động, `ensure_defaults` (gọi trong `main.rs` sau `seed_admin`) thêm dòng mặc định cho app/tính năng mới bằng `INSERT … ON CONFLICT DO NOTHING`, **không ghi đè** cài đặt đã đổi. Thêm app/tính năng mới **không cần viết migration**.
- Mỗi thay đổi thật ghi một dòng vào `maintenance_history` với `entity_type = 'app'`, `action = 'UPDATE'`, `entity_id = NULL` (khóa `entity_id` là UUID nên không dùng được cho khóa chữ), `summary` nêu tên, `before_data`/`after_data` là JSON. Đặt lại đúng giá trị cũ **không** ghi thêm. Tab Nhật ký trong Cài đặt gọi loại này là "Ứng dụng".
- Việc sửa dùng transaction với `SELECT … FOR UPDATE` để hai quản trị viên sửa cùng lúc không ghi chồng.

### Lưu ý khi viết migration (đã gặp sự cố thật)

sqlx lưu **SHA-384 của đúng các byte** của file migration. Nếu file được commit với dòng CRLF rồi sau đó thành LF (hoặc ngược lại), lần deploy sau báo `migration N was previously applied but has been modified`. Sự cố này đã xảy ra với migration 9 trên Render và đã được sửa bằng cách cập nhật `_sqlx_migrations.checksum` thủ công.
File `.gitattributes` đã có dòng `migrations/*.sql text eol=lf` để chống tái diễn (đặc biệt trên Windows): không xóa file này, không lưu lại file migration bằng trình soạn thảo đổi dòng.
Luật chỉ-THÊM (bảng, cột có DEFAULT, index; rollback giữ file migration) xem `README.md` mục A9. Từ TASK-109, `run_migrations` bật `set_ignore_missing(true)`: database có migration mới hơn code thì app vẫn chạy, ghi WARN và hiện băng vàng cho ADMIN (`db::unknown_migrations`); checksum lệch hoặc migration chạy dở vẫn dừng app.
Không bao giờ sửa file migration đã áp dụng lên database thật; thêm migration mới.

---

## 6. Hàm server và tiền tố

Mỗi hàm server của một app phải có `#[server(prefix = "/api/<khóa app>")]`. URL thực tế là `/api/<khóa app>/<tên hàm><hash>`, trong đó hash là xxh64 dạng số thập phân (đã đối chiếu mã nguồn `server_fn_macro` 0.8.12).

Hệ quả bắt buộc:
- **Tên hàm server của app không được tận cùng bằng chữ số**, vì `guard` bỏ chữ số cuối để lấy tên hàm.
- Hàm lõi **không** có `prefix`.
- Mỗi hàm server có tiền tố app phải có đúng một dòng trong `FEATURE_FNS`, trỏ tới tính năng **cùng app**.
- Mọi hàm server mới phải thêm vào danh sách USER/EDITOR/ADMIN trong `tests/security_audit.rs` và gọi `require_*` tương ứng (test đó đọc mã nguồn và sẽ fail nếu thiếu).
- Mọi hàm server mới cũng phải khai báo ở `DOC` (chỉ đọc) hoặc `GHI` trong `src/server/auth/xem_thu.rs`: khi Admin "Xem như người này", hàm không nằm ở `DOC` bị chặn. Hàm đọc mà có ghi dấu vết theo người (mốc đã xem, bản nháp) phải bỏ qua phần ghi khi `user.xem_thu`. `tests/app_isolation.rs` kiểm.

---

## 7. Giao diện

| File | Việc |
|---|---|
| `src/pages/hub.rs` | Trang `/apps`: thẻ app mà người dùng được vào; thông báo khi bị chuyển về từ `/apps?app=…&why=…&feature=…` |
| `src/components/settings_apps.rs` | Tab "Ứng dụng" trong Cài đặt (chỉ ADMIN): công tắc + ô chọn vai trò cho app, và cho từng tính năng bên dưới. Tính năng chỉ hiện ô vai trò từ `min_role` trở lên |
| `src/state.rs` | `AppsContext` (kết quả `my_apps`), `app_visible` |
| `src/components/nav.rs`, `app_header.rs` | Menu chính/phụ ẩn mục của app đang tắt hoặc không đủ quyền. Khi đang tải hoặc lỗi thì **vẫn hiện** (không giấu nhầm) |
| `src/api/apps.rs` | `my_apps` (mọi người dùng), `list_apps_admin`, `set_app_enabled`, `set_app_roles`, `set_feature_enabled`, `set_feature_roles` (ADMIN) |

Menu và nút đã ẩn theo cả app lẫn tính năng (mục 9e, `FeaturesContext`); chặn thật vẫn nằm ở server.

Tắt app A **không chạm** app B ở lớp chặn. Nhưng nếu một trang của A có gọi hàm server của B thì tắt B sẽ làm phần đó của trang A lỗi. Chưa rà soát đầy đủ điểm này [Chưa xác minh].

### 7.1 Khung giao diện, thanh ứng dụng điện thoại, ô chọn năm

Hướng dẫn tự sửa chữ/màu/kích thước cho người không chuyên nằm ở `README.md`, mục "Cách đổi giao diện" → 8. Phần dưới đây ghi **logic**.

| Phần | Việc làm | Ghi chú kỹ thuật |
|---|---|---|
| `src/app.rs` | Bảng route. `/` → `home::HomePage` (Tổng quan); `/apps` → `pages::hub::HubPage`. Meta viewport có `viewport-fit=cover` | `viewport-fit=cover` để `env(safe-area-inset-bottom)` chừa chỗ cho thanh cử chỉ của điện thoại |
| `src/components/app_header.rs` | `TopRow` (thanh trên mỏng), `MainMenu` + `SubMenu` (máy tính, `hidden … md:flex`), `BottomNav` (điện thoại, `md:hidden`) | `BottomNav` cố định ở đáy (`fixed inset-x-0 bottom-0`); nút trái bật/tắt `open`, danh sách `absolute bottom-full`; lớp phủ trong suốt `fixed inset-0` đóng danh sách khi bấm ra ngoài; một `Effect` theo `path` đóng danh sách sau khi chuyển trang. Dải tab bên phải là `sub_items(current)` trong `overflow-x-auto` |
| `src/components/nav.rs` | `SECTIONS`, `MAINTENANCE_SUB`, `active_section(path)` | Dùng chung cho thanh máy tính và thanh điện thoại. Mục QUẢN TRỊ chỉ hiện cho ADMIN, trỏ tới `/settings`; hàng menu con của nó là `SETTINGS_TABS` (các tab Cài đặt, chọn bằng `?tab=<khóa>`, khóa hợp lệ lấy qua `settings_tab_key`, mặc định `users`). Quét mail là nhóm Mail trong tab `sources` (`settings_sources.rs` + `event_visual/settings.rs`); `/events/admin` chỉ còn chuyển hướng về `/settings?tab=sources` và vẫn thuộc app `mail` ở luật chặn theo app; mục có `app: Some(khóa)` ẩn theo `app_visible` |
| `src/state.rs` | `YEARS`, `year_at_vn`, `clamp_year`, `current_year()`, `AppState.year` | Năm mặc định = năm hiện tại giờ Việt Nam (UTC+7). `year_at_vn` là hàm thuần, server và trình duyệt cùng dùng để năm lúc hydrate khớp bản render ở server. `clamp_year` ép về khoảng `YEARS` |
| `src/components/year_select.rs` | `YearSelect`: ô chọn năm gắn với `AppState.year` | Thay cho ô năm trên thanh trên. Đặt trong `PageHeader` của Kế hoạch năm, Lịch sử, Dashboard và đầu Tổng quan `/` |
| `src/components/segmented.rs` | Thanh tab dạng viên thuốc (Cài đặt) | `overflow-x-auto` + `touch-pan-x` + `overscroll-x-contain`; nút `shrink-0 whitespace-nowrap` nên không xuống dòng mà kéo ngang. Phương án xuống dòng (nhánh `fix-segmented-wrap`) đã bỏ |
| `src/components/layout.rs` | `Frame`: điện thoại tràn hết bề ngang, không viền; từ `sm` bo tròn | |
| `src/components/page.rs` | `PageHeader`: điện thoại chữ nhỏ, ẩn mô tả | (`breadcrumb.rs` đã bỏ) |
| `src/components/equipment_table.rs` | Dưới `md`: danh sách thẻ; từ `md`: bảng | Cột `model_code` có nhãn "Mã tài sản" (xem 7.2) |
| `src/components/slow_hint.rs` | `SlowSpinner` (đặt một lần ở `app.rs`, ngoài khung) kiểm tra mỗi 250 ms xem trang có phần tử mang thuộc tính `data-slow-hint` không (khung xương `TableSkeleton` và `RoutingMarker` khi đang chuyển trang); thấy liên tục ≥ 2 giây thì vẽ đúng một `.slow-spinner`, hết thấy thì tắt ngay. Không còn bộ đếm theo vòng đời component | CSS trong `style/tailwind.css`; điện thoại nâng lên trên thanh dưới (`3.5rem`). **Lý do:** khi hydrate, Leptos dựng khung xương của `Suspense`/`Transition` và chạy Effect của nó dù không hiện và không gỡ, nên bộ đếm cũ kẹt > 0 và vòng xoay hiện mãi (đã đo trên `/`, `/equipment`, `/dashboard`, `/settings`, `/apps`) |
| `style/tailwind.css` | `body:has(.bottom-nav)` thêm `padding-bottom` dưới 1024 px; `.slow-spinner` | Số `3.5rem` phải khớp độ cao thanh dưới (`h-14` trong `BottomNav`) |

Quy ước màn hình (sửa 23/12/2026): `sm` = 640 px, `md` = 768 px, `lg` = 1024 px. **Khung menu đổi ở 1024 px**: dưới 1024 px (điện thoại, máy tính bảng dọc) dùng thanh trên + thanh menu dưới, từ 1024 px dùng menu trái; nội dung trang vẫn đổi từ kiểu điện thoại ở 768 px. Các chỗ phải đổi cùng nhau: `lg:` ở `app_header.rs`, `@media 1023.98px` trong `style/tailwind.css`, mốc 1024 ở hai `menu_place`.

**Màn hình lớn:** từ 1600 px cỡ chữ gốc to dần (`html { font-size }` ở `style/tailwind.css`, cùng công thức `browser::he_so_chu`): 1600 = 16, 1920 = 18, 2560 = 22, tối đa 26 px. Kích thước trong class viết bằng **rem**, không viết px (13px = `0.8125rem`); test `co_chu_viet_bang_rem` chặn cỡ chữ px.

Điểm cần biết:
- Guard chặn trang của app tắt bằng 303 về `/apps?app=<khóa>&why=<lý do>` (thêm `&feature=<khóa>` khi bị chặn ở mức tính năng). Trước đây đích là `/`.
- `current_month` không còn được thanh trên dùng.
- Thêm một trang cần đổi năm: đặt `<YearSelect />` vào `PageHeader` của trang đó.

### 7.2 Nhãn "Mã tài sản"

Giá trị cột `model_code` (hiển thị ở bảng, thẻ điện thoại, form, trang chi tiết) là **mã tài sản do kế toán quyết định** (theo xác nhận của người dùng). Giao diện gắn nhãn "Mã tài sản". Tên cột database `model_code` và tiêu đề "MÃ THIẾT BỊ" trong file CSV xuất/nhập **không đổi**, để nhập lại file đã xuất vẫn ánh xạ đúng. Với đồng bộ Google Sheet: cột `MODEL` (cột G) vào `model_code`, cột `MÃ THIẾT BỊ` (cột D) vào `device_code`; nhập CSV kế hoạch năm thì cột `MÃ THIẾT BỊ` vào `model_code`. Hai nguồn này khác nhau, nên cùng một cột `model_code` có thể mang ý nghĩa khác tùy nguồn [Chưa xác minh: dữ liệu thật của người dùng]. `device_code` chưa hiển thị ở đâu.

---

## 8. Cách thêm mới

### 8.1 Thêm một app mới

1. `src/apps.rs`: thêm một dòng `AppDef` vào `APPS` và các luật trang vào `ROUTE_RULES`.
2. Gắn `#[server(prefix = "/api/<khóa>")]` cho mọi hàm server của app.
3. Thêm tính năng vào `FEATURES`, hàm vào `FEATURE_FNS`, trang vào `FEATURE_ROUTES` (xem 8.2).
4. Thêm hàm vào `tests/security_audit.rs` và gọi `require_*`.
5. Nếu app có menu riêng: thêm `Section` trong `src/components/nav.rs` với `app: Some("<khóa>")`.
6. Khởi động server: dòng cài đặt mặc định tự được tạo. Không cần migration.
7. **Tô màu ngay từ đầu, ô và khối màu theo nội dung (người dùng chốt 23/12/2026):** thêm `.mau-<khóa>` trong `style/tailwind.css`, thẻ Trang chủ và trang Tổng quan dùng khung chung; các bước và mọi quy tắc giao diện khác ở `docs/giao-dien/tieu-chuan-thiet-ke.md`. Test `apps::tests::moi_ung_dung_deu_co_mau` báo lỗi khi thiếu.

### 8.2 Thêm một tính năng vào app có sẵn

1. `FEATURES`: `FeatureDef { key: "<app>.<tên>", name, description, min_role }`. Khóa có dạng `<khóa app>.<tên>`; khóa được lưu trong database nên **không đổi tên** sau khi đã dùng.
2. `FEATURE_FNS`: `("<tên_hàm_server>", "<khóa tính năng>")` cho từng hàm.
3. `FEATURE_ROUTES` nếu có trang riêng (luật cụ thể hơn đặt trước).
4. Chạy test (mục 10). Test sẽ chỉ ra hàm nào chưa được xếp.

### 8.3 Test sẽ bắt những lỗi nào

- `tests/app_isolation.rs::every_server_function_has_the_prefix_of_its_app`: hàm của app thiếu/sai `prefix`, hàm lõi lỡ có `prefix`.
- `tests/app_isolation.rs::every_app_function_belongs_to_a_feature_of_the_same_app`: hàm chưa thuộc tính năng nào, thuộc tính năng của app khác, tên hàm tận cùng bằng số, dòng thừa trong `FEATURE_FNS`.
- `src/apps.rs` (unit test): khóa trùng, tính năng trỏ tới app không tồn tại, luật trang trỏ tới tính năng khác app.
- `tests/security_audit.rs`: hàm server thiếu `require_*`, thứ tự lớp trong `main.rs`.

---

## 9. Đồng bộ Google Sheet (TASK-105)

Đồng bộ là một chiều **sheet → ứng dụng** đối với các nguồn trong `sheet_sources`. Từ 23/12/2026 hai nguồn thiết bị và lịch sử bảo trì có thêm phần **ghi ngược** riêng (mục 9o); sửa chữa (lịch sử), Banquet vẫn chỉ đọc; Năng Lượng ghi được từ 24/12/2026 (mục 9u). Ngoại lệ là hai gói riêng **Hồ sơ kỹ thuật** và **Sửa chữa**, có ghi vào Sheet/Drive (cần quyền Người chỉnh sửa; xem các mục gói bên dưới). Màn hình quản lý nằm ở QUẢN TRỊ → tab **Nguồn dữ liệu**.

**Cấu hình**
- Mỗi nguồn là một dòng `sheet_sources` (`kind`, `label`, `sheet_id`, `sheet_range` mặc định `A:Z` gồm cả tên tab nếu có, `header_row` mặc định 1, `is_active`; mỗi `label` và mỗi cặp `sheet_id`+`sheet_range` là duy nhất), quản lý ở Cài đặt → Nguồn dữ liệu (`src/server/sheet_sources.rs`).
- Khóa Service Account: lưu trong database (bảng `google_keys`, nhập ở QUẢN TRỊ › Nguồn dữ liệu › Cài đặt › A. Khóa Google; nhiều khóa, mỗi ứng dụng chọn một, không chọn = khóa Mặc định). Không còn đọc biến môi trường (TASK-219). Phải là khóa dạng **JSON**, không phải P12. Sheet phải được chia sẻ cho email của Service Account. Tiến trình tự nạp lại khóa khi một nơi khác dùng chung database đổi khóa (kiểm tối đa mỗi 20 giây khi đang dùng khóa).
- **Repo công khai**: không đưa ID sheet thật, `.env`, khóa vào code, SQL hay git. `.env`, `secrets/`, `data/` đã nằm trong `.gitignore`.
- `GOOGLE_SHEETS_API_BASE` chỉ dùng cho test (máy chủ giả).

**Hai bước** (`src/api/sheet_sync.rs`, chỉ ADMIN, mỗi bước nhận `source_id`): `preview_sheet_sync` rồi `commit_sheet_sync`. Nguồn đang tắt (`is_active = false`) bị từ chối.
- Xem trước: chạy **đủ mọi bước trong một transaction rồi hoàn tác**, nên số liệu xem trước là số liệu thật sẽ ghi.
- Lưu: đọc lại sheet, kiểm tra lại từ đầu rồi ghi.
- Nút "Kiểm tra kết nối" ở Cài đặt chỉ đọc thử vài dòng, **không** đồng bộ.

**Ghép cột theo TÊN tiêu đề, không theo chữ cái cột** (`parse.rs`). So tên không phân biệt hoa thường và bỏ mọi khoảng trắng. Thiếu cột bắt buộc → `SyncError::Blocked` (chặn, không ghi gì).

| Nguồn | Cột bắt buộc | Cột khác |
|---|---|---|
| `equipment` | ID THIẾT BỊ, NHÓM THIẾT BỊ, TÊN THIẾT BỊ | LOẠI, MÃ THIẾT BỊ, VỊ TRÍ, MODEL, TẦN SUẤT BẢO TRÌ |
| `maintenance_log` | NGÀY BẢO TRÌ, ID THIẾT BỊ | NHÓM, LOẠI, TÊN, VỊ TRÍ, HÌNH THỨC, NỘI DUNG BẢO TRÌ, HÌNH ẢNH, NGƯỜI THỰC HIỆN, NGƯỜI HỖ TRỢ, GHI CHÚ |
| `repair_log` | NGÀY GHI NHẬN, ID THIẾT BỊ, TÊN THIẾT BỊ, TÌNH TRẠNG/ MÃ LỖI | NGÀY BẮT ĐẦU/HOÀN THÀNH SỬA CHỮA, VỊ TRÍ, NGUYÊN NHÂN, PHƯƠNG ÁN SỬA CHỮA, TÌNH TRẠNG SAU SỬA CHỮA, NGƯỜI NHẬP, NGƯỜI HỖ TRỢ, GHI CHÚ |

**Quy tắc từng loại**
- **Thiết bị**: khóa là ID (`equipment.code`). Có dòng mới / dòng đổi (liệt kê từng trường đổi) / không đổi / có trong database mà không còn trong sheet. Cột D "MÃ THIẾT BỊ" lưu ở `equipment.device_code`, tách khỏi `code` (cột A) và `model_code` (MODEL). Tần suất được chuẩn hóa về nhãn chuẩn; nhãn "Chưa đặt" / "Không áp dụng" được chấp nhận.
- **Lịch sử bảo trì**: lưu vào `maintenance_log_entries`; kế hoạch năm/tháng và Tổng quan tự tính từ bảng này (mục 9b). (Câu cũ "không tự đánh dấu đã làm vào lịch tuần" đã hết hiệu lực: lịch tuần thủ công đã bỏ.) Chống nhập lặp bằng `fingerprint` = SHA-256 của (ngày, ID, hình thức, nội dung) + số lần xuất hiện (`#1`, `#2`…), nên đồng bộ lại nhiều lần không nhân đôi dòng; hai dòng giống hệt trong sheet vẫn là hai dòng. ID chưa có trong danh sách thiết bị vẫn nhập được (không dùng khóa ngoại) và tự khớp khi thiết bị được thêm sau; các ID lạ được đếm một lần cho mỗi mã và liệt kê để bổ sung.
- **Sửa chữa**: bắt buộc có ngày ghi nhận. `equipment_code` có thể trống (khi đó `title` mô tả sự cố). Vân tay chỉ gồm cột ổn định (ngày ghi nhận, ID, tên, tình trạng/mã lỗi); các cột tiến độ (ngày bắt đầu/hoàn thành, nguyên nhân, phương án, tình trạng sau) **không** vào vân tay vì được điền dần, nên đồng bộ lại **cập nhật** dòng cũ thay vì tạo dòng mới.
- Cột có dữ liệu nhưng chương trình chưa lưu (`unsaved_columns`) được báo ở bản xem trước.

**Nguồn Lịch Banquet (`kind = 'banquet'`, migration 0013)**: cùng bảng `sheet_sources`, quản lý, kiểm tra kết nối, bật/tắt, xóa như các nguồn khác; đồng bộ có xem trước nhưng đi qua hai hàm riêng (`preview_banquet_sync`, `commit_banquet_sync` trong `src/event_visual/api.rs`, chỉ ADMIN, thuộc tính năng `events.sync`). Logic ở `src/event_visual/server/banquet.rs`: `pick_columns` lấy cột theo **vị trí** (C=ngày, D=giờ, E=sự kiện, F=khách, G=sảnh), `parse_rows` bỏ dòng không có ngày hợp lệ (kể cả dòng tiêu đề), `plan` so với bảng `banquet_events` theo tập nhiều phần tử (dòng giống hệt vẫn là hai dòng) để ra dòng mới / không đổi / sẽ bị xóa, `run_rows` xem trước (không ghi) hoặc ghi. **Khác thiết bị**: đồng bộ thật **xóa rồi nạp lại toàn bộ** `banquet_events` trong một transaction, nên dòng không còn trong sheet bị xóa (hộp xem trước ghi rõ "SẼ BỊ XÓA"); sheet không có dòng ngày hợp lệ thì bị chặn và giữ nguyên dữ liệu. Mỗi lần đồng bộ thật ghi một dòng `IMPORT` vào `maintenance_history`. Hai biến môi trường cũ `GOOGLE_SHEET_ID` và `GOOGLE_SHEET_RANGE` không còn dùng cho nút đồng bộ (hàm `fetch_rows` cũ vẫn đọc chúng cho `load_banquet`). Nút đồng bộ cũ ở trang Banquet và nút làm mới mail ở trang Lịch đã bỏ.

**Đồng bộ định kỳ (migration 0021):** mỗi nguồn có `sync_interval_minutes` (NULL = tắt; chọn 5, 15, 30, 60, 180, 360, 720, 1440, 10080 phút) và kết quả lần gần nhất (`last_sync_*`). `src/server/scheduler.rs` chạy một vòng lặp nền: lấy khóa tư vấn phiên `7_310_221` (nhiều bản server không chạy chồng), chạy lần lượt nguồn đến hạn (mỗi nguồn tối đa `RUN_TIMEOUT` = 180 giây) cũng như việc nền của Sửa chữa, rồi ngủ 15 giây đến 10 phút. Lượt tự động gặp thay đổi lớn (`confirm_reason`) thì dừng và ghi "Lượt tự động dừng: …" chứ không tự xác nhận. Khóa theo loại dữ liệu (`src/server/sync_lock.rs`, khóa xact `7_310_222` + số loại) chặn đồng bộ tay và tự động chạy chồng nhau. Server ngủ (gói miễn phí) thì lịch tạm dừng, chạy bù khi thức. Chốt an toàn Thiết bị (TASK-112/113): bỏ qua thiết bị đang ẩn, kiểm mã như form, chặn nguồn trỏ nhầm sheet, dưới 50 % dòng hợp lệ thì chặn, thay đổi lớn phải tick xác nhận, sheet đổi sau xem trước thì từ chối (`data_hash`).

**Cấu trúc mã**: `parse.rs` (thuần, không database, không mạng; dễ test), `db.rs` (đọc sheet, so với database, ghi), `mod.rs`.

**Nhãn mã**: người dùng xác nhận giá trị đang hiển thị (`model_code`) là mã tài sản do kế toán quyết định, nên giao diện (bảng, thẻ điện thoại, form, trang chi tiết) gắn nhãn "Mã tài sản". Tên cột trong database (`model_code`) và tiêu đề file xuất/nhập CSV ("MÃ THIẾT BỊ") giữ nguyên để không phá nhập/xuất. `device_code` (cột D của sheet) vẫn chưa hiển thị ở đâu; chưa rõ ý nghĩa nghiệp vụ của nó.

---

## 9b. Kế hoạch bảo trì tự động (không lưu, tính khi xem)

Kế hoạch năm và Lịch tháng **không còn là dữ liệu nhập tay**. `src/server/auto_plan.rs` tính từ hai nguồn: `equipment.frequency_months` (NULL = không áp dụng/chưa đặt, bị bỏ qua) và `maintenance_log_entries` (khớp `upper(equipment_code) = upper(equipment.code)`).

- `load_devices(pool, search, group, from, to)`: thiết bị đang quản lý có tần suất, kèm ngày bảo trì gần nhất của TOÀN BỘ lịch sử và các ngày nằm trong kỳ xem. `load_one` cho trang chi tiết.
- `due_dates(last, freq, from, to)`: `last + k × freq` (k ≥ 1), cộng thẳng từ `last` bằng `chrono::Months` nên không lệch ngày cuối tháng (31/01 + 2 tháng = 31/03).
- `compute_cells(device, ranges, today)`: mỗi khoảng (tháng, hoặc tuần cắt theo ranh giới tháng) thành `PlanCell::Done` (có ngày bảo trì trong khoảng, hiện ngày gần nhất, `tip` liệt kê hết), `PlanCell::Due { overdue }` (có kỳ đến hạn, chưa làm) hoặc `Empty`. Kỳ cũ hơn ngày gần nhất không được dựng lại.
- `stats`, `matches_status`, `devices_per_cell`: tổng hợp cho trang, Tổng quan và biểu đồ. Đơn vị "lượt" = ô (thiết bị × tháng hoặc tuần).
- Kiểu dữ liệu dùng chung nằm ở `src/api/plan.rs` (`PlanCell`, `PlanStats`, mã trạng thái lọc).
- Hàm server còn lại cho phần này: `list_annual_plan`, `list_monthly_grid`, `month_calendar`, `dashboard_data` (số thẻ, biểu đồ, Sắp đến hạn = kỳ kế tiếp rơi vào từ hôm nay đến 30 ngày tới; thiết bị đã quá hạn KHÔNG nằm ở đây; có `overdue` + `overdue_total` riêng = thiết bị có kỳ trong NĂM đang chọn đã đến hạn (trước hôm nay) mà kỳ đó chưa có thực hiện, tính bằng `auto_plan::overdue_dues`, cùng quy tắc với ô quá hạn của Kế hoạch năm; thẻ "Quá hạn" ở trang chủ), `get_equipment_detail` (khung Kế hoạch bảo trì); file xuất `export/annual`, `export/monthly`.
- Đã XÓA: `save_annual_plan`, `copy_annual_plan`, `preview_copy_plan`, `save_monthly_schedule`, `reconcile_month` và hai tính năng `maintenance.annual_edit`, `maintenance.monthly_edit`. `server/annual.rs`, `server/monthly.rs` bị xóa.
- Mọi dòng lịch sử có ngày đều được tính là "đã bảo trì" và là "ngày bảo trì gần nhất", kể cả ngày sau hôm nay (người dùng yêu cầu 12/12/2026: có ngày là tính). Thêm tay và nhập file CSV vẫn từ chối ngày sau hôm nay; dòng từ Google Sheet thì nhận như đã nhập.
- Tuần của Lịch tháng: `weeks_in_month(year, month)` (mọi tuần thứ Hai–Chủ nhật có ngày trong tháng) và `auto_plan::week_ranges(weeks, year, month)` cắt mỗi tuần theo ranh giới tháng, nên một ngày chỉ nằm ở tháng của nó. `weeks_of_month` (quy tắc ngày thứ Năm) không còn dùng cho kế hoạch.
- Test: 12 test đơn vị trong `auto_plan.rs` (có đúng ví dụ 01/01 + 6 tháng = 01/07) và `tests/auto_plan_pg.rs` (PostgreSQL thật: khớp ID hoa/thường, trùng ngày, thiết bị ẩn, không tần suất, lọc nhóm/tìm kiếm).

## 9c. Lịch sử bảo trì, nhập file dự phòng, thêm tay (migration 0014)

- `maintenance_log_entries` có thêm `origin` (`sheet` mặc định, `file`, `manual`) và `created_by`. Nhật ký nhập `import_logs.kind` có thêm `HISTORY` (giữ `ANNUAL`/`WEEKLY` để xem nhật ký cũ).
- `src/server/history.rs`: `list` (bộ lọc năm/tháng/nhóm/nguồn/tìm kiếm, phân trang, thống kê theo nguồn, "Kỳ kế tiếp" chỉ ở dòng gần nhất của thiết bị có tần suất), `add_entry`, `delete_entry` (chỉ `file`/`manual`), `import_file` (dùng `parse_maintenance` của đồng bộ sheet, nên cùng tên cột; xem trước = chạy thử rồi hoàn tác), `device_options`.
- Cả ba nguồn dùng chung `fingerprint` (ngày, ID, hình thức, nội dung + `#n`): cùng một lần bảo trì từ nhiều nguồn chỉ lưu một lần; nhập lại cùng file không nhân đôi.
- API: `src/api/history.rs` (`list_history`, `history_device_options`, `add_history_entry`, `delete_history_entry`), `src/api/import.rs` (`preview_import(file_name, text)`, `commit_import(file_name, text)`, `list_imports`, `TEMPLATE_CSV`). Xuất: bộ dữ liệu `history` (`/export/history`; tham số `status` mang nguồn dữ liệu).
- Ba thẻ Tổng quan: Đã hoàn thành = `year_plan.done`, Đang thực hiện = `year_plan.in_progress()` (đến kỳ chưa quá hạn), Trễ hạn = `year_plan.overdue`. Biểu đồ Tổng quan là cột theo tuần của tháng đang chọn (`DashboardData.week_plan`).
- Đã XÓA: `list_executions`, `list_assignees`, `save_execution`, `bulk_update_execution`, `src/server/execution.rs`, `src/api/execution.rs`, các component `execution_*`, nhập CSV Kế hoạch năm/Lịch tuần (`server/import/{annual,weekly,writer,service}.rs`) và `tests/import_real_files.rs`. Giữ lại `server/import/{csv_util,report,text}.rs` (dùng chung).
- Test: `tests/history_pg.rs` (PostgreSQL thật: thêm tay, trùng, ngày tương lai, ID lạ, nhập file + nhập lại, dấu vân tay chung với sheet, danh sách/lọc, xóa, nhật ký).

## Gói LỊCH TIỆC (đóng kín, 13/12/2026)

Toàn bộ Lịch tiệc nằm trong `src/event_visual/` và chỉ lộ ra ngoài qua 5 "cửa" khai báo ở `src/event_visual/mod.rs`:
`api` (hàm server `/api/events/...` + kiểu dữ liệu), `pages` (Lịch tháng, Lịch tuần, chi tiết, xem file BEO/layout, sân khấu), `ui` (thẻ trang chủ `UpcomingCard`/`MonthCard`, panel Cài đặt `MailScanPanel`/`MatchPanel`), `http` (`GET /events/{id}/pdf` và `/events/{id}/layout-pdf`), `sync` (đồng bộ Banquet, cho test). Các module còn lại (`app`, `party`, `home`, `settings`, `server`) là riêng tư.
- Đã chuyển vào gói: thẻ Lịch tiệc của trang chủ (trước ở `src/home/blocks.rs`) → `event_visual/home.rs`; panel Mail và Ghép (trước ở `src/components/settings_mail.rs`) → `event_visual/settings.rs`.
- Module khác dùng Lịch tiệc chỉ qua cửa: `use crate::event_visual::ui::{...}`, `crate::event_visual::pages::...`. Không với vào `event_visual::server`, `::party`, `::app`.
- Gói chỉ được bám vào các module ngoài trong danh sách trắng (`ALLOWED_OUTWARD` ở `tests/lich_tiec_isolation.rs`): đăng nhập, kết nối database, khung đồng bộ Google Sheet, `AppHeader`, `ChartCard`, `fmt_int`, và `server::databases` (từ nhánh `chuyen-du-lieu`: hỏi nhóm Tiệc đang ở database nào, chặn ghi khi đang chuyển).
- CSS: `public/event-visual.css` chỉ có bộ chọn bắt đầu bằng `.event-visual` (file nạp cho cả ứng dụng nên không được có quy tắc trần); `style/tailwind.css` không được nhắc `.event-visual` hay `.lt-`.
- `tests/lich_tiec_isolation.rs` canh cả bốn điều trên. Test hỏng nghĩa là ranh giới bị phá; muốn bám thêm một module ngoài thì thêm vào danh sách trắng và ghi lý do ở đây.
- 21/12/2026: danh sách trắng thêm `components::trinh_xem` (trình xem file dùng chung, mục 9m).
- Thêm/sửa Lịch tiệc: sửa trong gói; thêm hàm server mới phải xếp vào app `events` (`src/apps.rs`, `tests/app_isolation.rs`).
- Phụ thuộc mới `server::sync_lock` (TASK-148): đường Banquet lấy khoá đồng bộ dùng chung số 5 (một khoá cho mọi nguồn Banquet) ở cả xem trước, bấm tay và lượt tự động.
- Banquet nhiều nguồn (TASK-148, migration 0023 `banquet_events.source_id`): mỗi nguồn chỉ so/xóa/nạp lịch của mình + "dòng không rõ nguồn" (`source_id` NULL, nguồn đã xóa hoặc không còn là loại banquet). Nguồn khác đang tồn tại (kể cả đang tắt) không bị đụng. Tắt nguồn: giữ lịch. Xóa/đổi loại nguồn: lịch còn đó, bị thay ở lần đồng bộ Banquet kế tiếp (xem trước có cảnh báo). Không có khoá ngoại tới `sheet_sources` (cố ý).
- Đã xóa hai hàm chết `banquet::fetch_rows`, `banquet::week_view` (không còn ai gọi; đọc sheet đi qua nguồn Google Sheet trong Cài đặt).
- Cửa thứ sáu `khoi_dong` (21/12/2026, L025): bước sửa dữ liệu lúc khởi động `sua_ma_bo_phan_ccdc` (đổi mã bộ phận "KT" của 4 dòng tấm sân khấu / catwalk), gọi từ `src/main.rs` ngay sau bản cập nhật theo nhóm. `tests/lich_tiec_isolation.rs` có 6 cửa.

## Gói HỒ SƠ KỸ THUẬT (đóng kín, 13/12/2026, migration 0017)

App `hoso`: danh mục hồ sơ đọc từ Google Sheet (tab "DANH MỤC HỒ SƠ"), file lưu ở Google Drive, thêm/gia hạn file ngay trong app rồi ghi ngược vào Sheet.
Mã nằm hết trong `src/ho_so/`, lộ ra qua 4 cửa ở `src/ho_so/mod.rs`: `api` (hàm server `/api/hoso/...`), `pages` (`/ho-so`, `/ho-so/:key`), `ui` (panel Cài đặt → Nguồn dữ liệu → Hồ sơ kỹ thuật), `http` (`GET /ho-so/tep/{id}` xem/tải file, `POST /ho-so/them?meta=…` thêm/gia hạn, thân yêu cầu là chính file, tối đa 20 MB).
- Tính năng: xem bảng tính năng, mục Hồ sơ kỹ thuật (tách theo trang và form phụ, 23/12/2026). Vai trò tối thiểu của từng hàm do chính hàm kiểm (`server/auth.rs`).
- Thiết lập (ADMIN, Cài đặt → Nguồn dữ liệu): dán link/ID Sheet, tên tab, link/ID thư mục Drive gốc, ngưỡng "sắp hết hạn" (mặc định 60 ngày). Lưu trong bảng `ho_so_settings` (một dòng) — KHÔNG đưa ID thật vào code/test/git. Chia sẻ cả Sheet và thư mục gốc cho email Service Account (hiện ngay trong panel) với quyền Người chỉnh sửa; bật Google Drive API cho dự án chứa Service Account. Nút KIỂM TRA KẾT NỐI báo từng bước.
- Cấu trúc Drive: thư mục gốc → thư mục theo Loại hồ sơ → thư mục theo tên Danh mục (so tên không phân biệt hoa thường và dấu). File ở ô "File" của Sheet = HIỆN HÀNH, các file khác trong thư mục = BẢN CŨ.
- Ghi ngược Sheet: chỉ ghi các ô cần (Ngày bắt đầu, Ngày kết thúc, Đơn giá nếu nhập, File dạng chip Drive; dòng mới: STT, Danh mục, Loại, Mức độ, Tần suất, ngày, đơn giá, File, Ghi chú). **Không bao giờ ghi cột Tình trạng** (công thức mảng đầu cột của Sheet). Ghi nhật ký ở bảng `ho_so_log` (chỉ thêm, có trigger chặn sửa/xóa).
- `server/google.rs`: Sheets/Drive REST bằng Service Account (scope `spreadsheets` + `drive`); địa chỉ gốc đổi được bằng `GOOGLE_SHEETS_API_BASE`, `GOOGLE_DRIVE_API_BASE` (chỉ để thử với máy giả).
- CSS: `public/ho-so.css`, mọi bộ chọn bắt đầu bằng `.ho-so`.
- Test: `src/ho_so/**` (logic thuần, parse Sheet, luồng gia hạn/thêm mới trên máy Google giả `server/fake.rs`), `tests/ho_so_isolation.rs` (ranh giới + CSS; danh sách trắng có thêm `components::trinh_xem`, `server::doc_bang` cho trình xem file mục 9m, và `server::databases` từ nhánh `chuyen-du-lieu` để tải file lên hỏi nhóm Hồ sơ ở database nào và bị chặn khi đang chuyển), `tests/app_isolation.rs`, `tests/app_hub_pg.rs`. Chụp màn hình thử: `cargo test --features ssr --lib serve_fake_google_for_screenshots -- --ignored` (cần `FAKE_PORT`, `FAKE_PDF`).
- **Hướng dẫn vận hành** (`src/ho_so/huong_dan/`, 22/12/2026): trang `/ho-so/huong-dan` (+ `/ho-so/huong-dan/xem/:id` xem file bằng trình xem chung). Nguồn: tab "HUONG DAN VAN HANH" trong cùng file Sheet của Hồ sơ (cột đọc theo tên: Tên hướng dẫn · Nhóm · Mã thiết bị · Phiên bản · Ngày cập nhật · File · Ghi chú; chưa có tab thì báo) và thư mục Drive "Huong dan van hanh" trong thư mục gốc (tạo khi lưu file đầu tiên). Nhóm lọc = `equipment_groups`, tên thiết bị = `equipment`, đọc ở database của nhóm dữ liệu `thiet_bi` (`routing::pool_or(lookup::THIET_BI, …)`). Hàm server `hoso_hd_list`, `hoso_hd_file` (`hoso.view`), `hoso_hd_options` (`hoso.add`); `POST /ho-so/huong-dan/them?meta=…` (thân = file, 20 MB, `hoso.add`). Test: `huong_dan::{logic,server}::tests` (Google giả có thêm tab riêng `tabs` và `strict_tabs`), `security_audit::ho_so_guide_functions_check_login_role_and_feature`.
- **Chưa kiểm chứng với Google thật** (chỉ máy giả): chip file trong Sheet hiển thị y hệt chip nhập tay; scope `drive` có thể rộng hơn mức cần; API ghi có bỏ qua danh sách chọn của Sheet không; PDF trong khung trên Chrome thật; giới hạn tải 20 MB trên Render.

## Sân khấu lệch, layout, số tấm, BIỂU NGỮ (14/12/2026, migration 0016)

Quy tắc đã chốt với người dùng (không tự đổi):
- **Quét mail** (`server/mail.rs`): tiêu đề mail vẫn phải chứa `[beo.np.vvk]`. File PDF tên chứa "layout" (không phân biệt hoa/thường, bỏ khoảng trắng) là LAYOUT, xét trước; PDF phiếu BEO là tên chứa "beo" HOẶC theo quy tắc cũ (WP.VVK / W.VVK); file khác bỏ qua. Layout luôn nằm cùng mail với BEO. Layout CHỈ được lưu khi phiếu LỆCH: mail có đúng 1 phiếu lệch thì gắn layout (nhiều file layout thì lấy file đầu và báo); mail có nhiều phiếu lệch thì không gắn, báo "không rõ layout của phiếu nào". Phiếu cũ muốn có cờ lệch/layout phải "Quét lại từ ngày".
- **Đọc phiếu** (`crates/beo-parser`): dòng `Layout A B` ở mục SẮP XẾP, ngăn cách bằng dấu cách, `-` hoặc `_`; số chữ số mỗi vế = số dãy bàn. Hai vế bằng nhau = chuẩn (6665 5665); khác nhau = lệch (6665 56655; 4766_667). Vế trái nhiều dãy hơn = lệch PHẢI (mới kiểm chứng trên 1 mẫu); lệch trái là quy tắc đối xứng, **chưa có mẫu thật**. Mục "BIỂU NGỮ & PHÔNG MÀN" (phải đủ nhãn này) lưu nguyên văn ở `events.banner`, hiện dưới cùng KỸ THUẬT.
- **Đọc bản vẽ layout** (`beo-parser/src/drawing.rs`, bản vẽ vector): lấy nhãn "A m x B m" trong khối chữ nhật để suy tỉ lệ, khối lớn nhất = sân khấu, khối thứ hai = catwalk; khoảng cách cạnh sân khấu → tường là đoạn ngang bắt đầu ở cạnh sân khấu, có nhãn "N m" khớp độ dài/tỉ lệ. Không đọc được thì vẫn lưu file để xem, mô phỏng dùng số đo BEO, không có số "tới tường".
- **Hiển thị khi lệch**: phiếu chi tiết có dòng đỏ "Sân khấu lệch, xem kỹ layout sân khấu."; Lịch tuần/tháng có dòng đỏ dưới tên sảnh "Sân khấu lệch, kiểm tra kỹ beo và layout." (Lịch tháng chỉ với tiệc đã ghép được BEO); có layout mà số đo khác BEO thì thêm khung đỏ liệt kê cả hai số; trang mô phỏng có băng đỏ "SÂN KHẤU LỆCH PHẢI/TRÁI · Layout …", vẽ đúng tỉ lệ với đoạn đo tới tường. Số đo dùng: của layout nếu lệch và có layout, ngược lại của mục KỸ THUẬT.
- **Số tấm** (`beo_parser::tiles`): module 1,2×2,4 và 1,2×1,2; số ô = (rộng/1,2)×(dài/1,2); tấm lớn = ô/2 (làm tròn xuống), tấm nhỏ = ô mod 2 (6×3,6 → 7 + 1). Kích thước không chia hết 1,2 m (sai số 2 cm): KHÔNG làm tròn, hiện "không chia hết cho 1,2 m, chưa tính được số tấm" và không cộng vào tổng. Hiện: dòng xanh dưới dòng sân khấu/catwalk ở phiếu chi tiết; hai dòng tổng ngày ở Lịch tuần, mỗi dòng kèm phần của buổi sáng/chiều trong ngoặc ("Tổng sân khấu: 1,2×2,4 = 9 tấm (sáng 4 tấm · chiều 5 tấm)"); một dòng dưới mỗi thẻ tiệc; chú thích ở trang mô phỏng. **Mọi chỗ: phần bằng 0 không ghi** (không còn "1,2×1,2 = 0 tấm"), buổi bằng 0 bỏ khỏi ngoặc, hạng mục không có sân khấu/catwalk thì không ghi gì (cập nhật 14/12/2026). Lịch tháng không có dòng số tấm.
- **Xem file trong app**: `/events/:id/xem-beo` và `/events/:id/xem-layout` (menu + thanh quay lại luôn hiện), `/events/{id}/layout-pdf` mới; `/events/{id}/pdf` giữ nguyên. `src/server/security.rs` chỉ nới `X-Frame-Options: SAMEORIGIN` và `frame-ancestors/object-src 'self'` cho đúng hai đường PDF này để nhúng khung cùng origin (hàm `is_embeddable_pdf_path`, có test).
- Mã nằm hết trong gói LỊCH TIỆC; hàm thuần: `stage_text.rs` (chữ hiển thị), `server/stage_info.rs` (tính lệch/số đo/số tấm). Không có hàm server mới nên `apps.rs` chỉ thêm ba luật đường dẫn.
- **Dữ liệu khách thật không được đưa vào mã/test/git** (repo công khai): test dùng PDF tổng hợp `crates/beo-parser/tests/fixtures/layout-{right,left}.pdf` (sinh bằng `make_fixtures.py`).

## Gói SỬA CHỮA (đóng kín, migration 0020 và 0022)

App `suachua`: yêu cầu sửa thiết bị và cơ sở vật chất (cửa, bàn…), từ lúc báo đến lúc có kết quả. Mã nằm hết trong `src/sua_chua/`, lộ ra qua 5 cửa ở `src/sua_chua/mod.rs`: `api` (hàm server `/api/suachua/...`), `pages` (`/sua-chua`), `ui` (panel Cài đặt → Nguồn dữ liệu → Sửa chữa), `http` (`POST /sua-chua/anh` gửi ảnh, tối đa 10 MB; `GET /sua-chua/anh/{id}` xem ảnh; `GET /sua-chua/xuat` tải Excel / CSV), `sync` (việc nền do `scheduler.rs` gọi). `tests/sua_chua_isolation.rs` canh ranh giới như các gói khác.
- Tính năng: `suachua.view`, `suachua.report` và `suachua.export` (VIEWER), `suachua.detail`, 7 khóa `suachua.result_*` (VIEWER), `suachua.claim` (EDITOR), `suachua.approve` và `suachua.settings` (ADMIN). Người theo dõi chỉ thấy yêu cầu của mình và của bộ phận mình; kỹ thuật thấy tất cả (`src/sua_chua/server/auth.rs`).
- Luồng (22/12/2026, `sua-chua.md` mục 4): báo (không còn ô Khu vực) → nhận sửa (một người, không còn bước xác nhận) → kết quả: hoạt động bình thường (Cách xử lý \*), đang theo dõi (thời hạn; chỉ kỹ thuật thấy; hết hạn việc nền tự chuyển Hoàn thành), thiếu vật tư, chờ nhà thầu phản hồi, cần bổ sung thông tin (phiếu về Chờ xử lý, người báo gửi "Bổ sung thông tin"), không nhận phiếu này (về Chờ xử lý), đề xuất hủy (ADMIN duyệt, thiết bị chuyển Ngưng sử dụng). Thao tác nằm ở nút chính trên thẻ phiếu; Chi tiết chỉ có nút Đóng. Mỗi thiết bị chỉ có một yêu cầu đang xử lý. Cột KẾT QUẢ của Sheet giữ chữ cũ (`result_label`). Cập nhật cấu trúc: `migrations_nhom/phieu_yeu_cau/0003`, `0004`.
- Bộ phận kỹ thuật chọn ở Cài đặt ứng dụng (`migrations/0036`); quyền xem / cập nhật tính một chỗ ở `Actor` (`server/repo.rs`). Người quản trị kỹ thuật tự sửa hoặc giao cho Người theo dõi kỹ thuật, kết quả của người được giao phải Duyệt / Trả lại (`PENDING_APPROVAL`). Lỗi mới khi đang theo dõi mở lại phiếu cũ. Hạng mục có `source`, `exact_name`. Cấu trúc: `phieu_yeu_cau/0005`, `0006`. Không thêm cột Sheet. Gói được dùng thêm `crate::apps::SUACHUA_NAME` (tên ứng dụng khai một chỗ). Mức quyền `worker` = người đang giữ phiếu. Chi tiết và điểm tự chọn: `docs/giao-dien/sua-chua.md` mục 4.
- Dữ liệu: bảng `facility_repairs`, `facility_repair_events/parts/photos/settings`, `repair_categories`, `repair_areas`. Mỗi yêu cầu luôn lưu trong database và được ghi ra Google Sheet riêng theo mẫu tiêu đề (cột nhận theo tên, thiếu thì thêm ở cuối; `sheet_map.rs`); ảnh lưu ở thư mục Drive riêng. Cần quyền Người chỉnh sửa cho cả Sheet và thư mục.
- Khác với `maintenance.repairs` (trang `/maintenance/repairs`, chỉ xem lịch sử đồng bộ từ nguồn "Sửa chữa" của `sheet_sources`).

## Gói NĂNG LƯỢNG (đóng kín, 23/12/2026, migration 0039 và `migrations_nhom/so_lieu_nang_luong`)

App `nangluong`: số điện, nước theo ngày, đọc từ 4 Google Sheet (Điện, Nước thủy cục, Điện W Cafe, Nước thải). App không ghi lên Sheet. Mã nằm trong `src/nang_luong/`, lộ ra qua các cửa ở `mod.rs`: `api` (`/api/nangluong/...`), `cot`, `pages`, `ui`, `http` (`GET /nang-luong/xuat`), `sync`. `tests/nang_luong_isolation.rs` canh ranh giới.
- **Đổi, thêm cột:** chỉ sửa `src/nang_luong/cot.rs` (đọc Sheet, bảng, thẻ điện thoại, file xuất, hướng dẫn đều lấy từ đó). Số lưu thành mảng theo thứ tự khai: chỉ thêm vào cuối, không đổi thứ tự.
- Bảng `nang_luong_ngay` (nhóm dữ liệu `so_lieu_nang_luong`, chuyển được sang database khác); nguồn là `sheet_sources` với `kind` bắt đầu bằng `energy_`; khóa đồng bộ số 6.
- Đọc ô bằng `sheets::fetch_cells` (số thật, không phải chữ đã định dạng); `server/doc_sheet.rs` đổi thành ngày số liệu, `server/dong_bo.rs` ghi, `logic.rs` tính ô số, so sánh, biểu đồ.
- Chờ bổ sung: Điều kiện kiểm tra, Chỉ số điện tòa nhà (`docs/giao-dien/nang-luong.md`).

## Bộ phận và ngoại lệ theo người (migration 0018, 0019)

- `departments`: mỗi người thuộc tối đa một bộ phận (có thể trống); mỗi bộ phận có thể có nhiều trưởng. Trang `/my-department` cho trưởng bộ phận xem/thêm/gỡ thành viên (không đổi được vai trò, không tạo tài khoản). Tab Bộ phận ở Cài đặt (ADMIN).
- `feature_settings.allowed_departments` (NULL = mọi bộ phận) giới hạn tính năng theo bộ phận; `feature_user_overrides` lưu ngoại lệ "luôn hiện"/"luôn ẩn" theo người, lý do bắt buộc (tối đa 200 ký tự). Thứ tự xét: mục 1. Màn "Xem thử như…" (`src/server/feature_scope.rs`, `src/components/settings_scope.rs`) chỉ liệt kê, không đăng nhập thay.

## 9d. Hiệu năng: giảm số vòng đi-về tới database

Database (Neon) ở xa server nên MỖI truy vấn nối tiếp cộng thêm độ trễ mạng; truy vấn trên bảng ~1.500 thiết bị / 18.000 dòng lịch sử chỉ mất vài chục mili giây, còn lại là chờ mạng. Quy tắc khi viết thêm trang/hàm server:
- **Tra phiên đăng nhập một lần mỗi yêu cầu.** `require_login` (và `apps::guard` cho đường `/api/`) đặt `session::RequestUser` vào `request.extensions`; `api::auth::request_user()` dùng lại, chỉ khi chưa có mới tra database theo cookie. `require_user`/`current_user` (cả của Event Visual) đều đi qua `request_user`. Giá trị chỉ sống trong một yêu cầu, không có bộ nhớ đệm giữa các yêu cầu, nên đăng xuất/khóa tài khoản có hiệu lực ngay như trước.
- **Bộ nhớ đệm phiên 10 giây** (`session.rs`: `cached`/`remember`/`clear_cache`): chỉ lưu phiên hợp lệ. `clear_cache()` được gọi sau khi đăng xuất, dọn phiên hết hạn, đổi quyền/tên (`admin::update`), khóa/mở khóa, đặt lại mật khẩu, đổi mật khẩu, nên các thao tác này có hiệu lực ngay trên server; chỉ khi sửa THẲNG trong database mới phải chờ tối đa 10 giây. Đã thử: admin khóa tài khoản thì lượt truy cập kế tiếp của tài khoản đó bị chặn ngay.
- **Đo thời gian** (`server/timing.rs`): mọi phản hồi có tiêu đề `Server-Timing: app;dur=<ms>` (DevTools → Network → Timing), yêu cầu xử lý quá 1 giây ghi log "Yêu cầu chậm: ..." (Render → Logs). Dùng để tách chậm do server (database) hay do mạng/tải file giao diện.
- **"Hôm nay" không hỏi database:** `auto_plan::today_vn()` (UTC+7). Trong SQL vẫn dùng `(now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date`.
- **Truy vấn độc lập thì chạy đồng thời** bằng `tokio::try_join!` (pool tối đa 10 kết nối, trước 23/12/2026 là 5): `load_devices`, `dashboard_data`, `equipment_filter_options`, `server/history.rs::list` (thống kê ‖ trang dòng; "dòng gần nhất của thiết bị" tính ngay trong truy vấn dòng).
- **Pool** (`server/db.rs`): không ping mỗi lần lấy kết nối nữa; chỉ ping khi kết nối đã rỗi từ `PING_IF_IDLE_SECS` (15 giây) trở lên. Kết nối rỗi quá `idle_timeout` (240 giây) vẫn bị đóng trước ngưỡng ~5 phút của Neon.
- Đo thử bằng database giả lập độ trễ (RTT 50 ms) trên 1.500 thiết bị + 18.000 dòng lịch sử, thời gian dựng trang phía server (SSR): Tổng quan `/` 1,48 → 0,45 s; `/dashboard` 1,19 → 0,35 s; Kế hoạch năm 0,72 → 0,29 s; Lịch tháng 0,97 → 0,29 s; Lịch sử 1,20 → 0,20 s; Thiết bị 0,59 → 0,27 s. Đây là số đo trên máy thử với độ trễ MÔ PHỎNG, không phải số đo trên Render + Neon thật.

## 9e. Tính năng bị tắt thì ẩn; trang chủ theo quyền

- `my_features()` (`api/apps.rs`, mọi tài khoản đăng nhập) trả khóa các tính năng tài khoản được dùng, tính bằng `server::apps::allowed_feature_keys` (app bật + đúng vai trò VÀ tính năng bật + đúng vai trò; ADMIN luôn thấy tất cả). Chỉ đọc bộ nhớ đệm cài đặt nên không tốn truy vấn. Client giữ trong `state::FeaturesContext`; `feature_visible`, `app_has_feature`, `nav_item_visible` quyết định hiện/ẩn. Đang tải hoặc lỗi thì coi là hiện (quyền thật vẫn do server chặn từng hàm và từng trang).
- Đã ẩn theo tính năng: mục menu con của BẢO TRÌ (`nav_item_visible`; Nhập / Xuất hiện khi còn `export` hoặc `import`), mục chính của app khi app hết tính năng nào dùng được (BẢO TRÌ trỏ vào mục con đầu tiên còn dùng được), nút Thêm lần bảo trì (`history_add`) và cột Xóa (`history_delete`), nút Thêm thiết bị (`equipment_add`), Sửa (`equipment_update`), Ẩn (`equipment_hide`), nút tải CSV/Excel (`export`), phần nhập file (`import`, và chỉ quản trị viên). Không còn khung giải thích "Chỉ quản trị viên được nhập dữ liệu" hay dải vàng "Ứng dụng đang tắt".
- Trang chủ `/` (`src/home/blocks.rs`): khối theo tính năng (đã bỏ hàng lối tắt theo yêu cầu 12/12/2026): 6 thẻ chi tiết (`DetailCards`: tổng thiết bị; cần bảo trì trong năm; cần bảo trì trong tháng; công việc đã hoàn thành / chưa hoàn thành / quá hạn kèm nhóm, dữ liệu `DashboardData.month_groups`), biểu đồ tuần, sắp đến hạn (5 dòng), quá hạn, theo nhóm = `maintenance.overview`; lịch tiệc 7 ngày (`upcoming_banquet`) = `events.week`; lịch tiệc THÁNG (`MonthCard`, `load_banquet_month`) = `events.week`; hoạt động gần đây (`home_recent_activity`) = mọi tài khoản đăng nhập. Khối của tính năng bị tắt không được dựng và không gọi dữ liệu. 6 ô "SẮP CÓ" cũ đã bỏ. Trang `/dashboard` giữ nguyên.
- Test: `server::apps::tests::viewer_features_follow_switches_and_roles`, `tests/security_audit.rs` thêm `my_features`, `home_recent_activity`; `tests/app_isolation.rs` thêm `upcoming_banquet`.

## 9f. Admin gốc: tab Cài đặt chỉ một người thấy (người dùng duyệt 19/12/2026)

- **Admin gốc** = tài khoản vai trò Admin có tên đăng nhập trùng biến `ADMIN_USERNAME` (không phân biệt hoa thường). Biến trống hoặc không có thì không ai là admin gốc, tab Cài đặt khóa với tất cả.
- Chỉ admin gốc thấy nút **Cài đặt** (Quản trị › Nguồn dữ liệu) và tab Cài đặt A–E. Admin khác mở thẳng `?o=cai-dat` chỉ thấy "Chỉ admin gốc xem được mục này."
- Admin khác vẫn thấy chấm màu trên nút ứng dụng và dòng "Khóa của ứng dụng bị lỗi" ở nguồn Sheet; các link sang tab Cài đặt đổi thành chữ "báo admin gốc sửa ở tab Cài đặt".
- Máy chủ tự chặn: `require_root_admin()` (`src/api/auth.rs`) ở mọi thao tác của tab (khóa Google trừ 2 danh sách chỉ đọc, database, mail). Danh sách hàm: `ROOT` trong `tests/security_audit.rs`.
- Code giao diện: `src/components/settings/nguon_du_lieu/admin_goc.rs` (`RootAdmin`, `LinkCaiDat`, `ChanAdminGoc`).

**Đổi admin gốc** (tài khoản mới phải có sẵn và có vai trò Admin):

- Trên Render: vào `dashboard.render.com` → bấm vào dịch vụ → menu trái **Environment** → dòng `ADMIN_USERNAME` → bấm **Edit** → gõ tên đăng nhập mới → **Save Changes**. [Chưa xác minh] Render thường tự deploy lại sau khi lưu; nếu không, bấm **Manual Deploy** → **Deploy latest commit**.
- Chạy trên máy: mở file `.env` trong thư mục `E:\technical-dev`, sửa dòng `ADMIN_USERNAME=...`, lưu, rồi tắt app và chạy lại.

## 9g. Nhóm dữ liệu (tab Cài đặt mục D, người dùng duyệt 19/12/2026)

- Màn hình hiện **tên nhóm** (đổi được bằng ✎). Code dùng **mã nhóm** cố định và **tên bảng** tiếng Anh. Ba cách nối màn hình với code: dòng chữ nhỏ dưới tên nhóm là tên bảng; hộp ✎ hiện mã nhóm; bảng tra dưới đây.
- Danh sách nhóm và bảng chỉ có một chỗ: `GROUPS` trong `src/api/databases.rs`. Test `every_table_has_a_group` (`src/server/databases/groups.rs`) báo lỗi nếu migration thêm bảng mới mà chưa xếp vào nhóm nào.
- Tên đã đổi lưu ở bảng `data_groups` (migration `0032_data_groups.sql`); bấm "Về tên gốc" thì xóa dòng đó. Mỗi lần đổi ghi vào Nhật ký thay đổi (loại "Cài đặt").
- Đợt 2 hiện và đổi tên. Đợt 3–4 (nhánh `chuyen-du-lieu`, chờ người dùng duyệt): nhóm đọc/ghi ở database được chọn và nút "Chuyển dữ liệu", xem mục 9h.

| Mã nhóm | Tên gốc | Ứng dụng | Bảng | Thư mục code chính |
|---|---|---|---|---|
| `thiet_bi` | Danh sách thiết bị | Bảo trì | equipment, equipment_groups | `src/server/equipment.rs`, `src/api/equipment.rs`, `src/pages/bao_tri/thiet_bi/` |
| `lich_su_bao_tri` | Lịch sử bảo trì | Bảo trì | maintenance_log_entries, maintenance_executions, maintenance_plans, plan_months, maintenance_schedules | `src/server/history.rs`, `src/server/plan_page.rs`, `src/server/auto_plan.rs`, `src/pages/bao_tri/lich_su/` |
| `lich_su_sua_chua` | Lịch sử sửa chữa | Bảo trì | repair_log_entries | `src/server/repair_history.rs`, `src/api/repair_history.rs`, `src/pages/bao_tri/lich_su_sua_chua/` |
| `phieu_yeu_cau` | Phiếu yêu cầu | MAINTENANCE REQUIRED | facility_repairs, facility_repair_parts, facility_repair_photos, facility_repair_events, repair_areas, repair_categories | `src/sua_chua/` |
| `tiec` | Tiệc | Lịch tiệc | events, event_layouts, banquet_events, banquet_event_links, processed_mails | `src/event_visual/` |
| `ho_so` | Hồ sơ | Hồ sơ | ho_so_log | `src/ho_so/` |
| `huong_dan_van_hanh` | Hướng dẫn vận hành | Hồ sơ | (chưa có bảng) | (chưa có code) |
| `so_lieu_nang_luong` | Số liệu năng lượng | Năng Lượng | nang_luong_ngay | `src/nang_luong/` |
| `bang_dung_chung` | Bảng dùng chung | Dữ liệu chung | dlc_muc | `src/server/du_lieu_chung/`, `src/api/du_lieu_chung.rs`, `src/components/settings/nguon_du_lieu/o_du_lieu_chung/` |
| `he_thong` | Tài khoản, nhật ký, khóa (không đổi tên, luôn ở database chính) | Hệ thống | users, sessions, login_attempts, departments, feature_settings, feature_user_overrides, app_settings, google_keys, app_google_keys, server_settings, data_databases, data_groups, maintenance_history, import_logs, export_logs, sheet_sources, sheet_source_issues, facility_repair_settings, ho_so_settings, _sqlx_migrations | `src/server/auth/`, `src/server/google_keys.rs`, `src/server/databases/`, `src/api/settings.rs` |

"Thư mục code chính" là nơi đọc/ghi bảng nhiều nhất, không phải mọi file có nhắc tên bảng (tìm đủ: `grep -rnw "tên_bảng" src`).

## 9h. Chuyển dữ liệu của nhóm sang database khác (mục D đợt 3–4, nhánh `chuyen-du-lieu`, chờ người dùng duyệt)

**Nhóm nào chuyển được (phân tích khóa ngoại trong migration và câu SQL trong code, 19/12/2026):** một nhóm chỉ chuyển được khi không bảng nào của nó có khóa ngoại, JOIN hay nằm chung một câu SQL với bảng của nhóm khác; nếu không, khi hai nhóm ở hai database thì câu lệnh đó hỏng. Lý do chặn nằm ở `move_block` (`src/api/databases.rs`) và hiện dưới nút mờ.

| Mã nhóm | Chuyển được? | Lý do |
|---|---|---|
| `tiec` | Được | Không khóa ngoại sang nhóm khác. Đồng bộ Banquet trước đây hỏi `sheet_sources` trong cùng câu lệnh và ghi `maintenance_history` cùng transaction: đã tách (đọc danh sách nguồn ở database chính trước; nhật ký ghi ở database chính, cùng transaction khi nhóm ở database chính, ngay sau khi lưu lịch khi nhóm ở database khác). Cài đặt mail (`server_settings`) đọc ở database chính. |
| `ho_so` | Được | `ho_so_log` chỉ được ghi ở `src/ho_so/server/http.rs`; `user_id` không có khóa ngoại. `ho_so_settings` thuộc Hệ thống, ở database chính. |
| `thiet_bi` | Không | `maintenance_executions`, `maintenance_plans`, `maintenance_schedules`, `facility_repairs` có khóa ngoại tới `equipment`; `api/equipment.rs`, `sheet_sync/db.rs`, `history.rs`, `auto_plan.rs`, `repair_history.rs`, `sua_chua/server/` đọc chung câu lệnh. |
| `lich_su_bao_tri` | Không | Khóa ngoại tới `equipment`, `users`, `sheet_sources`; `plan_page.rs`, `period.rs` đọc chung câu lệnh với `repair_log_entries`. |
| `lich_su_sua_chua` | Không | `repair_history.rs` (UNION với phiếu yêu cầu, thiết bị), `plan_page.rs`, `period.rs` đọc chung câu lệnh. |
| `phieu_yeu_cau` | Không | Khóa ngoại tới `equipment`, `users`, `departments`. |
| `so_lieu_nang_luong` | Được | `nang_luong_ngay` không có khóa ngoại; nguồn, nhật ký đọc và ghi riêng ở database chính (23/12/2026). |
| `huong_dan_van_hanh`, `bang_dung_chung` | Không | Chưa có bảng. |
| `he_thong` | Không bao giờ | Luôn ở database chính. |

**Cách chạy (code):**
- `data_group_locations` (migration `0033_data_transfers.sql`): nhóm ở database nào (không có dòng = database chính), bản cũ còn giữ ở đâu. `data_transfers`: mỗi lần bấm Bắt đầu chuyển / Thử lại một dòng (tiến độ, số dòng, số dòng thiếu từng lần, mã tra cứu). Database đang giữ nhóm hoặc bản cũ không xóa được ở mục C.
- `src/server/databases/routing.rs`: `pool(mã nhóm)` để đọc; `writer(mã nhóm)` phải lấy trước khi ghi và giữ đến khi ghi xong. Trong lúc chuyển, `writer` từ chối ngay ("Đang chuyển dữ liệu của nhóm này…, tạm thời chỉ xem"), nên máy chủ chặn ghi thật, không chỉ ẩn nút. Lúc khởi động `routing::load` đọc nhóm nào ở đâu; nếu không đọc được địa chỉ database của nhóm đã chuyển thì app dừng (chạy tiếp sẽ ghi nhầm vào database chính). Chỉ đúng khi app chạy **một** tiến trình (Render hiện như vậy).
- `src/server/databases/transfer.rs`: chạy ở máy chủ (tokio), không cần trình duyệt mở. Khóa SHARE các bảng nguồn trong một transaction REPEATABLE READ → database đích: database phụ phải **chưa có** bảng nào của nhóm (app không bao giờ xóa bảng có sẵn), app tạo bảng theo đúng cấu trúc hiện tại ở nguồn (cột, mặc định, khóa, CHECK, khóa ngoại trong nhóm, index, trigger và hàm của trigger); database chính phải có bảng (do migration) và trống → chép bằng COPY, **giữ nguyên ID** từng dòng, sequence chạy tiếp sau ID lớn nhất → đếm dòng hai bên; lệch thì TRUNCATE bản chép và chép lại, tối đa 3 lần → đủ thì đổi nhóm sang database mới, bản cũ giữ lại.
- Lỗi: xóa bản chép dở (database phụ: DROP các bảng vừa tạo; database chính: TRUNCATE), nhóm vẫn ở database cũ, mã tra cứu `E-YYYYMMDD-HHMM-XXXX` (giờ Việt Nam lúc lỗi + 4 ký tự đầu ID trong `data_transfers`). Máy chủ khởi động lại khi còn việc đang chạy: `transfer::recover` đổi thành lỗi, xóa bản chép dở, ghi nhật ký.
- "Đã kiểm tra, xóa bản cũ": phải tích ô xác nhận; bản cũ ở database chính bị TRUNCATE (giữ bảng trống vì migration còn cần), ở database phụ bị DROP. Không lấy lại được.
- Nhật ký thay đổi (loại Cài đặt, `data_group`): bắt đầu chuyển (UPDATE), chuyển xong (UPDATE), lỗi (UPDATE, có mã tra cứu), xóa bản cũ (DELETE). Không ghi địa chỉ database.
- Thử lỗi khi chạy bản debug: biến `CHUYEN_DU_LIEU_GIA_LAP=thieu` (mỗi lần đếm thấy thiếu 9 dòng) và/hoặc `cham` (chờ 1,5 giây mỗi bảng). Bản release (Render) bỏ qua biến này.
- Test: `src/server/databases/transfer_tests.rs` cần thêm `TEST_TARGET_DATABASE_URL` (database thử thứ hai, bị xóa sạch schema `public`).

## 9i. Cập nhật cấu trúc theo nhóm dữ liệu: `migrations_nhom/` (mục D khung 1, nhánh `chuyen-du-lieu`, chờ người dùng duyệt)

**Quy định:** bảng của nhóm **Tiệc** (`tiec`) và **Hồ sơ** (`ho_so`) **chỉ sửa qua `migrations_nhom/<mã nhóm>/`**, không viết vào `migrations/`. Từ bản 0034, `migrations/` chỉ dùng cho phần điều khiển (database chính). Test `control_migrations_leave_group_tables_alone` báo lỗi nếu migration số ≥ 34 trong `migrations/` nhắc tới bảng của nhóm có thư mục trong `migrations_nhom/`.

- File: `migrations_nhom/<mã nhóm>/NNNN_ten.sql` (4 chữ số, gạch dưới, chữ thường không dấu), số liên tục từ 0001. Không sửa file đã chạy (app so checksum sha256); muốn đổi thì viết file số mới. `.gitattributes` giữ LF cho các file này.
- `0001_cau_truc_ban_dau.sql` của mỗi nhóm chỉ là chú thích: cấu trúc hiện có là bản số 1. App chỉ ghi nhận bản số 1 khi database đang giữ nhóm có đủ bảng của nhóm; thiếu bảng là lỗi.
- File được gói vào file chạy lúc biên dịch (`build.rs` → danh sách `FILES`), Render không cần thư mục này lúc chạy.
- Mỗi database ghi các bản đã chạy vào `_nhom_migrations` (nhom, version, ten, checksum, chay_luc; khóa chính nhom + version). Database chính: tạo bằng `migrations/0034_nhom_migrations.sql` (bảng thuộc nhóm `he_thong`). Database phụ: app tạo khi cần (`TABLE_SQL`, cùng câu lệnh với 0034).
- Khởi động (`src/main.rs`, sau `routing::load`): `group_migrations::run_all` chạy các bản chưa chạy **trên database đang giữ nhóm** (chính hoặc phụ), mỗi bản một transaction cùng dòng ghi vào `_nhom_migrations`. Bản cũ (database cũ còn giữ sau khi chuyển) không được cập nhật.
- Lỗi (SQL, lệch checksum, thiếu bảng, không kết nối được): app vẫn chạy, **nhóm đó chỉ xem** (`routing::writer` từ chối, câu báo có mã tra cứu `U-YYYYMMDD-HHMM-XXXX`), không chuyển dữ liệu được; mục D hiện dòng "✖ Chưa cập nhật được cấu trúc dữ liệu, nhóm đang chỉ xem · Mã tra cứu …" kèm nguyên nhân. Log máy chủ có dòng `cập nhật nhóm dữ liệu <mã> (database chính|phụ) lỗi, mã tra cứu …` (không ghi địa chỉ database). Sửa lỗi rồi khởi động lại máy chủ.
- Database đã chạy bản mới hơn code (code cũ chạy trên database dùng chung): chỉ ghi cảnh báo, nhóm vẫn ghi được (giống `migrations/`).
- Chuyển dữ liệu: lúc tạo bảng ở đích, app chép luôn các dòng `_nhom_migrations` của nhóm từ nguồn sang đích (cùng transaction). Xóa bản chép dở / bản cũ: xóa bảng **và** các dòng `_nhom_migrations` của nhóm ở database đó.
- Thay đổi so với 9h (người dùng chọn #5b): xóa bản cũ (và bản chép dở) trên database chính nay **DROP cả bảng**, không TRUNCATE. Đích là database chính: bảng của nhóm có sẵn thì phải trống, app xóa rồi tạo lại theo cấu trúc nguồn; không có thì tạo mới. Đích là database phụ: có sẵn bảng thì từ chối (như cũ). Sau khi xóa bảng ở database chính, mục D vẫn đọc dung lượng (bảng không có tính 0).
- Code: `src/server/databases/group_migrations.rs` (+ `group_migrations_tests.rs`), `routing.rs` (`block`, `blocked`), `transfer.rs` (`prepare_target`, `remove_copy`), giao diện `cai_dat/nhom_du_lieu/mod.rs` (`update_error_line`), trường `update_error` của `DataGroupItem`.
- Test thuần: tên file, file đóng gói đúng mẫu, 0034 khớp `TABLE_SQL`, mã tra cứu, `control_migrations_leave_group_tables_alone`. Test database (cần `TEST_DATABASE_URL` và `TEST_TARGET_DATABASE_URL`): ghi nhận bản 1; bản cập nhật giả chạy ở database phụ khi nhóm ở đó; lỗi → nhóm chỉ xem; chuyển dữ liệu chép bản ghi cập nhật; xóa bản cũ trên database chính xóa cả bảng; chuyển về lại database chính sau khi đã xóa bảng.

## 9j. CHECKS-CC-DC: kiểm công cụ – dụng cụ cho tiệc (nhánh `checks-cc-dc`, chờ người dùng duyệt)

Giao diện chốt ở `docs/giao-dien/lich-tiec.md` (mục CHECKS-CC-DC); nhóm dữ liệu ở `docs/giao-dien/quan-tri.md` mục D.

- **Trang:** `/events/checks-cc-dc` (menu con LỊCH TIỆC), tính năng `events.ccdc` (quyền xem). Thẻ 1 "Số lượng thiết bị dùng cho tiệc", thẻ 2 "Cài đặt" (`?tab=cai-dat`). Resource của cả 2 thẻ tạo ở component trang (tránh lệch hydrate).
- **BEO:** `crates/beo-parser` đọc ô 10 "KHÁCH ĐẢM BẢO", ô 11 "KHÁCH DỰ PHÒNG" (`guests_below`: số cùng dòng nhãn, không có thì ô gần nhất bên dưới, tới hàng "THỰC ĐƠN"). Cột mới `events.guests_guaranteed`, `events.guests_reserve` qua `migrations_nhom/tiec/0002_so_khach_beo.sql` (không qua `migrations/`, theo 9i). BEO nạp trước bản này: app tự đọc lại từ PDF đã lưu lúc khởi động (L030).
- **Nhóm dữ liệu mới `kho_cc_dc`** ("Kho CC-DC cho sự kiện", app Lịch tiệc, chuyển được): `migrations_nhom/kho_cc_dc/0001_tao_bang.sql` tạo 4 bảng, có sẵn 4 dòng sân khấu/catwalk. Quy tắc mới trong `group_migrations.rs`: bản số 1 chỉ kiểm tra khi file **chỉ có chú thích** (`is_comment_only`), còn lại chạy như bản thường (người dùng duyệt 11a). Test `every_table_has_a_group` quét thêm `migrations_nhom/*`.
- **Bảng:** `ccdc_thiet_bi` (`an_id` UUID ẩn làm khóa, `ma` dạng `KT-CH-LF-00001`, tên, bộ phận theo mã bộ phận, kiểu đếm A/B, nguồn số, có trong kho, cộng dự phòng, hiện, stt) · `ccdc_tieu_chuan` (bộ phận, loại sự kiện, số line, khách từ–đến, dự phòng %) · `ccdc_tieu_chuan_so_luong` (khóa ngoại RESTRICT tới thiết bị: không xóa được thiết bị còn số lượng) · `ccdc_sanh` (tên không trùng, không phân biệt hoa thường). Người được sửa: `ccdc_nguoi_sua` ở database chính (`migrations/0035_ccdc_nguoi_sua.sql`, nhóm Hệ thống).
- **Code:** máy chủ `src/event_visual/server/ccdc/` — `quyen.rs` (bảo mật, quyền 9a), `tinh.rs` (logic tính, không đụng database), `ma.rs` (tạo mã), `du_lieu.rs` (đọc/ghi database, nhật ký), `xuat.rs` (Excel), `mod.rs` (ghép từng thẻ). Hàm server `src/event_visual/api/ccdc.rs` (8 hàm, hàm nào cũng `require_user` rồi kiểm quyền bộ phận ở máy chủ). Giao diện `src/event_visual/giao_dien/ccdc/` (`so_luong.rs` thẻ 1, `cai_dat/` thẻ 2: `nguon.rs` ô 12, `danh_muc.rs`, `tieu_chuan.rs`, `sanh.rs` ô 14).
- **Ghi:** mỗi lần Lưu một transaction qua `routing::writer("kho_cc_dc")` (nhóm đang chuyển hoặc lỗi cập nhật thì bị từ chối), xong ghi `maintenance_history` (Lịch tiệc, CREATE/UPDATE/DELETE), không ghi địa chỉ database. Xuất Excel/PDF không ghi nhật ký, không có cột ID.
- **Tính số lượng:** số khách = đảm bảo + dự phòng; số line từ "N LINE(S)" ở ô Vị trí, không có thì bảng sảnh (GRAND FELIX = 9 cố định, sảnh khác nhập ở ô 14); dòng tiêu chuẩn khớp bộ phận + loại sự kiện (không phân biệt hoa thường) + số line + khoảng khách; cộng dự phòng % làm tròn lên; sân khấu/catwalk lấy số tấm đã tính. Không khớp thì tiệc đó không tính cho bộ phận đó và hiện ở dòng thông báo (10b-a, 10c-a đã duyệt).
- **Test:** `tinh_tests.rs` (số line, tìm dòng, dự phòng, bảng Tiệc/Buổi/Ngày/Tháng, thông báo lọc theo bộ phận), `ma.rs`, `xuat.rs`, `quyen.rs`; database: `pg_tests.rs` (tạo mã, xóa bị từ chối, sảnh, đọc tiệc từ BEO, quyền đọc từ database), `group_migrations_tests::new_group_creates_its_tables_and_moves`, `events.rs` (lưu số khách); `beo-parser` `guests_*`; `tests/security_audit.rs::ccdc_functions_check_login_and_department_rights`.
- **Kiểu riêng của trang:** `public/event-visual.css` có kiểu chung cho `label`, `input`, `select` (chữ giãn, ô to). Trang CHECKS-CC-DC bọc trong `.ccdc` và trả các thuộc tính đó về class Tailwind bằng `revert-layer`.
- **Ô 13 Nhóm thiết bị + Có trong kho (22/12/2026, nhánh `ccdc-o13-nhom`, người dùng chọn 1a 2b 3a 4a):** `migrations_nhom/kho_cc_dc/0003_nhom_thiet_bi.sql` (bảng `ccdc_nhom`: mã ẩn nhóm = `equipment_groups.id`, mã nhóm, kiểu đếm; cột `ccdc_thiet_bi.nhom_id`). Logic `server/ccdc/nhom.rs`: nhóm đọc ở database của nhóm dữ liệu `thiet_bi` (`routing::pool_or(lookup::THIET_BI)`), kiểu đếm theo nhóm (chưa có nhóm = B), Có trong kho kiểu B có nhóm = một câu `GROUP BY group_id, name` trên `equipment` (bỏ `out_of_service_at`, `deleted_at`) rồi gộp tên bằng `matching::fold`; đổi phần nhóm trong ID chỉ qua `xac_nhan_doi_ma` (admin). Hàm server `ccdc_luu_nhom`, `ccdc_xac_nhan_doi_ma`. Giao diện `giao_dien/ccdc/cai_dat/nhom.rs`. Test: `nhom.rs` (thuần), `pg_tests::nhom_thiet_bi_dem_kho_kieu_dem_doi_ma`.
- **Từ khóa BEO của nhóm (4a, 24/12/2026, nhánh `tu-khoa-beo`):** cột `ccdc_nhom.tu_khoa TEXT[]` (`kho_cc_dc/0004`), đi kèm thiết bị ở `ThietBi::tu_khoa_nhom`; `Tiec::chu_beo` = `events.technical` + `events.banner`; `tinh::khong_dung` bỏ thiết bị trước khi tìm tiêu chuẩn (số = 0). Bong bóng: migration 0057.

## 9k. Phần 2: bốn nhóm Bảo trì / Phiếu chuyển được sang database khác (nhánh `phan-2-code`, chờ người dùng duyệt)

Câu trả lời chốt ở `docs/giao-dien/quan-tri.md` mục D ("Phần 2 – chuyển được mọi nhóm"). Nhóm chuyển được nay gồm `tiec`, `ho_so`, `kho_cc_dc`, `thiet_bi`, `lich_su_bao_tri`, `lich_su_sua_chua`, `phieu_yeu_cau` (`move_block`, `src/api/databases.rs`); nhóm có bảng khác hiện câu H1 "Nhóm này chưa chuyển được sang database khác."

- **Bản sao tra cứu thiết bị `equipment_lookup`** (`src/server/databases/lookup.rs`). Cột: `id, code, name, group_name, location, model_code, type_label, frequency_label, frequency_months, device_code, out_of_service_at, deleted_at`. Database giữ cả Danh sách thiết bị và một nhóm cần đến (Lịch sử bảo trì, Lịch sử sửa chữa, Phiếu yêu cầu) → **view** trên `equipment`; database chỉ giữ nhóm cần đến → **bảng**, ghi lại toàn bộ trong một transaction; database không có nhóm cần đến → xóa (C4 a). Truy vấn của 3 nhóm cần đến dùng `equipment_lookup e` thay `equipment e JOIN equipment_groups g`, `e.group_name` thay `g.name`.
  - `arrange(main)`: lúc khởi động (sau `group_migrations::run_all`) và sau mỗi lần chuyển xong (G1 b). `after_equipment_write(main)`: sau mỗi lần thêm, sửa, ẩn thiết bị (tay, đồng bộ Sheet, duyệt hủy phiếu) (C2 a). Lỗi ở một database → đánh dấu chờ, mục D hiện "Bản sao tra cứu thiết bị chờ cập nhật…" (H4 a), `spawn_retry` thử lại mỗi 60 giây (C3 a). `ensure_on_fresh_main` (gọi từ `db::run_migrations`): database mới, chưa chuyển nhóm nào → tạo view.
  - Bảng phụ `AUX_TABLES = ["equipment_lookup"]`: không thuộc nhóm nào, không chép khi chuyển.
- **Khóa ngoại:** `migrations_nhom/{lich_su_bao_tri,lich_su_sua_chua,phieu_yeu_cau}/0002_go_khoa_ngoai_khac_nhom.sql` gỡ mọi khóa ngoại từ bảng của nhóm tới bảng ngoài nhóm (B1 a); khóa trong nhóm giữ (B2 a). `0001` của 4 nhóm chỉ là chú thích. Test `group_updates_drop_only_cross_group_keys`.
- **Kiểm liên kết (B8 a)** `src/server/databases/checks.rs`: lúc khởi động và sau mỗi lần chuyển, đếm dòng trỏ tới tài khoản, bộ phận, thiết bị không còn; mục D hiện câu báo (`du-lieu-lech`), không tự sửa. E3 (a): lượt tự đồng bộ gặp lỗi database → câu "… bị bỏ qua …" (`bo-qua`), lượt sau xong thì xóa (`scheduler.rs::note_skipped`, `sua_chua/server/sync.rs::tick`).
- **Đọc:** mỗi nhóm đọc ở database của nó (`routing::pool_or`), tên người đọc ở database chính (`lookup::user_names`; tài khoản không còn → "Tài khoản đã xóa", B6). Lịch sử sửa chữa (`repair_history.rs`) hỏi song song 2 nhóm, chờ tối đa 20 giây mỗi nhóm (D4 a), ghép, sắp xếp, phân trang trong app (D1 a); một nhóm lỗi → hiện phần có được + "Chưa tải được: … · Thử lại" (`MissingGroups`, D3 a); xuất file bị từ chối khi thiếu (D5 a).
- **Ghi:** dữ liệu ghi qua `routing::writer_with(nhóm, main)` (nhóm đang chuyển → chỉ xem). Nhật ký thay đổi, nhật ký nhập file, sơ đồ cột của nguồn Sheet ghi vào database chính **ngay sau** khi lưu ở database của nhóm (E2 a). Duyệt hủy phiếu (`decide_scrap`, E1 a): ghi Ngưng sử dụng ở database thiết bị trước, lưu phiếu sau; lưu phiếu lỗi thì trả lại thiết bị.
- **Chuyển dữ liệu:** A4 (b) mỗi database phụ giữ một nhóm (`one_group_per_extra`, tính cả bản cũ chờ kiểm tra và lượt đang chuyển). Chép cấu trúc thêm: sequence do giá trị mặc định dùng mà không thuộc cột (mã phiếu `SC-YYYY-NNNNNN`: tạo nếu thiếu, đặt đúng giá trị nguồn) và extension mà chỉ mục cần (`pg_trgm` của Danh sách thiết bị).
- **Test** (`src/server/databases/phan2_tests.rs`, cần `TEST_DATABASE_URL`, `TEST_TARGET_DATABASE_URL`, `TEST_EXTRA_DATABASE_URL`, cả ba bị XÓA SẠCH): đọc Lịch sử bảo trì, kế hoạch, Lịch sử sửa chữa (cả lọc theo nhóm), danh sách chọn thiết bị, Danh sách thiết bị khi tất cả ở database chính, rồi chuyển nhóm sang 2 database phụ và so sánh **bằng nhau** (2 cách chia); bản sao cập nhật sau khi thêm/ẩn thiết bị; mã phiếu chạy tiếp; A4 từ chối.
- **Gói SỬA CHỮA:** được phép dùng thêm `crate::server::databases` (`tests/sua_chua_isolation.rs`, `ALLOWED_OUTWARD`).
- **Chưa làm:** F3 (quy tắc Sheet Chờ duyệt) làm phần riêng; B4 không có đường xóa hẳn thiết bị nên chưa có hộp "Thử lại / Vẫn xóa"; cảnh báo trùng mã khác tên (ghi chú B1, B2) là yêu cầu riêng.

## 9l. Cố định tiêu đề khi cuộn, tự tải lại sau lỗi, Lịch tháng, thẻ 1 CHECKS-CC-DC (nhánh `giao-dien-co-dinh-tieu-de`, 20/12/2026, chờ người dùng duyệt)

- **Cố định tiêu đề (1a, 1d):** hai lớp CSS chung ở `style/tailwind.css`.
  - `.dau-co-dinh` (khối trên của trang: tên trang, dòng lọc, nút): `position: sticky; top: 0` từ 768px trở lên.
  - `.bang-cuon` (khung bảng): tự cuộn ngang và dọc, `thead` sticky ở đầu khung. Máy tính cao tối đa `100dvh − --dau-cao − 24px`; điện thoại `100dvh − thanh menu dưới − 24px`.
  - `--dau-cao` do `src/browser.rs::watch_sticky_heads` đo (MutationObserver + sự kiện resize, gọi một lần trong `hydrate()`), ghi vào phần tử cha của `.dau-co-dinh`.
  - Lý do khung bảng tự cuộn: bảng rộng cần cuộn ngang (`overflow-x`), mà phần tử có overflow làm `sticky` của `thead` không bám theo trang.
  - Trang đã áp dụng: Danh sách thiết bị, Kế hoạch năm, Lịch bảo trì tháng, Lịch sử bảo trì, Lịch sử sửa chữa (Bảo trì); Người dùng, Bộ phận, Nhật ký thay đổi, Cài đặt ứng dụng (chỉ khối trên) (Quản trị); MAINTENANCE REQUIRED danh sách (chỉ khối trên, danh sách là thẻ); CHECKS-CC-DC thẻ 1 và bảng Danh mục, Thông số tiêu chuẩn ở thẻ Cài đặt.
- **Tự tải lại sau lỗi (2b):** `src/browser.rs::reload_after_crash` (thay `show_crash_banner`, bỏ CSS `.crash-banner`). Ghi `tu_tai_lai_luc` (ms) vào sessionStorage rồi `location.reload()`; lần tải lại trước chưa quá 5 phút thì không làm gì; không ghi được sessionStorage thì không tải lại. Vẫn đặt `data-hydrated="error"`.
- **Lịch tháng (3a 3c 4a 4c):** `src/event_visual/giao_dien/lich_thang/luoi_thang.rs`: ô có tiệc nền `#e3f3e7`, viền `#c9e6d1`; chữ "N sự kiện" in đậm, màu theo 3 mức cũ (`ring_class`); dưới 768px xếp 2 dòng.
- **CHECKS-CC-DC thẻ 1 (5.1a 5.2a 5.3a):**
  - Phạm vi `ngay | tuan | thang` (`pv=tiec`, `pv=buoi` cũ mở như Ngày). Tuần = Thứ 2 – Chủ nhật (`server/ccdc/mod.rs::khoang`).
  - Ô "Sự kiện" (chỉ Ngày): `t=<id>`; có tiệc thì `tinh::dung_bang` (bảng theo tiệc như cũ); không thì `tinh::dung_bang_gon`.
  - `tinh::so_gon`: mỗi ngày Sáng = tổng tiệc sáng, Chiều = tổng tiệc chiều, Ngày = Sáng + Chiều; nhiều ngày lấy lớn nhất theo ngày của từng cột.
  - `CcdcView` thêm `tiec_chon`, `gon`. Excel (`xuat.rs`) và PDF (`giao_dien/ccdc/chung.rs::html_in`) theo bảng đang xem; bảng thu gọn ghi "Đủ" hoặc "-N" (đỏ đậm).
  - Ô ngày: bấm vào gọi `showPicker()` (`so_luong.rs`).
  - Test: `bang_gon_mot_ngay`, `bang_gon_tuan_thang_lay_ngay_lon_nhat`, `khoang_ngay_tuan_thang`, `excel_khong_co_id` (thêm bảng thu gọn).

## 9m. Trình xem file trong app: PDF, ảnh, Word, Excel (L005, nhánh `trinh-xem-file`, 21/12/2026, chờ người dùng duyệt)

- **Người dùng chọn:** 1a; 2 = mọi file PDF, Word, Excel (2.1a 2.2a 2.3a); 3a; 4b; 5a; 6b; 7a.
- **Khung dựng:** `src/components/trinh_xem.rs` (`TrinhXem`): có `dong` → toàn màn hình (`.tx-man`, phủ cả menu), thanh trên chỉ "✕ Đóng" + tên file; không có → khung nhúng trong trang (`.tx-nhung`). Góc dưới phải: "−", "Vừa khung", "+".
- **Phần hiển thị:** `public/xem/xem.js` + `xem.css` (nạp ở `src/app.rs`). xem.js tự nhận khung `.tx-khung[data-tx-url]` khi xuất hiện (MutationObserver) và tự dọn khi khung bị gỡ.
  - PDF: pdf.js 6.5.438 bản legacy (`public/xem/pdfjs/`, kèm `cmaps/`, `standard_fonts/`, `wasm/`; bỏ quickjs vì không chạy script trong PDF), `isEvalSupported: false`. Trang vẽ khi cuộn tới; phóng thì vẽ lại theo cỡ mới, tối đa 12 triệu điểm ảnh một trang.
  - Word .docx: docx-preview 0.4.1 + jszip 3.10.2 (`public/xem/`). Word cũ .doc không xem được (chỉ tải).
  - Excel (.xlsx .xlsm .xls .xlsb .ods): server đọc bằng crate `calamine` 0.40 (`src/server/doc_bang.rs`), `GET /ho-so/tep/{id}?bang=1` trả JSON; xem.js vẽ bảng (chữ đưa vào bằng `textContent`). Giới hạn 30 trang tính, 3000 dòng, 80 cột (cắt bớt có ghi chú). Không dùng SheetJS vì bản trên npm (0.18.5) có lỗ hổng CVE-2023-30533.
  - Ảnh: PNG, JPEG, GIF, WEBP.
  - Phóng: chụm 2 ngón, thanh góc dưới phải − · mức % · + · Vừa khung (theo bản đã chốt ở `docs/giao-dien/lich-tiec.md`, `ho-so.md`; mỗi lần ×1,25); máy tính thêm Ctrl + lăn chuột. Mức % của PDF tính so với cỡ thật của trang (100% = 96 điểm ảnh một inch).
  - Excel: dãy sheet ở dưới khung (sheet đang xem gạch trên, tô đậm), số sheet góc phải; hàng tên cột đứng yên khi cuộn.
  - File không mở được: dải đỏ "Không mở được file <tên>" · "Lý do: …" · nút Thử lại · Tải file ⬇ (theo khung `ChiTietHoSo_Loi` đã chốt).
  - Mọi phần xem.js dựng nằm TRONG `.tx-khung` (Leptos dựng khung rỗng) để không lệch phần Leptos quản lý khi hydrate. Mức 0,5–5 lần. "Vừa khung": PDF vừa chiều ngang (máy tính tối đa 1000px), ảnh vừa cả khung, Word vừa chiều ngang, bảng không phóng to hơn cỡ thật.
- **Lịch tiệc:** `/events/:id/xem-beo`, `/events/:id/xem-layout` (`xem_pdf.rs`) là trình xem toàn màn hình; "✕ Đóng" về `/events/{id}` (giữ tham số lọc).
- **Hồ sơ kỹ thuật:** trang chi tiết dùng khung nhúng thay iframe; nút "XEM TOÀN MÀN HÌNH ⤢" mở `/ho-so/:key/xem/:id` ("✕ Đóng" về `/ho-so/:key`). `FileEntry.xem` (`logic::view_kind`) cho biết loại trình xem.
- **Khác:** `/xem/` là file tĩnh công khai (middleware, cache `no-cache`); CSP `font-src` thêm `data: blob:` (font nhúng trong Word/PDF). Bỏ CSS `.pdf-bar`, `.pdf-frame`. Danh sách trắng của gói Lịch tiệc thêm `components::trinh_xem`; gói Hồ sơ thêm `components::trinh_xem`, `server::doc_bang`.
- **Giấy phép:** pdf.js Apache-2.0 (`public/xem/pdfjs/LICENSE`, `wasm/LICENSE_*`), docx-preview Apache-2.0, jszip MIT (chọn MIT trong hai giấy phép MIT/GPLv3), calamine MIT.
- **Test:** `server::doc_bang::tests` (đọc mọi trang tính, cắt bớt, file hỏng), `ho_so::logic` thêm kiểm `view_kind`, middleware `/xem/` công khai. Thử bằng trình duyệt (Chromium giả lập iPhone 13 và máy tính 1366px): PDF, Word, Excel, ảnh mở được, nút phóng và Vừa khung đúng. [Chưa xác minh] trên iPhone/Android thật.

## 9n. Khung ảnh dùng chung: chọn, nén, gửi, dải ảnh, phóng to (nhánh `khung-anh-chung`, 22/12/2026, chờ người dùng duyệt điểm tự chọn)

- **Ở đâu:** `src/components/anh/` — `nen.rs` (chọn, nén 1600 px JPEG 0,8, gửi), `chon.rs` (`AnhChon`), `dai.rs` (`DaiAnh`), `phong_to.rs` (`AnhNho`, `AnhPhongTo`, `PhongTo`). Chuyển từ `src/sua_chua/photo.rs` (đã xóa) và phần chung của `src/sua_chua/giao_dien/anh.rs`.
- **Sửa chữa dùng:** Báo sửa, Kết quả (`AnhChon`), Chi tiết (`PhotoStrip` → `DaiAnh`), Thêm ảnh (`PhotoAdd` gọi `nen::pick_from_event`). Địa chỉ gửi `/sua-chua/anh?repair=…&stage=…` ghép ở `sua_chua/giao_dien/anh.rs::gui_anh`. Server, Drive, database của Sửa chữa không đổi. `tests/sua_chua_isolation.rs`: thêm `components::anh`, bỏ `sua_chua::photo`.
- **Phóng to** (`phong_to.rs`, đầu file ghi đủ cách chạy): máy tính (`(hover: hover) and (pointer: fine)`) rê chuột 0,25 giây → ảnh lớn; rời ảnh lớn / ✕ / Esc → ẩn; bấm ảnh nhỏ (hoặc bấm khi ảnh lớn đang hiện) → giữ tới khi ✕ / Esc. Cảm ứng: chạm → hiện; chạm ✕ hoặc ngoài ảnh → ẩn. Nhiều ảnh: ‹ › và phím ← →. Esc dùng chung ngăn xếp `components::ui::close_on_escape` nên chỉ đóng ảnh, hộp thoại bên dưới giữ nguyên. Màu lớp phủ viết mã màu thẳng (bảng màu sáng ở `style/tailwind.css` đổi `white`, `slate-*`).
- **Cách gắn vào thẻ khác (Danh sách thiết bị, vật tư… khi có cột ảnh):**
  - Hiện ảnh đã lưu: `<DaiAnh anh=ds />`, `ds: Vec<AnhMuc>` với `AnhMuc { url, ten, nhan: Option<String> }`; ảnh nhỏ trong ô bảng thì thêm `co="size-10"`.
  - Chọn ảnh trong form: `picks: RwSignal<Vec<Picked>, LocalStorage> = RwSignal::new_local(Vec::new())`, `<AnhChon picks max=4 label="Hình ảnh" />` (`lop_nhan` để khớp kiểu nhãn của form).
  - Gửi: `anh::nen::gui_het(&format!("/<thẻ>/anh?ma={}", anh::nen::tham_so(&ma)), &picks.get_untracked()).await` → (số ảnh lỗi, lời nhắn đầu). Đường dẫn server của thẻ nhận thân là ảnh, trả JSON `{"ok": bool, "message": "..."}` (mẫu: `src/sua_chua/server/http.rs`).
  - Ghép ảnh nhỏ ở chỗ khác: `let pt = PhongTo::new();` + `<AnhNho pt i src ten />` cho từng ảnh + một `<AnhPhongTo pt anh=signal_danh_sach />`.
  - Gói có test canh ranh giới thì thêm `components::anh` vào danh sách trắng.
- **Danh sách thiết bị (24/12/2026, nhánh `thiet-bi-anh`):** ảnh lưu ở bảng `anh_thiet_bi` (database chính, nối bằng mã thiết bị, không cột Sheet). `POST /equipment/anh?ma=…`, `GET /equipment/anh/:id` (`src/server/anh_thiet_bi.rs`); `nen::pick_co` nén theo cạnh tự chọn. Rê chuột cả dòng dùng khung riêng `thiet_bi/xem_nhanh.rs` (không dùng `PhongTo`, vì `PhongTo` che cả màn hình nên không bấm được dòng).
- **Cargo.toml:** `web-sys` thêm tính năng `MediaQueryList` (không thêm thư viện).
- **Test:** `components::anh::nen::tests::tham_so_ma_hoa_ky_tu_dac_biet`. Hành vi kiểm bằng Playwright (Chromium 1366×860 và giả lập iPhone 13), ảnh giả tạo bằng script.
- **Điểm tự chọn (12, chờ người dùng duyệt):**
  1. Tên: thư mục `src/components/anh/`; `AnhChon`, `DaiAnh`, `AnhNho`, `AnhPhongTo`, `PhongTo`, `AnhMuc`; hàm `nen::gui`, `nen::gui_het`, `nen::tham_so`; giữ tên cũ `Picked`, `pick_from_event`.
  2. Máy tính: phải giữ chuột trên ảnh nhỏ 0,25 giây mới mở (lướt qua không mở).
  3. Máy tính: ảnh lớn che chỗ ảnh nhỏ nên cú bấm rơi vào ảnh lớn / nền tối → bấm khi ảnh đang hiện do rê chuột = giữ lại. Bấm nền tối trên máy tính không đóng ảnh (chỉ ✕ / Esc như đề xuất).
  4. Máy tính: ảnh lớn hiện mà chuột không nằm trên ảnh lớn → rời khỏi chỗ ảnh nhỏ cũng ẩn.
  5. Máy tính: ẩn xong mà chuột nằm yên trên ảnh nhỏ thì không tự mở lại; di chuột ra rồi vào lại mới mở.
  6. Nhiều ảnh: có nút ‹ › (giữa hai mép màn hình) và phím ← →, đi vòng (ảnh cuối → ảnh đầu). Đang hiện do rê chuột mà đưa chuột tới ‹ › là rời ảnh lớn nên ảnh ẩn; muốn chuyển ảnh thì bấm giữ trước.
  7. Chú thích dưới ảnh lớn: tên file · nhãn phụ ("chờ tải lên Drive") · thứ tự (2/3).
  8. Ảnh xem trước trong ô chọn ảnh (Báo sửa, Kết quả) cũng phóng to được.
  9. Màu, cỡ nút: nền đen 80%, ✕ tròn 40 px góc trên phải, ‹ › tròn 44 px.
  10. Cỡ ảnh lớn: cao tối đa = cao màn hình − 5,5rem (điện thoại) / − 7,5rem (máy tính) để chừa chú thích; lề ngang 1rem (điện thoại) / 4rem (máy tính).
  11. Esc chỉ đóng ảnh, hộp thoại bên dưới (Chi tiết, Kết quả, Báo sửa) giữ nguyên.
  12. `nen::gui` chỉ đọc `ok`, `message` của server; bỏ `on_drive` (giao diện Sửa chữa không dùng).
- **Đã bỏ (22/12/2026, `f7d488d`):** dòng "Tối đa N ảnh. Ảnh được thu nhỏ trước khi gửi." của `AnhChon` (D6); chỉ báo khi chọn quá số ảnh.
- **Chưa kiểm thật:** điểm 4 (ở cỡ 1366×860 ảnh lớn luôn phủ chỗ ảnh nhỏ nên không dựng được trường hợp này); máy thật (iPhone/Android, chuột thật) [Chưa xác minh].

## 9o. Ghi ngược lên Google Sheet và Chờ duyệt (migration 0040, `src/server/ghi_sheet/`)

- Bảng `sheet_cho_ghi` là hàng chờ: `THEM` (tự ghi, `CHO_GHI`), `SUA` / `XOA` (`CHO_DUYET`, Admin duyệt từng dòng ở `/settings?tab=sources&o=bao-tri&xem=cho-duyet`), `XUNG_DOT`, `DA_GHI`, `BO`. Dòng chờ được lưu cùng transaction với thay đổi trong app.
- File: `logic.rs` (thuần: so ô, dựng lệnh batchUpdate), `google.rs` (đọc / gửi; trait `Bang` để test bằng Sheet giả), `hang_cho.rs` (bảng hàng chờ), `ghi.rs` (đọc lại → so → gửi một lượt → đọc lại để kiểm), `duyet.rs` (màn hình Chờ duyệt).
- Mọi lượt ghi và lượt lưu đồng bộ của hai nguồn này giữ chung một khóa (`ghi_sheet::khoa()`), nên không chạy chồng nhau. Mất câu trả lời của Google giữa chừng thì lượt sau đọc Sheet thấy đã có, không ghi trùng.
- Chỉ ghi từng ô của cột app quản lý; **không bao giờ gửi lệnh thêm cột** (test `ghi_sheet_pg` kiểm).
- Khóa Google phải có quyền **Người chỉnh sửa** ở hai Sheet này.

## 9p. Dữ liệu chung đợt 1 (migration 0043, `migrations_nhom/bang_dung_chung`, 23/12/2026)

- **Bảng:** `dlc_danh_sach` (tên, cột thêm dạng JSON, cột gốc bật "Dùng để tìm") và `dlc_nguon` (nguồn thuộc danh sách nào, ghép cột) ở database chính; `dlc_muc` (các mục) thuộc nhóm dữ liệu `bang_dung_chung`, có thể nằm ở database khác nên **không JOIN** hai phần.
- **Nguồn** là một dòng `sheet_sources` có `kind = 'common_data'`, dùng lại hàng nguồn, lịch tự đồng bộ, "Chi tiết lỗi", khóa Google (ứng dụng `common_data`). Khóa chống chạy song song: `SyncTarget::DuLieuChung`.
- **Đọc Sheet** (`doc_sheet.rs`): đọc hàng tiêu đề, rồi 5.000 dòng mỗi lượt, chỉ tới cột xa nhất đã ghép. Cột Ngày, Số đọc giá trị gốc để không phụ thuộc cách Sheet hiển thị. Mất cột đã ghép thì dừng, không ghi.
- **Đồng bộ** (`dong_bo.rs`): đưa nội dung Sheet vào bảng tạm rồi so bằng SQL; ghi một giao dịch. Mục không còn trên Sheet → `ngung = true`, không xóa.
- **Tìm** (`muc.rs`): cột `tim` là các cột "Dùng để tìm" nối lại, bỏ dấu, chữ thường, có chỉ mục `pg_trgm` (database không cho cài `pg_trgm` thì vẫn tìm được, chậm hơn).
- Khóa cột thêm `c1`, `c2`… không dùng lại; xóa cột chỉ đánh dấu `bo`, dữ liệu cũ còn trong `them`.

## 9q. Dữ liệu chung đợt 2, phần 1: So sánh nguồn, Lịch sử (`bang_dung_chung/0002`, 23/12/2026)

- **Bảng** (cùng nhóm `bang_dung_chung`, cùng database với `dlc_muc`): `dlc_lan` (một lần có thay đổi: nguồn, người chạy, số Thêm / Sửa / Ngừng / Lỗi; tên nguồn và người chạy chép lại vì ở database chính) · `dlc_cu` (nội dung mục NGAY TRƯỚC thay đổi) · `dlc_muc.lan_tao` (lần tạo ra mục).
- Nội dung SAU một thay đổi không lưu riêng: lấy bản cũ kế tiếp của mục, không có thì lấy mục hiện tại (`lich_su.rs`).
- Đồng bộ (`dong_bo.rs`) và gỡ nguồn ghi lịch sử trong **cùng giao dịch** với dữ liệu: lỗi thì cả hai cùng không ghi.
- **So sánh** (`so_sanh.rs`): FULL JOIN theo mã, bọc `OFFSET 0`. Đừng bỏ `OFFSET 0`: nguồn vừa đồng bộ chưa có thống kê, PostgreSQL ghép lồng từng dòng, 50.000 dòng chạy quá 8 phút (có `OFFSET 0`: 0,6 giây).
- Giao diện và hàm máy chủ ở `src/tool/` (ứng dụng `tool`, quyền `tool.dlc`, `tool.dlc_sync`), phần xử lý ở `src/server/du_lieu_chung/`.
- Đo tốc độ: `DLC_SO_DONG=300000 cargo test … do_toc_do -- --ignored --nocapture`.

## 9t. Dữ liệu chung: nguồn Hai chiều (migration 0053, 24/12/2026)

- **Bật:** `dlc_nguon.hai_chieu`. Mọi lệnh sửa đi qua `du_lieu_chung/sua.rs`; giao diện: `src/tool/giao_dien/sua_muc.rs` (form dùng chung), `ma_trung.rs`, `lich_su.rs`.
- **Hàng chờ** dùng chung bảng `sheet_cho_ghi` với Bảo trì, `kind = 'common_data'`, `khoa = "<nguồn>|<cột>|<mã>"` (cột trống khi thêm, xóa). `dlc_muc` có thể ở database khác nên hàng chờ không JOIN với nó: đọc danh sách mã đang chờ trước rồi đưa vào câu hỏi (`muc.rs`).
- **Ghi lên Sheet** (`du_lieu_chung/ghi.rs`, gọi từ `ghi_sheet/`): đọc lại cả tab, tìm dòng theo mã, so với giá trị cũ; khác thì Xung đột. Ô công thức, mã lặp trên Sheet: không ghi, báo lý do. Số và ngày so bằng giá trị gốc (`NoiDung.so`), không so chữ hiển thị.
- **Đồng bộ vào** không động tới mục đang chờ ghi (`dong_bo.rs` thay dòng của nó trong bảng tạm bằng nội dung trong app). Bỏ bước này thì sửa trong app mất ngay ở lượt đồng bộ sau.
- **Đổi ID Hạng mục:** cùng một `dlc_muc.id` nên lịch sử giữ nguyên; các việc còn chờ được chuyển sang mã mới sau khi Sheet nhận mã mới.
- **Trang cuối danh sách lớn:** `muc.rs` chọn 50 mã trước rồi mới dựng nội dung. Dựng nội dung trong cùng câu có OFFSET thì trang cuối của 1.000.000 mục mất 12,5 giây (nay 4,6 giây, máy thử).

## 9u. Năng Lượng: nhập, sửa số liệu trong app (migration 0054, 24/12/2026)

- Form → `src/nang_luong/server/nhap.rs` (kiểm) → hàng chờ `sheet_cho_ghi` (`kind` = loại nguồn, `ma` = yyyy-mm-dd, `khoa` = `cot::ONhap::khoa`) → `ghi.rs` ghi Sheet, đọc lại, rồi lưu bản vừa đọc vào `nang_luong_ngay`. Form không ghi thẳng vào `nang_luong_ngay`.
- `ghi_sheet` ở khối nền không gọi lên khối thẻ được: `main.rs` nối bằng `ghi_sheet::noi_nang_luong(nang_luong::sync::ghi_sheet)`. Quên nối thì hàng chờ báo "máy chủ chưa sẵn sàng".
- Thêm ô nhập: sửa `nhap` / `nhap_them` trong `cot.rs`. Thêm loại nguồn: mở CHECK `sheet_cho_ghi_kind_check` bằng migration mới.
- Test: `src/nang_luong/server/ghi_tests.rs` (Sheet giả có công thức, Postgres thật).

## 9r. Tạo mã QR code và quét mã (migration 0051, 24/12/2026, nhánh `tool-qr`)

- **Bảng** (nhóm Hệ thống, database chính): `qr_mau` (mẫu) · `qr_ban` (mỗi lần lưu / xóa / khôi phục một bản, giữ toàn bộ cài đặt) · `qr_ma` (bản chụp mã, tên, cột lọc) · `qr_quet` (lịch sử quét) · `qr_in` (lịch sử in, tải).
- **Lõi** `src/server/ma_qr/` (`khoi_ho_tro`): `ve.rs` tạo mã, PNG, SVG và đọc lại · `chu.rs` vẽ chữ bằng nét · `trang.rs` xếp tem, trang in, PDF · `tai.rs` hai đường dẫn `/tool/ma-qr/anh`, `/tool/ma-qr/tai` · `mau.rs` kiểm nguồn, lưu mẫu · `lich_su.rs`.
- **Đọc lại** (`Ma::doc_lai`): dựng điểm in ở 203 dpi, phóng 3 lần như camera chụp rồi mới giải mã. Đừng đọc thẳng ảnh 203 dpi: tem 30 mm bị báo hỏng oan 200/200 mã (test `co_tem_nao_tu_20_mm_cung_doc_lai_duoc`).
- **Quét** `/q/<mẫu>?m=<mã>`: `src/pages/quet_qr.rs`, `src/api/quet_qr.rs`, `src/server/quet_qr.rs`. Người quét không cần quyền Tool hỗ trợ; form hiện theo quyền của người quét. Chưa đăng nhập thì tới `/login?next=…`; `duong_quet` (`src/browser.rs`) chỉ nhận đường dẫn `/q/…`.
- **Thêm form có sẵn:** thêm vào `FORM` ở `src/api/quet_qr.rs` và đường dẫn ở `src/server/quet_qr.rs`.
- **RAM khi dựng bản chính thức** (đo 24/12/2026, phần máy chủ, `CARGO_BUILD_JOBS=1`): `khoi_the` cao nhất 3.475 MB (trước 2.967 MB), `khoi_nen` 2.188 MB (trước 1.969 MB). Dưới mức 4 GB nhưng sát ngưỡng 3,5 GB phải tách khối (`docs/quy-trinh-repo.md` mục 5.1): phần lớn tiếp theo của Tool hỗ trợ (Form tự tạo) nên tách khối trước. Đo lại trọn bộ sau khi ghép Dữ liệu chung hai chiều, mã QR, nhập Năng Lượng (24/12/2026, giới hạn cứng 4 GB, 40 phút, không bị dừng vì thiếu RAM): `khoi_the` 3.484 MB, khối Ứng dụng 2.395 MB, `khoi_nen` 2.065 MB, phần giao diện cao nhất 1.833 MB. Sau khi ghép `xem-thu`: `khoi_the` 3.503 MB, khối Ứng dụng 2.397 MB. **Đã qua ngưỡng 3,5 GB: tách `khoi_the` trước khi thêm phần mới.**
- **Xem thử như…:** quét khi đang xem thử không ghi lịch sử (`src/server/quet_qr.rs`); tải ảnh, in tem bị chặn (`xem_thu.rs`, `la_xuat_file`).
- **Sau khi tách `khoi_ho_tro`** (đo 24/12/2026, `6ff294d`, giới hạn 4.096 MB, đọc RAM mỗi giây, 42 phút, không bị ngắt; chưa gồm Đổi ID thiết bị). Phần máy chủ: `khoi_nen` 2.075 MB, `khoi_the` 2.387 MB, `khoi_ho_tro` 1.560 MB, ứng dụng 2.411 MB.

## 9s. Đổi ID thiết bị (migration 0056, 24/12/2026, nhánh `doi-ma`)

- **Bảng:** `ma_thiet_bi` (mọi ID một thiết bị từng có: `nay` = đang dùng, `goc` = đầu tiên) · `doi_ma_lan`, `doi_ma_dong` (các lần đổi) · `doi_ma_nhap` (bảng đang soạn).
- **`src/server/ma_thiet_bi.rs`** (`khoi_nen`): `BangMa`. Đọc ID từ Sheet, tem QR, đường dẫn thì qua `nay`; **dấu nhận dạng dòng lịch sử tính theo `goc`**, nên đổi ID không làm lặp dòng khi đồng bộ. Chỗ mới nào nhận ID từ ngoài app đều phải đi qua đây.
- **`src/server/doi_ma/`** (`khoi_ho_tro`): `kiem` luật và gợi ý · `soan` bảng đang soạn · `chay` đổi, làm tiếp, trả lại · `tep` Excel.
- **Dữ liệu ở nhiều database** nên không gói được một transaction: ghi `doi_ma_lan` với `xong = false`, đổi từng nơi (chạy lại được), rồi `xong = true`. Lúc còn dở, đồng bộ và ghi Sheet dừng (`dang_do`).
- **Ghi Sheet:** việc `SUA`, khóa `code|<nguồn>`, thay mọi ô ID của thiết bị đó ở nguồn đó; ô là công thức thì không ghi, báo lỗi.
- **RAM khi dựng bản chính thức có phần này** (đo 24/12/2026 trên `345680e`, giới hạn cứng 4 GB, 50 phút, không bị dừng vì thiếu RAM): khối Ứng dụng 2.409 MB, `khoi_the` 2.387 MB, `khoi_nen` 2.082 MB, `khoi_ho_tro` 1.756 MB, giao diện cao nhất 1.602 MB. Phần từ khóa BEO (`tu-khoa-beo`) ghép sau lần đo này, chưa đo riêng.

## 10. Chạy test

Yêu cầu: Rust nightly (theo `rust-toolchain.toml`), target `wasm32-unknown-unknown`.

```bash
# Test thuần + test tích hợp (test cần database tự bỏ qua nếu không có TEST_DATABASE_URL)
cargo test --features ssr --lib --bins --tests -- --test-threads=1

# Test tích hợp với PostgreSQL thật (database THỬ, tạo riêng)
export TEST_DATABASE_URL=postgres://user:pass@127.0.0.1/ten_db_thu   # Windows PowerShell: $env:TEST_DATABASE_URL = "..."
cargo test --features ssr --lib --bins --tests -- --test-threads=1

# Test mục C. Database cần thêm một database THỨ HAI; test mục C chỉ đọc, nhưng test Phần 2 (9k) XÓA SẠCH nó. Thiếu biến này thì test đó tự bỏ qua
export TEST_EXTRA_DATABASE_URL=postgres://user:pass@127.0.0.1/ten_db_thu_2   # PowerShell: $env:TEST_EXTRA_DATABASE_URL = "..."

# Test Chuyển dữ liệu (mục D đợt 3–4) cần thêm một database THỨ BA; test XÓA SẠCH schema public của nó. Thiếu biến này thì test đó tự bỏ qua
export TEST_TARGET_DATABASE_URL=postgres://user:pass@127.0.0.1/ten_db_thu_3   # PowerShell: $env:TEST_TARGET_DATABASE_URL = "..."
# Test cập nhật theo nhóm (mục 9i, group_migrations_tests.rs) dùng cùng TEST_DATABASE_URL và TEST_TARGET_DATABASE_URL (cả hai bị XÓA SẠCH)
# Test Phần 2 (mục 9k, phan2_tests.rs) dùng cả TEST_DATABASE_URL, TEST_TARGET_DATABASE_URL và TEST_EXTRA_DATABASE_URL: CẢ BA bị XÓA SẠCH

# Kiểm tra bản chạy trên trình duyệt (wasm)
cargo check --lib --no-default-features --features hydrate --target wasm32-unknown-unknown
```

`--test-threads=1` vì các test database dùng chung một database.

**CẢNH BÁO:** **mọi** test trong `tests/*_pg.rs` và `src/sua_chua/server/tests.rs` (và một số test trong `src/event_visual/server/events.rs`) chạy `DROP SCHEMA public CASCADE` trên `TEST_DATABASE_URL`. Chỉ trỏ vào database thử, **không bao giờ** vào Neon của bản web hay branch đang có dữ liệu. Không đặt `TEST_DATABASE_URL` thì các test này tự bỏ qua (và báo pass).

Máy ít RAM có thể bị kill khi biên dịch: dùng `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. File `main.rs` có `#![recursion_limit = "256"]` vì từng gặp `queries overflow the depth limit`.

Bộ test `import_real_files` (cần CSV thật trong `data/`) đã bị xóa cùng tính năng nhập Kế hoạch năm/Lịch tuần.

---

## 11. Đã kiểm chứng và chưa kiểm chứng

Cập nhật theo lần chạy gần nhất; xem lịch sử commit để biết bản nào.

**Đã chạy và đạt** (môi trường thử của người viết, PostgreSQL 16, không phải Neon):
- Test thuần và test tích hợp (mục 10), gồm một máy chủ axum thật + `reqwest` kiểm tra: tắt app, đổi vai trò app, tắt/bật tính năng, đổi vai trò tính năng, vai trò thấp hơn `min_role` bị bỏ, tắt app thắng tính năng, nhật ký đúng số dòng, khởi động lại không ghi đè.
- Biên dịch wasm/hydrate của giao diện hub, thanh ứng dụng điện thoại, `YearSelect`.
- Chụp ảnh bằng Chromium giả lập 320/360/390/430 px và 1280 px trên server thật (dữ liệu thử): không tràn ngang, thanh dưới nằm đáy và ẩn trên máy tính, không còn chữ "Kỳ", thanh tab Cài đặt đổi được `scrollLeft`.

**Chưa kiểm chứng:**
- Chưa bấm thử trong trình duyệt có wasm: danh sách chọn ứng dụng ở thanh dưới (mở/đóng, đóng khi chuyển trang), vuốt cảm ứng thật trên điện thoại. Bản thử không hydrate nên chỉ xem được phần render ở server.
- Chưa xem bố cục với dữ liệu thật (ảnh chụp dùng dữ liệu thử, các thẻ đang trống).
- Chưa mở giao diện trong trình duyệt thật cho bố cục tab Ứng dụng, thông báo trên hub.
- Chưa đọc Google Sheet thật (test dùng dữ liệu mẫu).
- (Cập nhật 15/12/2026) Migration 0001–0022 đã chạy trên Neon thật của người dùng; sự cố 11/12 và 14/12 là do database chạy migration mới hơn bản web (đã xử lý bằng TASK-109).
- Chưa chạy nhiều bản server song song (cache 10 giây).
- Chưa rà soát việc trang của app này có gọi hàm server của app khác.

---

## 12. Việc còn mở

- (Đã xong) `.gitattributes` cho `migrations/*.sql` đã có.
- (Đã xong ở mục 9c) Trước đây còn ba chỗ dùng bảng cũ `maintenance_schedules`/`maintenance_executions`: trang Lịch sử `/maintenance/history`, ba thẻ "Công việc hoàn thành / chưa hoàn thành / quá hạn" ở Tổng quan, và nhập kế hoạch/lịch tuần từ CSV ở Nhập / Xuất.
- (Đã xong, mục 9e) Ẩn nút/menu của tính năng đã tắt.
- Quyết định có hiển thị `device_code` (cột D của sheet) hay không; nếu có thì đặt nhãn đúng.
- Nhánh `fix-segmented-wrap`: phương án đó đã bỏ (xem 7.1); nhánh có thể còn trên GitHub, không dùng.

## Lịch tiệc: ghép tiệc Banquet với phiếu BEO (migration 0015)

- Hai nguồn: `banquet_events` (Google Sheet, tên tiệc dự kiến, bị xóa và nạp lại mỗi lần đồng bộ nên `id` không ổn định) và `events` (phiếu BEO từ mail, khóa `event_key` = số hợp đồng viết hoa; phiếu mới cùng khóa có `revision` lớn hơn hoặc bằng sẽ thay phiếu cũ).
- Logic thuần ở `src/event_visual/server/matching.rs` (có test đơn vị): cùng ngày mới xét; điểm = giờ 20 (bằng nhau 20, lệch ≤ 30 phút 10) + sảnh 30 (cùng nhóm và cùng số) + tên 50 (token chứa nhau, bỏ dấu, bỏ cụm như "LỄ THÀNH HÔN", "HAPPY WEDDING"); **chỉ ghép khi tổng lớn hơn 80**. Sảnh FELIX (kể cả FOYER FELIX, GRAND FELIX) xếp trước NORA, rồi sảnh khác. Mỗi phiếu chỉ dùng cho một tiệc (ghép tay trước, rồi tham lam theo điểm giảm dần).
- Ghép tay lưu ở `banquet_event_links (banquet_key, event_id)`; `banquet_key` là khóa văn bản "ngày|giờ|sảnh|tên" đã bỏ dấu, vì id Banquet không ổn định. Xóa phiếu thì dòng ghép tự xóa (`ON DELETE CASCADE`); đổi tên/giờ/sảnh của tiệc ở Google Sheet thì khóa đổi và ghép tay không còn áp dụng.
- Truy vấn và dựng dữ liệu ở `src/event_visual/server/parties.rs`; giao diện ở `src/event_visual/giao_dien/` (lich_thang.rs, lich_tuan.rs, khop_beo.rs). Lịch tuần, Tổng quan và thẻ Trang chủ cùng đếm phiếu BEO (`parties::load_beos`). File BEO và layout quá 30 ngày do `don_file.rs` xoá, thông tin giữ nguyên.
- Trang chi tiết `/events/:id` nhận `?from=month&y&m&d` hoặc `?from=week&y&w` để « QUAY LẠI đúng thẻ; không có thì về Lịch tuần của tuần chứa tiệc.
- Chưa làm (để task sau): tự quét mail theo giờ đặt (mặc định 00:00); nút QUÉT NGAY vẫn dùng như cũ. Trang `/events/banquet` cũ và app `banquet` đã xóa.

## Quy tắc giao diện bắt buộc (người dùng yêu cầu 13/12/2026)

- Mọi cửa sổ, popup, hộp xem (modal, sheet) nằm **giữa màn hình** trên cả máy tính và điện thoại, không dính đáy, không bị che; nội dung dài thì cuộn bên trong hộp (`src/components/modal.rs`, `.lt-sh` trong `public/event-visual.css`).
- Giao diện **tự thích ứng** máy tính và điện thoại, không cố định một bề rộng hẹp cho mọi thiết bị.
- Lịch và danh sách theo ngày: mục **HÔM NAY luôn hiện đầu tiên**; Lịch tuần thu gọn các ngày đã qua (bấm mới mở).
- Bảng nhiều dòng: cố định dòng tiêu đề khi cuộn (lớp `sticky-head` trong `style/tailwind.css`, khung cuộn cao tối đa theo màn hình từ cỡ `md` trở lên). Trên điện thoại chưa cố định theo chiều dọc vì bảng đã cuộn ngang (chưa kiểm tra trên điện thoại thật).
- Lịch Tuần: `BeoWeek.today` (giờ Việt Nam) cho biết ngày nào đã qua; ngày nhỏ hơn hôm nay thu gọn, tuần đã qua hoàn toàn thì mọi ngày là dòng thu gọn.

> **TASK-151 (khoá đã tách):** `equipment_edit` và `history_edit` giữ trong danh mục (luật migration chỉ-THÊM) nhưng không còn hàm/route nào dùng; migration `0028_feature_split_maintenance.sql` chép cài đặt + ngoại lệ của khoá cũ sang khoá mới một lần. Khoá không có dòng trong "Cài đặt ứng dụng" (`UNMANAGED_FEATURES`/`UNMANAGED_APPS` trong `src/apps.rs`: Nhập CSV, Xuất PDF, Đồng bộ lịch tiệc, cài đặt Hồ sơ/MR, app Quét mail) dùng mặc định của code: công tắc/vai trò/ngoại lệ lưu trong database bị bỏ qua, giới hạn bộ phận vẫn áp. Phiếu BEO có lại dòng trên giao diện bằng khoá mới `events.beo` (0041), `events.pdf` giữ nguyên trong danh sách này.


---

## Nhật ký lỗi

Ghi mọi lỗi từ lúc build đến lúc deploy tính năng. Quy tắc ghi: `docs/quy-trinh-repo.md` mục 4. Trạng thái chỉ đổi thành **Đã xong** khi người dùng xác nhận.

### L001. Render build hết bộ nhớ (8 GB) — Đã xong (người dùng xác nhận 19/12/2026)

- **Ngày:** 18/12/2026
- **Nơi xảy ra:** Render, dịch vụ nối với `techvvk2025/technical`, nhánh `main`, commit `1fba0d4`.
- **Thông báo lỗi:** trang **Events** của dịch vụ trên Render: `Deploy failed for 1fba0d4 … Ran out of memory (used over 8GB) while building your code.` (2 lần, 9:48 và 10:05).
- **Dấu hiệu:** app vẫn hiện giao diện cũ, vì build lỗi thì Render giữ bản cũ đang chạy (lúc đó là `00a8691`).
- **Cách xem:** `dashboard.render.com` → bấm vào dịch vụ → menu trái **Events** → dòng **Deploy failed** → bấm vào để xem log build.
- **Nguyên nhân:** lệnh `cargo leptos build --release` biên dịch cùng lúc phần server và phần giao diện WASM. Phần WASM dùng `lto = true` và `codegen-units = 1` (`Cargo.toml`, mục `[profile.wasm-release]`), tốn rất nhiều bộ nhớ. `CARGO_BUILD_JOBS=1` trong `Dockerfile` không đủ để giảm.
- **Đã thử:**
  1. Kiểm tra log server trên Render: thấy dòng `Cấu hình bảo mật: SecurityConfig { hsts: … }`, chứng tỏ bản đang chạy là code cũ (trước TASK-219), chưa phải bản mới.
- **Cách sửa (đã được):** trong `Cargo.toml`, mục `[profile.wasm-release]`, đổi 2 dòng:
  ```
  lto = true          →   lto = "thin"
  codegen-units = 1   →   codegen-units = 16
  ```
  Commit `efe2e97` trên `techvvk2025/technical`. Push lên `main`, Render build lại thành công.
- **Ảnh hưởng phụ:** file WASM có thể lớn hơn một chút.
- **Nếu tái diễn:** cách tiếp theo là build ở GitHub Actions rồi để Render chạy image đã build sẵn, hoặc tách build server và WASM chạy lần lượt (chưa làm).

### L002. `fatal: not a git repository` và thư mục bị lồng `E:\technical-dev\technical-dev` — Đã xong (người dùng xác nhận 19/12/2026)

- **Ngày:** 19/12/2026
- **Nơi xảy ra:** PowerShell trên máy, Bước 2.3 trong `docs/quy-trinh-repo.md`.
- **Thông báo lỗi:** `fatal: not a git repository (or any of the parent directories): .git`
- **Nguyên nhân:** hướng dẫn cũ cho clone vào thư mục con tên `technical-dev` trong khi người dùng đã đứng ở `E:\technical-dev`, nên code nằm ở `E:\technical-dev\technical-dev`; lệnh `git` chạy ở `E:\technical-dev` (không phải thư mục code) nên báo lỗi.
- **Cách kiểm tra:** chạy `Get-Location` để xem đang đứng ở đâu, `dir` để xem trong thư mục có gì.
- **Cách sửa:** giữ thư mục chính `E:\technical-dev`, chỉ xóa thư mục con bị lồng (lúc đó chỉ chứa bản clone vừa tải), rồi tải code vào ngay thư mục chính bằng dấu chấm `.` (Bước 2.3, Trường hợp A). Từng lệnh trong PowerShell:

  Lệnh 1:
  ```
  cd E:\technical-dev
  ```

  Lệnh 2:
  ```
  Remove-Item -Recurse -Force E:\technical-dev\technical-dev
  ```

  Lệnh 3:
  ```
  git clone https://techvvk2025@github.com/techvvk2025/technical-dev.git .
  ```

  Lệnh 4:
  ```
  git remote add deploy https://techvvk2025@github.com/techvvk2025/technical.git
  ```

  Lệnh 5:
  ```
  git remote -v
  ```

### L003. Trang Cài đặt báo "Ứng dụng gặp lỗi hoặc vừa được cập nhật" sau khi thêm mục C. Database — Đã xong (người dùng xác nhận 19/12/2026)

- **Ngày:** 19/12/2026
- **Nơi xảy ra:** nhánh `quan-tri-database` (repo `technical-dev`), chạy thử trên máy: Quản trị › Nguồn dữ liệu › ô **Cài đặt** (`/settings?tab=sources&o=cai-dat`). Chưa vào `main`, chưa lên Render.
- **Dấu hiệu:** trang hiện đủ bảng nhưng thanh đen dưới cùng báo "Ứng dụng gặp lỗi hoặc vừa được cập nhật. Tải lại trang"; bấm nút không có tác dụng.
- **Thông báo lỗi:** trình duyệt (F12 → tab **Console**): `A hydration error occurred while trying to hydrate an element defined at src/components/settings/nguon_du_lieu/cai_dat/muc.rs:31:58` rồi `Unrecoverable hydration error`.
- **Cách kiểm tra:** build bản `main` (chưa có mục C) chạy cùng database → không lỗi; bản có mục C → lỗi. Vậy lỗi do code mục C.
- **Nguyên nhân:** danh sách database (`Resource`) được tạo bên trong `CaiDatPanel`. Máy chủ và trình duyệt đánh số các `Resource` theo thứ tự tạo; tạo muộn trong ô Cài đặt làm số thứ tự hai bên lệch nhau, trình duyệt không khớp được trang máy chủ gửi về.
- **Cách sửa (đã được, kiểm bằng trình duyệt thật):** tạo danh sách database trong `DataSourcesPanel` (`src/components/settings/nguon_du_lieu/mod.rs`), ngay sau dòng tạo khóa Google (`KeysCtx`), và chỉ gọi máy chủ khi đang ở ô Cài đặt. `CaiDatPanel` chỉ lấy lại bằng `expect_context::<DbCtx>()`.
- **Bài học:** `Resource` dùng chung cho cả trang Nguồn dữ liệu thì tạo ở `DataSourcesPanel`, không tạo trong ô con.

### L004. Ô Lịch tiệc báo "Ứng dụng gặp lỗi hoặc vừa được cập nhật" — Đã xong (người dùng xác nhận 19/12/2026: bản web thật không có lỗi này)

- **Ngày phát hiện:** 19/12/2026, khi chạy thử nhánh `quan-tri-database` trên máy với database thử.
- **Nơi xảy ra:** Quản trị › Nguồn dữ liệu › ô **Lịch tiệc** (`/settings?tab=sources&o=lich-tiec`).
- **Thông báo lỗi:** F12 → tab **Console**: `A hydration error occurred while trying to hydrate an element defined at src/event_visual/settings.rs:87:10` rồi `Unrecoverable hydration error`.
- **Cách kiểm tra:** build bản `main` (commit `17c86c3`, chưa có mục C) chạy với cùng database thử → vẫn lỗi. Vậy lỗi có sẵn, không do nhánh `quan-tri-database`.
- **Chưa biết:** lỗi có xảy ra trên bản web thật không (database thử chưa cấu hình mail, chưa có dữ liệu tiệc). Cần người dùng mở ô Lịch tiệc trên bản web, bấm F12 → Console, chụp màn hình gửi lại.
- **Cách sửa:** chưa làm; chờ người dùng đồng ý.
- **Kết luận (19/12/2026):** người dùng kiểm trên bản web thật, không thấy lỗi. Không sửa code. Lỗi chỉ thấy khi chạy với database thử còn trống; nếu sau này gặp lại thì mở lại mục này.

### L005. Điện thoại: bấm "MỞ TOÀN MÀN HÌNH ↗" ở chi tiết tiệc (phiếu BEO) không có nút tắt, phải thoát ứng dụng — Đã sửa hẳn (trình xem file riêng của app), chờ người dùng xác nhận

- **Ngày ghi:** 19/12/2026, người dùng báo trên bản chạy chính.
- **Nơi xảy ra:** Lịch tiệc › chi tiết tiệc › khung xem phiếu BEO › nút "MỞ TOÀN MÀN HÌNH ↗" (`src/event_visual/giao_dien/xem_pdf.rs:66`).
- **Đã kiểm trong code:** nút là link `<a href=/events/{id}/pdf target="_blank">`, mở thẳng file PDF ở cửa sổ mới; trang đó là PDF gốc nên không có nút quay lại hay nút đóng của app.
- [Suy luận] Khi mở app trong trình duyệt của Zalo/Facebook hoặc từ biểu tượng ngoài màn hình chính, cửa sổ mới có thể che hẳn app, người dùng không thấy đường quay lại. Chưa thử trên điện thoại thật.
- **Không liên quan L004** (L004 là lỗi hydrate ở ô Lịch tiệc trong Quản trị).
- **Cần người dùng:** mở app trên điện thoại bằng cách nào (trình duyệt Chrome/Safari, trong Zalo, hay biểu tượng ngoài màn hình chính) và ảnh chụp màn hình lúc bị kẹt.
- **Người dùng cho biết (19/12/2026):** chỉ một số điện thoại mở toàn màn hình thì không có nút thoát.
- **Cách sửa tạm (người dùng yêu cầu 19/12/2026):** ẩn nút "MỞ TOÀN MÀN HÌNH ↗" khi màn hình hẹp hơn 768px (class `max-md:hidden!` ở `xem_pdf.rs`). Máy tính vẫn có nút. Điện thoại còn "« QUAY LẠI CHI TIẾT TIỆC" và "TẢI PDF ⬇". Đã kiểm bằng trình duyệt: rộng 1280px nút hiện, rộng 390px nút ẩn.
- **Chưa sửa theo:** dòng chữ dưới khung PDF vẫn ghi "bấm MỞ TOÀN MÀN HÌNH hoặc TẢI PDF" (chờ người dùng quyết định).
- **Cách sửa hẳn (người dùng chọn b ngày 21/12/2026: app tự làm trình xem; nhánh `trinh-xem-file`):** bỏ nút "MỞ TOÀN MÀN HÌNH ↗" và khung iframe ở Lịch tiệc và Hồ sơ kỹ thuật. Xem phiếu BEO / layout mở trình xem TOÀN MÀN HÌNH của app (pdf.js để sẵn trong `public/xem/`), thanh trên chỉ có "✕ Đóng" (về chi tiết tiệc) và tên file; nút quay lại của điện thoại cũng về chi tiết tiệc. Chi tiết ở mục 9m.
- **Đề xuất của người dùng (chưa làm, chưa có trên bản điện thoại):** trên điện thoại luôn giữ dòng tiêu đề của nội dung đang xem (khi đó mới mở lại nút toàn màn hình). Cần hỏi kỹ và được duyệt trước khi viết.

### L006. Chạy bản local báo "Không kết nối được database: error with configuration: Thiếu biến môi trường DATABASE_URL" — Đang sửa (chờ người dùng thử)

- **Ngày ghi:** 19/12/2026, khi người dùng chạy bản local ở `E:\technical-dev` sau khi merge `quan-tri-database` vào `main`.
- **Thông báo do code nào in ra:** `src/server/db.rs:17`, khi không tìm thấy biến `DATABASE_URL`.
- **Cách app đọc biến (đã kiểm trong code):** `src/main.rs:26` gọi `dotenvy::dotenv()`, đọc file `.env` ở thư mục đang chạy lệnh (hoặc thư mục cha). File `.env` nằm trong `.gitignore`, nên `git clone` và `git pull` không tải nó về.
- [Suy luận] Nguyên nhân: thư mục `E:\technical-dev` chưa có file `.env`, hoặc app được chạy từ thư mục khác.
- **Cách sửa đang hướng dẫn:** kiểm tra `Test-Path .env`; nếu chưa có thì `Copy-Item .env.example .env`, mở bằng `notepad .env`, điền `DATABASE_URL` (Neon branch riêng cho máy cá nhân), `ADMIN_USERNAME` trùng tài khoản admin muốn làm admin gốc, rồi chạy lại app trong `E:\technical-dev`.

### L007. Chuyển dữ liệu: biên dịch báo "lifetime bound not satisfied" khi `tokio::spawn` việc chuyển — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 19/12/2026, nhánh `chuyen-du-lieu`, khi viết `src/server/databases/transfer.rs`.
- **Thông báo lỗi:** `error: lifetime bound not satisfied … this is a known limitation that will be removed in the future (see issue #100013)` tại dòng `tokio::spawn(...)`.
- **Nguyên nhân (đã kiểm bằng cách bọc từng hàm):** trình biên dịch không chứng minh được `Send` qua các future lồng nhau có `&mut Transaction`; chỗ gây lỗi là `sqlx::raw_sql(stmt).execute(&mut *tx)` trong vòng lặp tạo bảng.
- **Cách sửa:** các hàm phụ nhận `&mut PgConnection` thay cho `&mut Transaction`; tạo bảng bằng `sqlx::query(&stmt).persistent(false)`; bọc các future bằng `sendable(...)` (`Box::pin` kèm `Send`).

### L008. Chuyển dữ liệu: "Thử lại" xong mà màn hình vẫn đọc lần chuyển lỗi trước — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 19/12/2026, test `existing_table_on_target_is_never_dropped`.
- **Hiện tượng:** hai lần chuyển bấm liền nhau có cùng `started_at` (test chạy rất nhanh), nên "lần mới nhất" sắp theo `started_at` chọn nhầm lần cũ.
- **Cách sửa:** thêm cột `n` (số tăng dần) vào `data_transfers` (migration 0033 chưa lên main nên sửa thẳng), sắp theo `n`.

### L009. Mục D: Console báo "reading a resource in `hydrate` mode outside a <Suspense/>" — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 19/12/2026, chạy thử Playwright trên nhánh `chuyen-du-lieu`.
- **Nơi:** bộ hẹn giờ 3 giây của mục D (đọc lại danh sách khi có nhóm đang chuyển) đọc thẳng Resource danh sách nhóm.
- **Cách sửa:** trong `<Transition>` ghi "có nhóm đang chuyển" vào một signal; bộ hẹn giờ chỉ đọc signal. Khi việc chuyển kết thúc thì nạp lại cả mục C (chip "(bản cũ)"). Chạy lại: Console không còn lỗi.

### L010. CHECKS-CC-DC: docs gộp vào nhánh code là bản cũ — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 19/12/2026, nhánh `checks-cc-dc`.
- **Hiện tượng:** `docs/giao-dien/lich-tiec.md` trên nhánh thiếu các mục đã chốt (1a, mẫu ID, ô BEO, bảng sảnh, lựa chọn trước khi code).
- **Cách sửa:** lấy file từ nhánh `check-thiet-bi` (`git checkout check-thiet-bi -- docs/giao-dien/lich-tiec.md`), kiểm phần khác chỉ thêm dòng, không mất dòng nào.

### L011. CHECKS-CC-DC: crate chính không có `regex` — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 19/12/2026, khi viết đọc "N LINE(S)" trong `tinh.rs`.
- **Thông báo lỗi:** `unresolved import regex`.
- **Cách sửa:** tự tách chữ (tìm "LINE", lấy số đứng ngay trước), không thêm thư viện.

### L012. CHECKS-CC-DC: test dùng `unwrap_err` báo thiếu `Debug` — Đã sửa, chờ người dùng xác nhận

- **Thông báo lỗi:** `Doi doesn't implement Debug` (kiểu ghi thay đổi trong `du_lieu.rs`).
- **Cách sửa:** thêm `#[derive(Debug)]`.

### L013. CHECKS-CC-DC: menu con LỊCH TIỆC sai kích thước mảng — Đã sửa, chờ người dùng xác nhận

- **Thông báo lỗi:** `expected an array with a size of 2, found one with a size of 3` (`EVENTS_SUB` trong `src/components/nav.rs`).
- **Cách sửa:** đổi kiểu thành `[SubItem; 3]`, sửa test menu.

### L014. CHECKS-CC-DC: đĩa đầy khi chạy toàn bộ test — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 19/12/2026, máy thử (không phải Render).
- **Thông báo lỗi:** `LLVM ERROR: IO failure on output stream: No space left on device`.
- **Cách sửa:** xóa `target/debug/incremental` (6,4 GB, chỉ là bộ nhớ đệm biên dịch), chạy lại với `CARGO_INCREMENTAL=0`.

### L015. CHECKS-CC-DC: test cách ly gói Lịch tiệc (`tests/lich_tiec_isolation.rs`) báo 2 lỗi — Đã sửa, chờ người dùng xác nhận

- **Lỗi 1:** `tests/security_audit.rs` ghi nguyên chữ `crate::event_visual::server::ccdc::`, bị coi là đi cửa sau vào gói. **Sửa:** ghép chuỗi bằng `format!`.
- **Lỗi 2:** `server/ccdc/pg_tests.rs` gọi `crate::api::databases` (không nằm trong danh sách được dùng). **Sửa:** thêm `group_migrations::run_bundled_on(pool, mã nhóm)` và gọi hàm này.
- Chạy lại toàn bộ test: đạt.

### L016. CHECKS-CC-DC: app thử không khởi động vì mật khẩu admin dễ đoán — Đã sửa, chờ người dùng xác nhận

- **Nơi:** chạy app thử trên Postgres thử (cổng 5433).
- **Nguyên nhân:** app từ chối `ADMIN_PASSWORD` quá ngắn/dễ đoán (đúng thiết kế).
- **Cách sửa:** dùng mật khẩu thử dài hơn (chỉ trong script chạy thử, không đưa vào repo).

### L017. CHECKS-CC-DC: ô chọn tiệc và ô Bộ phận hiện sai (chữ xếp dọc, giãn chữ, nhãn nổi) — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 19/12/2026, ảnh chụp Playwright thẻ 1.
- **Nguyên nhân:** `public/event-visual.css` đặt kiểu chung `.event-visual label` (cột dọc, giãn chữ) và `input, select` (viền, đệm, rộng tối thiểu 190px). File này không nằm trong lớp (layer) nên luôn thắng class Tailwind.
- **Cách sửa:** bọc trang trong `.ccdc`, thêm quy tắc `revert-layer` cho các thuộc tính đó để lấy lại class Tailwind. Chụp lại: hàng chip và ô Bộ phận đúng bản vẽ.

### L018. Chi tiết tiệc trên điện thoại: tên tiệc không giữ ở đầu màn hình khi cuộn — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 20/12/2026, người dùng báo kèm ảnh chụp điện thoại.
- **Nguyên nhân:** trang Chi tiết tiệc chưa có phần đầu cố định; nút Mô phỏng sân khấu nằm trong mục Kỹ thuật ở dưới.
- **Cách sửa:** thêm khối đầu trang riêng cho điện thoại (`ev-phone-head`, `position: sticky; top: 0`, chừa vùng tai thỏ bằng `env(safe-area-inset-top)`): tên tiệc; quay lại · thứ ngày buổi; hàng nút BEO, Mô phỏng sân khấu, Layout. Dưới 768px ẩn phần đầu cũ và nút Mô phỏng trong mục Kỹ thuật. Không đổi đường dẫn, điều kiện hiện nút. Chụp Playwright (iPhone 13): đầu trang và khi cuộn đều giữ 3 hàng; máy tính không đổi. Toàn bộ test: 618 đạt, 0 lỗi.
- **Lỗi phụ khi chạy test:** đĩa đầy ("No space left on device"). Sửa: xóa thư mục `target/*/incremental`, chạy lại với `CARGO_INCREMENTAL=0`.

### L019. Lịch sử bảo trì: Người theo dõi đã có ngoại lệ "Luôn hiện" vẫn không thêm được lần bảo trì — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 20/12/2026, người dùng báo.
- **Nguyên nhân (đã đọc code):** tính năng "Thêm lần bảo trì" (`maintenance.history_add`) có mức tối thiểu `min_role = EDITOR` (`src/apps.rs`). Ngoại lệ "Luôn hiện" chỉ mở lớp công tắc ngoài; lớp trong vẫn chặn: nút Thêm chỉ hiện khi người dùng là Người quản trị trở lên (`can_add_history`, `src/pages/bao_tri/lich_su/mod.rs`), và hàm `add_history_entry`, `history_device_options`, `delete_history_entry` gọi `require_editor()` (`src/api/history.rs`). Theo thiết kế ghi ở mục 1 read.md: "ngoại lệ không vượt qua được mức đó". Hộp Ngoại lệ ở Cài đặt ứng dụng vẫn cho chọn Người theo dõi mà không báo gì.
- **Cách sửa (người dùng chọn c, 20/12/2026):** chỉ mở **Thêm**, không mở Xóa.
  - `src/server/apps.rs`: thêm `EXCEPTION_ABOVE_ROLE = ["maintenance.history_add"]` và `exception_above_role` (đúng tính năng trong danh sách, `min_role = EDITOR`, có Luôn hiện, app và tính năng đang bật).
  - `src/api/auth.rs`: thêm `require_editor_or_exception(khóa)`; Người quản trị trở lên qua như cũ, Người theo dõi chỉ qua khi `exception_above_role` đúng.
  - `src/api/history.rs`: `add_history_entry`, `history_device_options` dùng hàm mới với khóa `maintenance.history_add`; `delete_history_entry` giữ `require_editor`.
  - `src/pages/bao_tri/lich_su/mod.rs`: nút Thêm hiện theo khóa tính năng (Người theo dõi chỉ có khóa này khi có ngoại lệ).
  - Test: `exception_above_role_only_for_history_add` (có/không ngoại lệ, Luôn ẩn, Xóa không mở, tính năng hoặc app tắt); `tests/security_audit.rs` thêm nhóm `EDITOR_OR_EXCEPTION` và test `exception_above_role_stays_narrow` (chỉ đúng 1 tính năng, chỉ 2 hàm dùng). Toàn bộ test: 620 đạt, 0 lỗi. Chưa thử bằng tài khoản Người theo dõi trên app thật.
  - Lỗi phụ khi chạy test: Postgres thử bị tắt giữa chừng, 17 test cần database báo lỗi kết nối. Sửa: bật lại Postgres, chạy lại toàn bộ.
- **23/12/2026:** cách c đã được thay bằng cách ở L041 (tick được cho cả vai trò Người theo dõi); `EXCEPTION_ABOVE_ROLE` không còn trong code.

### L020. Phần 2: chuyển Danh sách thiết bị và Phiếu yêu cầu sang database phụ lỗi ở bước chép — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 20/12/2026, khi chạy test mới `phan2_tests.rs` trên Postgres thử (chưa xảy ra trên Render vì 2 nhóm này trước đây chưa chuyển được).
- **Hiện tượng:** lượt chuyển báo "Không có database này trên máy chủ (sai tên database)." ở bước `copy`. Câu báo sai nguyên nhân: `probe::error_text` gộp mọi lỗi "does not exist" vào câu này. Log Postgres cho nguyên nhân thật: (1) `operator class "gin_trgm_ops" does not exist` — chỉ mục tìm kiếm của `equipment` cần extension `pg_trgm`, database đích chưa có; (2) `relation "facility_repair_code_seq" does not exist` — giá trị mặc định của mã phiếu dùng một sequence không thuộc cột nào, app chỉ chép sequence thuộc cột.
- **Cách sửa:** `transfer.rs::schema_sql` chép thêm `CREATE EXTENSION IF NOT EXISTS` cho extension mà chỉ mục của nhóm cần, và `CREATE SEQUENCE IF NOT EXISTS` + `setval` đúng giá trị nguồn cho sequence do giá trị mặc định dùng (lúc này nhóm đã khóa ghi nên giá trị không đổi). Test kiểm mã phiếu chạy tiếp ở database mới. Toàn bộ test lần 1: 623 đạt, 0 lỗi.
- **Còn mở:** câu báo "sai tên database" vẫn gộp mọi lỗi "does not exist" (chưa sửa, ngoài phạm vi). Neon/Render cần quyền tạo extension `pg_trgm` trên database phụ: [Chưa xác minh] trên Render.

### L021. Phần 2: 2 test cũ báo lỗi sau khi mở chuyển 4 nhóm — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 20/12/2026.
- **Hiện tượng:** `transfer_tests::move_tiec_there_and_back` chờ câu từ chối "khóa ngoại" khi chuyển `thiet_bi`; `bundled_files_are_well_formed` đòi file 0001 của nhóm khác `tiec`, `ho_so` phải tạo bảng.
- **Nguyên nhân:** test viết theo quy định cũ (4 nhóm chưa chuyển được, chỉ `tiec`, `ho_so` có 0001 chỉ chú thích).
- **Cách sửa:** test từ chối dùng nhóm Hệ thống ("Luôn ở database chính"); file 0001 chỉ chú thích cho mọi nhóm trừ `kho_cc_dc`.
- **Ghi thêm:** chạy riêng (lọc tên) `group_migrations_tests` báo "Database chưa được khởi tạo (thiếu init_pool)" vì `routing::writer` cần pool chung do test khác khởi tạo trước. Có từ trước Phần 2, chạy toàn bộ thì đạt. Chưa sửa.

### L022. CHECKS-CC-DC: nhãn "Sự kiện" ở ô chọn tiệc xuống 2 dòng — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 20/12/2026, ảnh chụp Playwright thẻ 1 (máy tính 1400px).
- **Hiện tượng:** chữ "Sự kiện" bên trái ô thả xuống bị ngắt thành "Sự / kiện" vì ô chọn tiệc dài chiếm chỗ.
- **Cách sửa:** thêm `whitespace-nowrap` cho nhãn. Chụp lại: một dòng.
- **Ghi thêm:** người dùng báo "ô ngày chưa chọn được". [Chưa xác minh] nguyên nhân trên máy người dùng: trên Chrome máy tính, bấm vào phần chữ của ô `date` trong suốt không tự mở lịch (chỉ biểu tượng lịch mở). Cách sửa: bấm vào ô gọi `showPicker()`. Playwright: bấm ô thì lịch mở; chọn 23/12 thì trang đổi sang ngày 23/12.

### L023. Render: MAINTENANCE REQUIRED tự đồng bộ bị Google trả 403 "The caller does not have permission" — Đang tìm nguyên nhân, chờ người dùng kiểm tra

- **Ngày ghi:** 20/12/2026, log Render người dùng gửi (12:37–13:30 UTC, khoảng 2 phút một lần).
- **Hiện tượng:** `sua_chua::server::google: Google trả 403 Forbidden … PERMISSION_DENIED` lặp lại theo lịch tự đồng bộ của MAINTENANCE REQUIRED.
- **Nguyên nhân [Suy luận]:** email khóa Google (Service Account) mà ứng dụng MAINTENANCE REQUIRED đang dùng chưa được chia sẻ quyền trên Sheet hoặc thư mục ảnh Drive đã đặt ở Cài đặt Google của Sửa chữa. Code phân loại lỗi này là "chưa chia sẻ" (`google.rs::classify`, 403 + PERMISSION_DENIED). Chưa biết lỗi do Sheet hay thư mục Drive.
- **Cách sửa (người dùng làm):** chia sẻ Sheet và thư mục ảnh cho email của khóa đang gán cho MAINTENANCE REQUIRED (tab Cài đặt, mục A/B), quyền Người chỉnh sửa. Không phải sửa code.
- **Ghi thêm:** không thấy phần Phần 2 sửa `sua_chua/server/google.rs`; [Chưa xác minh] lỗi có từ trước bản `ed2fbc1` hay không.
- **Lần 2 (20/12/2026, log 14:14–15:08 UTC):** người dùng gửi log mới, cả 403 và L024 vẫn còn; chưa rõ đã làm bước chia sẻ chưa. Đọc code: lỗi lặp khoảng 2 phút vì `sync.rs` thử lại sau `RETRY_AFTER_FAILURE` = 120 giây khi lượt trước lỗi và còn việc chờ (dòng `sheet_dirty` hoặc ảnh chờ tải lên Drive) hoặc đã bật tự đồng bộ. Log không ghi lỗi ở Sheet hay Drive; câu báo đầy đủ (phân biệt Sheets/Drive, kèm email tài khoản dịch vụ thật đang dùng) lưu ở `last_sync_message`, hiện trong khung "Sửa chữa: Google Sheet và thư mục ảnh" (Nguồn dữ liệu, MAINTENANCE REQUIRED) và ở dòng Phiếu yêu cầu mục D. Hướng dẫn người dùng đọc câu này để biết chia sẻ file nào.

### L024. Render: log "you don't own a lock of type ExclusiveLock" — Đang tìm nguyên nhân, chờ người dùng kiểm tra

- **Ngày ghi:** 20/12/2026, log Render người dùng gửi; xuất hiện ngay sau một số lượt tự đồng bộ.
- **Hiện tượng:** `sqlx::postgres::notice: you don't own a lock of type ExclusiveLock` — Postgres báo khi `pg_advisory_unlock` chạy mà phiên kết nối không giữ khóa.
- **Code:** `src/server/scheduler.rs::tick` lấy `pg_try_advisory_lock` rồi `pg_advisory_unlock` trên cùng một kết nối. Phần 2 không đổi đoạn này.
- **Nguyên nhân [Suy luận]:** `DATABASE_URL` trên Render dùng chuỗi Neon có `-pooler` (PgBouncer chế độ transaction): hai câu lệnh trên cùng một kết nối của app có thể đi qua hai phiên Postgres khác nhau, nên khóa lấy ở phiên này, mở ở phiên khác. README B/A3 mục 6 đã khuyên dùng chuỗi kết nối trực tiếp vì lý do này.
- **Ảnh hưởng [Suy luận]:** chỉ là cảnh báo; khóa không còn giữ đúng tác dụng chống chạy trùng lượt đồng bộ. Render gói free chạy một máy nên rủi ro chạy trùng thấp. Khóa bị bỏ lại ở phiên khác có thể làm lượt sau bỏ qua (chờ 60 giây).
- **Cách sửa:** người dùng kiểm tra `DATABASE_URL` trên Render có chữ `-pooler` không (không dán chuỗi vào chat). Nếu có: đổi sang chuỗi trực tiếp (bỏ `-pooler` trong tên máy chủ). Nếu không có: báo lại để tìm nguyên nhân khác.

### L025. CHECKS-CC-DC: báo "Bộ phận còn thiếu: KT, Kỹ Thuật" dù đã nhập tiêu chuẩn cho Kỹ Thuật — Đã sửa nguyên nhân 1 (chọn a), chờ người dùng xác nhận

- **Ngày ghi:** 21/12/2026, ảnh người dùng gửi (thẻ 1 CHECKS-CC-DC trên Render).
- **Hiện tượng:** dòng thông báo ghi "Bộ phận còn thiếu: KT, Kỹ Thuật (chưa có loại sự kiện này; BEO chưa có số khách)".
- **Nguyên nhân 1 (mã KT):** `migrations_nhom/kho_cc_dc/0001_tao_bang.sql` dòng 66–71 tạo sẵn 4 dòng tấm sân khấu / catwalk với `bo_phan = 'KT'` viết cứng (lấy theo ví dụ "Kỹ thuật = KT" ở `docs/giao-dien/lich-tiec.md` dòng 177). Trên Render bộ phận Kỹ Thuật có mã khác "KT", nên app coi "KT" là một bộ phận riêng (không có tên → hiện nguyên mã) chưa có dòng tiêu chuẩn → "chưa có loại sự kiện này". Code tính: `src/event_visual/server/ccdc/mod.rs` dòng 100–106 lấy danh sách bộ phận từ cột `bo_phan` của thiết bị; `tinh.rs::tim_dong` so `bo_phan` đúng từng chữ.
- **Nguyên nhân 2 (số khách):** cột `guests_guaranteed`, `guests_reserve` (`migrations_nhom/tiec/0002`) trống với BEO quét trước bản CHECKS-CC-DC. Cách sửa: quét lại mail từ ngày cần (người dùng làm).
- **Cách sửa nguyên nhân 1:** chờ người dùng chọn.
- **Đã sửa (người dùng chọn a, 21/12/2026; nhánh `ccdc-cai-dat-code`):** `src/event_visual/server/ccdc/bo_phan_kt.rs` chạy lúc khởi động ngay sau bản cập nhật theo nhóm (`src/main.rs`, qua cửa mới `event_visual::khoi_dong`): còn dòng tấm sân khấu / catwalk có `bo_phan = 'KT'` thì tìm bộ phận đang dùng có tên "Kỹ thuật" (bỏ dấu, không phân biệt hoa thường); đúng một bộ phận thì đổi 4 dòng sang mã đó và ghi Nhật ký thay đổi; không có hoặc nhiều hơn một thì không đổi, dòng nhóm "Kho CC-DC cho sự kiện" ở mục D hiện câu "⚠ CHECKS-CC-DC: chưa đổi mã bộ phận…" (`checks::set_note`, trường `update_note`). Không dùng file SQL trong `migrations_nhom/kho_cc_dc/` vì bảng bộ phận ở database chính còn nhóm có thể ở database riêng. Test `bo_phan_kt::tests::chon_dung_mot_bo_phan_ky_thuat`, `ccdc::pg_tests::doi_ma_kt_sang_bo_phan_ky_thuat`.

### L026. Lịch tiệc: khung Phiếu BEO báo "technical-vo-van-kiet.onrender.com đã từ chối kết nối" — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 21/12/2026, ảnh người dùng gửi (trang xem Phiếu BEO, tiệc 27/12/2026).
- **Hiện tượng:** khung PDF trong trang không hiện, trình duyệt báo "đã từ chối kết nối".
- **Nguyên nhân (đọc code):** `src/event_visual/server/events.rs` — `pdf_handler` (dòng ~169) và `layout_pdf_handler` (dòng ~200) đọc `events.pdf`, `event_layouts.pdf` bằng `State(pool)` = database chính, không qua `super::pool()` (database đang giữ nhóm Tiệc). Khi nhóm Tiệc ở database phụ (hoặc bản cũ trên database chính đã xóa), câu đọc trả 404/500. `src/server/security.rs` dòng 255 chỉ nới tiêu đề cho phép nhúng khi phản hồi thành công; phản hồi lỗi giữ `x-frame-options: DENY`, nên khung hiện "từ chối kết nối" thay vì câu lỗi. [Chưa xác minh] nhóm Tiệc trên Render đang ở database nào.
- **Cách sửa đề xuất:** hai hàm đọc qua `super::pool()`; thêm test PDF đọc được khi nhóm Tiệc ở database phụ. Chờ người dùng đồng ý.
- **Cách sửa (người dùng chọn b, 21/12/2026; nhánh `pdf-doc-dung-database`):** `read_pdf`, `read_layout_pdf` đọc ở `routing::pool_or("tiec", main)`; phản hồi lỗi là câu chữ thường ("Không tìm thấy PDF của tiệc này." / "Không tìm thấy file layout của tiệc này." / "Phiên đăng nhập đã hết. Tải lại trang để đăng nhập lại." / "Không đọc được PDF. Thử lại sau ít phút."); `security.rs` nới tiêu đề nhúng cùng origin cho mọi phản hồi của đường dẫn PDF (cả lỗi) để khung hiện câu báo. Test: `transfer_tests::move_tiec_there_and_back` đọc layout qua database đích sau khi bảng trên database chính đã xóa. Toàn bộ test 625 đạt, 0 lỗi, 4 bỏ qua; kiểm wasm không lỗi.

### L027. Ngoại lệ "Thêm lần bảo trì": lưu Luôn hiện cho Người theo dõi bị từ chối — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 21/12/2026, ảnh người dùng gửi (hộp "Ngoại lệ: Thêm lần bảo trì", chọn một Người theo dõi, Luôn hiện, bấm Lưu ngoại lệ).
- **Hiện tượng:** báo "Chức năng này trong code chỉ dành cho vai trò từ Người quản trị trở lên; ngoại lệ không mở rộng hơn mức đó. Hãy nâng vai trò của … trước."
- **Nguyên nhân:** khi sửa L019 (20/12/2026) đã cho Người theo dõi có ngoại lệ dùng được Thêm lần bảo trì (`server/apps.rs` `EXCEPTION_ABOVE_ROLE`, `api/auth.rs` `require_editor_or_exception`), nhưng **bỏ sót chỗ lưu ngoại lệ**: `src/server/feature_scope.rs` `set_override` vẫn chặn "Luôn hiện" khi vai trò dưới `min_role`. Vì vậy ngoại lệ không lưu được; L019 chưa dùng được thật. Test L019 chỉ kiểm phần xét quyền, không kiểm phần lưu.
- **Cách sửa:** hàm `show_allowed` trong `feature_scope.rs`: cho lưu "Luôn hiện" dưới mức trong code chỉ với tính năng nằm trong `EXCEPTION_ABOVE_ROLE` có `min_role = EDITOR`; tính năng khác (kể cả Xóa lần bảo trì, tính năng chỉ Admin) vẫn chặn. Test `feature_scope::tests::show_above_role_only_for_listed_features`.

### L028. Render: log "Yêu cầu chậm", "time to acquire exceeded slow threshold", "ping on idle connection returned error … EOF" — Không phải lỗi (cảnh báo), chờ người dùng xác nhận

- **Ngày ghi:** 22/12/2026, log Render người dùng gửi (00:57–01:49 UTC).
- **Hiện tượng:** chỉ có dòng `WARN`/`INFO`, không có dòng `ERROR`; các yêu cầu đều trả kết quả (đồng bộ "lịch tiệc của sale": ok; `commit_sheet_sync` chạy xong).
  1. `ping on idle connection returned error … expected to read 5 bytes, got 0 bytes at EOF` (INFO): kết nối rỗi đã bị Neon cắt; `src/server/db.rs` ping kết nối rỗi ≥ 15 giây (`PING_IF_IDLE_SECS`), thấy hỏng thì bỏ và mở kết nối mới — đúng thiết kế.
  2. `acquired connection, but time to acquire exceeded slow threshold` 2,0–3,6 giây (WARN): mở kết nối mới tới Neon. [Suy luận] Neon gói miễn phí tắt compute sau ~5 phút rỗi (ghi chú trong `db.rs`); lần đầu sau khi rỗi phải chờ đánh thức. Các yêu cầu chậm 1–7 giây ngay sau đó cùng nguyên nhân.
  3. `commit_sheet_sync` 17 giây lần đầu: chép 1023 thiết bị (`INSERT INTO equipment … UNNEST` 1,08 giây; đọc lại 1,92 giây) rồi cập nhật bản sao `equipment_lookup`; các lần sau 3,9 rồi 1,5 giây.
  4. `relation "equipment_lookup…" already exists, skipping` (INFO): `src/server/databases/lookup.rs` chạy `CREATE TABLE/INDEX IF NOT EXISTS` mỗi lần cập nhật bản sao; Postgres chỉ báo đã có, không đổi gì.
- **Cách sửa:** không cần sửa code. Nếu muốn bớt chờ đánh thức thì phải đổi gói Neon (tắt tự nghỉ) — người dùng quyết.

### L029. Render build hết bộ nhớ (8 GB) lần 2 — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 22/12/2026, ảnh người dùng gửi (Render → Events, 8:53 sáng).
- **Thông báo lỗi:** `Deploy failed for ac55a36 … Ran out of memory (used over 8GB) while building your code.` Build chạy 14 phút 24 giây; Render giữ bản cũ `ed2fbc1`.
- **Thay đổi từ `ed2fbc1` đến `ac55a36`:** 49 commit; `Cargo.toml` thêm thư viện `calamine` (đọc Excel cho trình xem file); `Dockerfile` và `[profile.wasm-release]` không đổi.
- **Nguyên nhân [Suy luận]:** giống L001: `cargo leptos build --release` chạy song song hai lệnh biên dịch (server `ssr` và giao diện WASM); `CARGO_BUILD_JOBS=1` chỉ giới hạn trong từng lệnh, nên bộ nhớ hai bên cộng lại. Code lớn thêm nên vượt 8 GB.
- **Đang thử:** build lần lượt — biên dịch server trước bằng `cargo build --release`, rồi `cargo leptos build --release` (phần server đã có sẵn, chỉ còn WASM); đo bộ nhớ từng bước trên máy thử.
- **Đã đo (máy thử 16 GB, `CARGO_BUILD_JOBS=1`, bộ nhớ cao nhất cả máy):**
  1. `cargo leptos build --release` như Dockerfile: ~12,5 GB (server và WASM chạy song song).
  2. Build server trước rồi mới `cargo leptos build`: không giúp — cargo-leptos đặt biến `LEPTOS_*` khác nên build lại server.
  3. Chỉ server: ~8,7 GB; riêng lần biên dịch `src/lib.rs` (ssr) ~8,4 GB. `cargo check` cùng crate chỉ 2,6 GB → tốn ở bước dựng code (monomorphization), không ở bước đọc code.
  4. Bỏ `cdylib` khi build server: 8,4 GB; thêm `opt-level=2`, `codegen-units=64`: 8,3 GB → chỉnh profile không đủ.
  5. `RUSTFLAGS="--cfg erase_components"` (cờ có sẵn của Leptos 0.8, `leptos-0.8.23/Cargo.toml`): build đầy đủ như Dockerfile **~4,7 GB**, 25 phút, build thành công.
- **Bổ sung 24/12/2026:** app lớn thêm nên lại cần 5.913 MB. Người dùng yêu cầu tối đa 4 GB; tách app thành 3 khối dựng lần lượt, cao nhất 2.967 MB (`docs/quy-trinh-repo.md` mục 5.1). Chưa dựng trên Render.
- **Cách sửa:** `Dockerfile` thêm `ENV RUSTFLAGS="--cfg erase_components"` ngay sau `CARGO_BUILD_JOBS`. Không đổi code app.
- **Đã thử chạy bản build có cờ** (database thử): mở Trang chủ, Danh sách thiết bị, Lịch tiệc, CHECKS-CC-DC, Cài đặt — không có lỗi trên trình duyệt; nút "Hôm nay" ở Lịch tiệc bấm được (giao diện chạy bình thường). [Suy luận] Cờ đổi cách dựng giao diện bên trong (mọi thành phần thành `AnyView`), có thể chậm hơn rất ít khi chạy; chưa đo.
- **Người dùng kiểm tra:** đồng bộ lên `technical`, Render → Events → build xong "Live"; mở vài trang xem chạy bình thường.
- **Bài học (người dùng yêu cầu ghi, 22/12/2026):** tối ưu là hướng viết code ngay từ đầu, không đợi lỗi mới dùng: giữ cờ `erase_components`, đo bộ nhớ build mỗi phần code lớn trước khi merge. Ghi ở đầu `docs/quy-trinh-repo.md` và mục 5.1.

### L030. CHECKS-CC-DC: báo "BEO chưa có số khách" dù phiếu có ghi, và ô kết quả vẫn hiện "Đủ" — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 22/12/2026, ảnh người dùng gửi (tuần 21/12 – 27/12, 8 tiệc HAPPY WEDDING; một phiếu có 260 khách đảm bảo, 10 dự phòng).
- **Nguyên nhân [Suy luận, không xem được database của người dùng]:** phiếu quét trước khi app biết đọc số khách (`tiec/0002`) nên cột số khách trống; lần quét thường bỏ qua mail đã xử lý. Dựng lại ô khách theo ảnh thì code đọc ra 260 và 10.
- **Lỗi thứ hai (đọc code thấy):** tiệc chưa tính được bị coi là 0 nên ô kết quả ra "Đủ".
- **Cách sửa (người dùng đồng ý 22/12/2026):**
  1. Lúc khởi động, app chạy nền đọc lại PDF đã lưu (`events.pdf`) của phiếu có `beo_ban_doc` nhỏ hơn `beo_parser::BAN_DOC` (`server/doc_lai.rs`, `migrations_nhom/tiec/0005_ban_doc_beo.sql`): số khách, ô 13, 14, 16, 18, 20. Không quét mail, không đổi ô khác. Sau này đọc thêm ô BEO thì tăng `BAN_DOC`.
  2. Ô kết quả: thiếu → "-N" / "Thiếu N"; còn tiệc chưa tính được → "Chưa đủ dữ liệu"; còn lại "Đủ" (màn hình, trang in, Excel dùng chung `HangCcdc::o_ket_qua`). Câu báo đổi thành "App chưa đọc được số khách từ BEO".
  3. `guests_below`: tìm số tới hàng "THỰC ĐƠN" thay cho giới hạn 30 điểm (phiếu thật đã ở mức 29).
  4. Thử với 3 phiếu thật thấy một phiếu có ký tự 0x00 trong chữ, PostgreSQL từ chối lưu cả phiếu. `beo-parser/src/layout.rs` (`clean`) bỏ ký tự này. [Suy luận] Quét mail phiếu như vậy trước đây báo "lỗi khi lưu vào cơ sở dữ liệu".
- **Người dùng kiểm tra:** đồng bộ lên `technical`, chờ Live, mở CHECKS-CC-DC tuần 21/12 – 27/12: dòng báo thiếu số khách hết ở các phiếu có ghi số khách.

### L031. Nguồn Sửa chữa: đã nhập đủ link mà Kiểm tra kết nối vẫn báo "Chưa đặt Google Sheet" — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 22/12/2026.
- **Nguyên nhân (đọc code):** nút kiểm cấu hình đã lưu, không nhìn các ô đang nhập; nhập xong chưa bấm Lưu thì cấu hình đã lưu vẫn trống.
- **Cách sửa:** `suachua_settings_check(sheet, tab, folder)` nhận giá trị đang nhập, tách ID ở máy chủ, kiểm với Google, không tự lưu. Có thay đổi chưa lưu thì thêm dòng nhắc bấm Lưu. "Kiểm tra dữ liệu" khi chưa lưu chỉ nhắc Lưu. Sửa ô thì xóa kết quả cũ. Test: `kiem_tra_ket_noi_theo_o_dang_nhap`, `end2end/tests/cai-dat-sua-chua.spec.ts`.
- **Các nguồn khác:** Hồ sơ (`hoso_check`) cùng kiểu báo nhầm, đã sửa (dòng Bổ sung dưới). Bảo trì, Lịch tiệc không bị (đã gửi giá trị đang nhập).
- **Người dùng kiểm tra:** Quản trị › Nguồn dữ liệu › MAINTENANCE REQUIRED, dán link, bấm Kiểm tra kết nối trước khi Lưu.
- **Bổ sung 22/12/2026:** nguồn Hồ sơ kỹ thuật (`hoso_check`) bị cùng lỗi, sửa cùng cách: kiểm giá trị đang ghi trong ô, chưa lưu thì nhắc bấm Lưu. Test: `check_uses_what_is_typed_not_what_is_saved`.

### L032. Mở thẳng hoặc F5 trang nguồn Sửa chữa / Hồ sơ thì mọi nút không bấm được — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 22/12/2026, thấy khi thử tự động; bản cũ trước nhánh này cũng bị (đã chạy đối chiếu trang Sửa chữa).
- **Triệu chứng:** lỗi hydrate "expected a marker node" ở `src/sua_chua/settings.rs`, `src/ho_so/settings.rs`.
- **Nguyên nhân [Suy luận]:** `Resource` tạo bên trong khối đổi theo tab, thứ tự ở máy chủ và trình duyệt lệch nhau. Chuyển `Resource` ra ngoài thì hết lỗi.
- **Cách sửa:** trang Nguồn dữ liệu tạo `Resource` rồi truyền vào `SuaChuaSourcePanel`, `HoSoSourcePanel`.

### L033. Mở thẳng `/sua-chua?bao-hong=<id>` bị treo — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 22/12/2026, thấy khi thử tự động; không kiểm bản cũ có bị không.
- **Nguyên nhân:** máy chủ dựng luôn form báo sửa, form giữ ảnh bằng tín hiệu cục bộ, bị hủy ở luồng khác nên panic (`Dropped SendWrapper`).
- **Cách sửa:** chỉ mở form trên trình duyệt (`Effect` ở `giao_dien/danh_sach.rs`).

### L034. Đồng bộ Sửa chữa tự thêm cột vào Google Sheet của người dùng — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 22/12/2026, thấy khi soát lại bản merge.
- **Nguyên nhân (đọc code):** `sheet_stage` ghi thêm tiêu đề còn thiếu vào cuối hàng tiêu đề; mẫu 15 cột của bộ phận sẽ bị thêm 7 cột (MÃ YÊU CẦU, PHÂN LOẠI HẠNG MỤC, ĐỐI TƯỢNG, MÃ THIẾT BỊ, KHU VỰC, VỊ TRÍ CHI TIẾT, TRẠNG THÁI). Người dùng: "không được thêm cột ở sheet".
- **Cách sửa:** thiếu cột thì dừng, báo tên cột (`sheet_map::missing_message`), không đọc nhập, không ghi gì; yêu cầu vẫn trong app, chờ ghi. Kiểm tra kết nối / Kiểm tra dữ liệu báo cùng câu. Test: `thieu_cot_thi_khong_dung_vao_sheet`.
- **Người dùng chọn 1c (22/12/2026):** không thêm cột nào. 15 cột mẫu là đủ; không có MÃ YÊU CẦU thì app nhận dòng theo nội dung (`sheet_map::match_rows`, `docs/giao-dien/sua-chua.md` mục 4). Test: `sheet_khong_co_cot_ma_nhan_dong_theo_noi_dung`, `rows_are_matched_by_content`.
- **Bài học khi viết:** thêm bảng mới vào một nhóm dữ liệu làm `group_migrations` báo "thiếu bảng" và app không khởi động trên database đang chạy. Cần lưu thêm thì thêm **cột** trong `migrations_nhom/<nhóm>/`.

### L035. Mất mạng khi mở Lịch tiệc thì cả trang trắng, hiện câu tiếng Anh "error reaching server to call server function…" — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 23/12/2026 (người dùng gửi ảnh: điện thoại, 4G, `/events/week`).
- **Nguyên nhân (đọc code, dựng lại được trên app thử):** mỗi lần mở trang Lịch tiệc, khung trang hỏi lại máy chủ "ai đang đăng nhập" rồi mới vẽ menu; câu hỏi đó hỏng thì cả trang chỉ còn câu lỗi gốc của Leptos. Hồ sơ và MAINTENANCE REQUIRED giữ được menu nhưng cũng hiện câu tiếng Anh. Lúc 11:27 do rớt 4G hay do máy chủ khởi động lại thì **không xác minh được** (không có log).
- **Cách sửa:** Lịch tiệc dùng thông tin đăng nhập đã tải sẵn (`UserContext`), menu nằm ngoài phần chờ dữ liệu; mọi câu lỗi hiện qua `components::ui::err_text` (tiếng Việt); `public/xem/ket-noi.js` hiện thanh "Mất kết nối với máy chủ. Kiểm tra mạng rồi bấm Thử lại", 3 giây thử lại một lần, có mạng thì tự tải lại trang (tối đa 2 lần / phút; đang nhập dở hoặc đang mở hộp thoại thì không tự tải, chỉ nhắc).
- **Không tự gửi lại yêu cầu bị rớt:** lệnh lưu có thể đã tới máy chủ, gửi lại sẽ ghi hai lần.
- **Kiểm:** test `err_text`; cắt mạng ở 7 trang trên iPhone 13 giả lập (Lịch tuần, Lịch tháng, CHECKS-CC-DC, Hồ sơ, MAINTENANCE REQUIRED, Danh sách thiết bị, Điện).

### L036. Năng Lượng: phần trăm so với tháng trước không đúng ý, tên kỳ thiếu năm — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 23/12/2026 (người dùng báo).
- **Nguyên nhân (đọc code):** kỳ đang chạy chỉ so với cùng số ngày của kỳ kia. Đây là điểm tự chọn lúc viết code, chưa được duyệt. Kỳ cùng năm thì chỉ ghi "tháng 11".
- **Cách sửa:** `src/nang_luong/logic.rs`: so tổng kỳ này với tổng cả kỳ kia; tên kỳ luôn có năm. Test `thang_dang_chay_so_tong_voi_tong`.

### L037. Tổng quan Lịch tiệc không đổi theo tháng / quý / năm đang chọn — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 23/12/2026 (người dùng báo).
- **Nguyên nhân (đọc code):** chỉ một ô "Tháng N" theo kỳ; Hôm nay, 7 ngày tới, sân khấu và bảng luôn tính từ hôm nay; số đếm lấy từ Lịch tháng chứ không từ phiếu BEO của Lịch tuần.
- **Cách sửa:** `src/event_visual/server/tong_quan.rs` lấy phiếu BEO của đúng kỳ; Lịch tuần bỏ giới hạn ±30 ngày (trước đây chỉ là **ẩn**, không có code xoá phiếu). Test `so_lieu_dung_ky_dang_chon`.
- **Kèm theo:** xoá file BEO, layout của tiệc đã qua hơn 30 ngày (`don_file.rs`), test `chi_xoa_file_qua_cu_giu_thong_tin`.

### L038. Bấm Lưu phải chờ lâu mới đóng form — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 23/12/2026 (người dùng báo: "bấm lưu là xong ngay, việc đồng bộ chờ sau").
- **Nguyên nhân (đọc code):** (1) MAINTENANCE REQUIRED: form gửi từng ảnh một, mỗi ảnh máy chủ chờ Google Drive nhận xong (tối đa 25 giây) mới trả lời; (2) Hồ sơ và Hướng dẫn vận hành: chờ tải file lên Drive rồi ghi Sheet xong mới trả lời. Form Bảo trì, Danh sách thiết bị đã ghi Sheet ở phía sau từ trước.
- **Cách sửa:** máy chủ lưu vào database rồi trả lời ngay; bộ lập lịch đưa lên Google sau. Ảnh phiếu sửa gửi ở phía sau khi form đã đóng (`src/components/anh/hang_gui.rs`), có thông báo "Đang gửi ảnh i/n", rớt mạng thì tự gửi lại. Hồ sơ / Hướng dẫn: hàng chờ `ho_so_cho_ghi` (migration 0045, `src/ho_so/server/hang_cho.rs`), trang hiện dải "đang đưa lên Google Drive và Sheet", lỗi thì có nút Thử lại / Bỏ.
- **Giới hạn:** ảnh phiếu sửa đang gửi dở mà đóng hẳn app thì phần chưa gửi bị mất (trình duyệt hỏi trước khi đóng trang nếu máy hỗ trợ).

### L039. Xuất file trên điện thoại mở màn xem của iOS, không có nút thoát — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 23/12/2026 (người dùng gửi ảnh).
- **Nguyên nhân [Suy luận]:** app mở từ màn hình chính iPhone không có thanh trình duyệt; liên kết tải file đưa cả cửa sổ sang file nên không còn nút quay lại. Chưa thử được trên iPhone thật.
- **Cách sửa:** `public/xem/tai-file.js` bắt mọi liên kết `a[download]`, tải file ở phía sau, không rời trang. iPhone / iPad hiện hộp "File đã sẵn sàng" với "Lưu / Chia sẻ" và "✕ Đóng"; máy khác tải thẳng. Lỗi của máy chủ hiện trong app. In trên điện thoại cũng mở trong app, có "✕ Đóng".

### L040. Form "Bảo trì thiết bị": Người thực hiện để trống, Người hỗ trợ là ô gõ tự do — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 23/12/2026 (người dùng gửi ảnh, nói đây là điểm chốt đầu tiên).
- **Nguyên nhân:** điểm chốt không được ghi vào docs nên code không làm. Nay đã ghi ở `docs/giao-dien/bao-tri.md`.
- **Cách sửa:** Người thực hiện tự điền người đang đăng nhập; Người hỗ trợ chọn từ danh sách bộ phận đặt ở Cài đặt ứng dụng › Bảo trì (migration 0044), máy chủ kiểm lại.

### L041. Cài đặt ứng dụng: "Thêm lần bảo trì" không mở được cho Người theo dõi — Đã sửa, chờ người dùng xác nhận

- **Ngày ghi:** 23/12/2026 (người dùng nhắc lại; đã yêu cầu ngày 20/12/2026, xem L019).
- **Nguyên nhân:** L019 chỉ mở qua Ngoại lệ từng người; mức tối thiểu trong code vẫn là Người quản trị nên cột Người theo dõi hiện "—".
- **Cách sửa:** `min_role` của `maintenance.history_add` thành Người theo dõi, migration 0046 tick sẵn; bỏ cơ chế `EXCEPTION_ABOVE_ROLE`. Xóa lần bảo trì giữ nguyên. Test `viewer_may_add_history_but_not_delete`.

### L042. Trang chủ: thẻ Năng Lượng kéo dài, tên mục nhỏ và mờ, thẻ không có màu — Đã sửa, chờ người dùng xác nhận

- **Hiện tượng (23/12/2026):** trên máy tính thẻ Năng Lượng rộng hết bề ngang, tên mục nhỏ và mờ, mọi thẻ nền trắng chữ đen.
- **Nguyên nhân:** khung thẻ chỉ có một màu; lưới Trang chủ cho Năng Lượng chiếm cả hàng 2; tên mục dùng cỡ nhỏ và màu chữ phụ.
- **Lần sửa đầu sai:** tô mỗi trang một màu của ứng dụng, không nhìn nội dung; người dùng trả lại.
- **Cách sửa:** dải tên thẻ Trang chủ theo ứng dụng (`.mau-*`), ô và khối theo nội dung (`src/components/ui/mau.rs`, `.sac-*` trong `style/tailwind.css`); tên mục 14px ở trên, số ở dưới; xếp 3 trên 2 dưới; bỏ dòng ghi chú 60 ngày ở thẻ Hồ sơ.
- **Tránh lặp lại:** quy tắc ở `CLAUDE.md` và `docs/giao-dien/tieu-chuan-thiet-ke.md` mục 1; test `moi_ung_dung_deu_co_mau`.

### L043. Đôi lúc trang tải rất chậm — Đang sửa (đã sửa phần code, chờ người dùng xác nhận)

- **Ngày ghi:** 23/12/2026.
- **Phần do code:** Tổng quan MAINTENANCE REQUIRED, danh sách phiếu, Danh sách thiết bị, tiệc và Năng Lượng ở Trang chủ chạy các câu hỏi database độc lập nối tiếp nhau; pool chỉ có 5 kết nối nên các thẻ ở Trang chủ phải xếp hàng.
- **Cách sửa:** chạy các câu độc lập cùng lúc (`repo.rs` `extras`, `reported_items`, `list`; `equipment.rs` `list`; `parties.rs` `load_range`; `nang_luong/server/doc.rs`); pool 5 → 10 (`db.rs`). Danh sách đọc trang cùng lúc với đếm, chỉ đọc lại khi trang xin vượt trang cuối.
- **Đo trước / sau** (app thử, database giả lập xa 100 ms, số ở giữa của 8 lần): Trang chủ 735 → 443 ms; Tổng quan MAINTENANCE REQUIRED 1.143 → 526 ms; danh sách phiếu 634 → 322 ms; Danh sách thiết bị 527 → 246 ms. Không phải số đo trên Render + Neon.
- **Phần do nơi chạy (code không sửa được):** database Neon tạm nghỉ khi rỗi (L028); Render gói miễn phí tạm nghỉ khi vắng khách [Chưa xác minh trên trang thật].

### L044. Quản trị › Người dùng: menu "⋯" bị che mất nửa bên phải — Đang sửa (đã sửa code, chờ người dùng xác nhận)

- **Ngày ghi:** 23/12/2026, thấy khi chụp ảnh kiểm hiệu ứng nổi; có từ trước, không do hiệu ứng.
- **Nguyên nhân:** cột nút là ô `sticky`, mỗi ô là một lớp riêng; ô của các dòng dưới vẽ sau nên đè lên menu nằm trong ô phía trên.
- **Cách sửa:** `hang.rs`: ô đang mở menu có `z-30` (`has-[[role=menu]]:z-30`).
