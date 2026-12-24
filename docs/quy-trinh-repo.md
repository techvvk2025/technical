# Quy trình repo, deploy và ghi lỗi

Ghi ngày 19/12/2026 theo yêu cầu của người dùng. Mọi người và mọi AI làm việc với dự án phải đọc file này trước.

> **📌 TIẾN ĐỘ VÀ BÀN GIAO: `docs/tien-do.md`** (người dùng yêu cầu 22/12/2026) — đọc đầu tiên để biết đã làm / đang làm / làm tiếp gì. Xong mỗi phần hoặc có câu trả lời mới của người dùng thì **cập nhật ngay**, để người khác nhận việc đọc là làm tiếp được, không làm trùng.

> **YÊU CẦU MẶC ĐỊNH, BẮT BUỘC** (áp dụng cho mọi docs, `read.md`, README và mọi câu trả lời trong chat):
> - Một khối code chép **một lần** → để chung **một ô**.
> - Nhiều lệnh chạy **lần lượt** → **mỗi lệnh một ô riêng**, đánh số **Lệnh 1, Lệnh 2…** theo đúng thứ tự làm, ghi lệnh để làm gì và kết quả đúng trông thế nào.
> - Trước lệnh đầu tiên ghi rõ chạy ở đâu (mở chương trình nào, đứng ở thư mục nào).
> - Mỗi bước thao tác ghi rõ vào từ đâu, bấm vào đâu, chọn gì (chi tiết ở mục 6).
> - **Thư mục:** thư mục đã có thì dùng luôn, không tạo thêm thư mục con trùng tên bên trong (ví dụ không có `E:\technical-dev\technical-dev`). Thư mục code chính trên máy là **`E:\technical-dev`**; lệnh `git clone` tải thẳng vào đó.

> **⚠ VIẾT CODE PHẢI TỐI ƯU NGAY TỪ ĐẦU, KHÔNG ĐỢI LỖI MỚI LÀM** (người dùng yêu cầu 22/12/2026; chi tiết mục 5):
> - Đây là hướng viết code, không phải cách chữa lỗi: mọi code mới chọn cách tốn ít tài nguyên (RAM khi build, thời gian build, tốc độ chạy) ngay khi viết.
> - Cờ `ENV RUSTFLAGS="--cfg erase_components"` trong `Dockerfile` là cấu hình mặc định của dự án, không xóa (đo 22/12/2026: build cần ~4,7 GB thay vì ~12,5 GB; `read.md` L029).
> - **Mức RAM khi dựng app: tối đa 4 GB** (người dùng yêu cầu 23/12/2026: "Giảm xuống còn 4gb. Chấp nhận build lâu hơn"; thay mức 7 GB trước đó). App dựng thành 3 khối lần lượt, dựng trọn trong giới hạn cứng 4 GB, cao nhất **2.967 MB** (trước đó 5.913 MB), 33 phút trên máy thử. Quy tắc: mục 5.1.
> - Phần code lớn (thẻ/tính năng mới, thư viện mới trong `Cargo.toml`): đo bộ nhớ build trước khi merge, ghi số đo vào báo cáo; không đợi Render báo hết bộ nhớ mới đo.

> **⚠ KHÔNG TỰ TẠO THÔNG TIN, KHÔNG BÁO CÁO SAI SỰ THẬT** (người dùng yêu cầu 22/12/2026):
> - Chỉ báo "đã làm / đã xong" khi đã kiểm thật, và ghi rõ đã kiểm bằng gì, ở đâu (máy tính hay điện thoại, ảnh nào, test nào). Chưa kiểm phần nào thì nói rõ phần đó chưa kiểm.
> - Đọc docs đúng chữ đã ghi, không tự suy ra ý khác (ví dụ "bỏ dòng … trên tiêu đề" không có nghĩa là bỏ hẳn). Chữ chưa rõ thì hỏi, không tự quyết rồi báo như đã chốt.
> - Không tự đặt thêm nội dung (chữ trên nút, tên, số…) rồi trình bày như có trong bản vẽ; cái tự đặt phải ghi "điểm tự chọn".

## 1. Hai repo (cùng tài khoản GitHub `techvvk2025`)

| Repo | Vai trò | Quy tắc |
|---|---|---|
| `techvvk2025/technical` | **Repo deploy chính.** Render lấy nhánh `main` của repo này để build và chạy. | Chỉ nhận code đã xong và đã được người dùng duyệt. Không phát triển trực tiếp ở đây. |
| `techvvk2025/technical-dev` | **Repo thử nghiệm.** Phát triển, kiểm tra, nghiên cứu tính năng mới. | Làm mọi việc ở đây. Xong và được duyệt mới đồng bộ sang repo deploy. |

- Repo cũ `tranqtuan0-coder/tech-gop-new`: **không dùng nữa, không thao tác gì** (không đọc để làm việc, không push, không merge).
- Đồng bộ **bằng tay**, do người dùng chạy lệnh git trên máy. Không có đồng bộ tự động.
- **Cấm dùng `git push --mirror` và `git push --force`** sang repo deploy: hai lệnh này ghi đè và có thể xóa commit đang có ở repo deploy (ngày 18/12/2026 lệnh `--mirror` đã xóa commit `00a8691` của `technical`).

## 2. Tạo repo thử nghiệm (làm một lần)

Chép **toàn bộ** repo deploy (mọi nhánh, mọi commit). Chỉ chạy `nhánh main` thì không ảnh hưởng đến chạy trên máy (app chạy từ `main`), nhưng ngày 19/12/2026 còn 4 nhánh cũ có 8 commit chưa vào `main` (`banquet-source-in-settings`, `fix-plan-filters-clone`, `fix-segmented-wrap`, `task-104-sheet-sources-ui`), nên chép hết để không mất code.

**Bước 2.1. Tạo repo trống trên GitHub**
1. Mở trình duyệt, vào `https://github.com`. Góc trên phải, bấm vào **hình tròn ảnh đại diện**: dòng đầu phải là `techvvk2025`. Nếu không, bấm **Sign out** rồi đăng nhập lại bằng `techvvk2025`.
2. Góc trên phải, bấm nút **+** (cạnh ảnh đại diện) → **New repository**.
3. **Owner**: `techvvk2025`. **Repository name**: `technical-dev`.
4. Chọn **Private**.
5. Phần **Initialize this repository with**: để trống hết (không tick README, không chọn .gitignore, không chọn License). Repo phải trống, nếu không bước 2.2 sẽ lỗi.
6. Bấm nút xanh **Create repository** ở cuối trang.

**Bước 2.2. Chép toàn bộ code sang**

Mở PowerShell: bấm nút **Start** của Windows → gõ `PowerShell` → bấm **Windows PowerShell**. Chạy **từng lệnh một**, theo đúng thứ tự: dán một lệnh → bấm **Enter** → chờ chạy xong (hiện lại dòng `PS ...>`) → mới dán lệnh tiếp theo.

Lệnh 1. Vào ổ `E:` (thư mục tạm sẽ nằm ở `E:\tam-chep.git`, xóa ở Lệnh 6):
```
cd E:\
```

Lệnh 2. Tải bản sao đầy đủ của repo deploy:
```
git clone --mirror https://techvvk2025@github.com/techvvk2025/technical.git tam-chep.git
```

Lệnh 3. Vào thư mục vừa tải:
```
cd tam-chep.git
```

Lệnh 4. Đẩy toàn bộ sang repo thử nghiệm:
```
git push --mirror https://techvvk2025@github.com/techvvk2025/technical-dev.git
```
- Nếu hiện hộp **Connect to GitHub**: bấm **Sign in with a code** → mở `https://github.com/login/device` bằng tài khoản `techvvk2025` → nhập mã 8 ký tự → **Continue** → **Authorize** → quay lại PowerShell chờ chạy xong.
- Các dòng `! [remote rejected] refs/pull/...` là bình thường (ref của PR, GitHub không cho đẩy), không phải lỗi.
- `--mirror` **chỉ được dùng ở bước này**, vì repo đích là repo mới và trống. Không bao giờ dùng `--mirror` để đẩy sang repo deploy.

Lệnh 5. Ra khỏi thư mục tạm:
```
cd ..
```

Lệnh 6. Xóa thư mục tạm:
```
Remove-Item -Recurse -Force tam-chep.git
```

**Bước 2.3. Tạo thư mục làm việc có 2 remote** (vẫn trong PowerShell, đứng ở `E:\`; chạy từng lệnh một)

Có 2 trường hợp, làm **một** trong hai:

**Trường hợp A — thư mục `E:\technical-dev` đã có sẵn và đang trống.** Dùng luôn thư mục đó, không tạo thêm:

Lệnh 1A. Vào thư mục chính. Dòng nhắc phải đổi thành `PS E:\technical-dev>`:
```
cd E:\technical-dev
```

Lệnh 2A. Tải code vào ngay thư mục đang đứng (dấu chấm `.` ở cuối nghĩa là "thư mục này"):
```
git clone https://techvvk2025@github.com/techvvk2025/technical-dev.git .
```

**Trường hợp B — chưa có thư mục `E:\technical-dev`.** Lệnh clone tự tạo thư mục:

Lệnh 1B. Tải code, tự tạo thư mục `E:\technical-dev`:
```
git clone https://techvvk2025@github.com/techvvk2025/technical-dev.git E:\technical-dev
```

Lệnh 2B. Vào thư mục code. Dòng nhắc phải đổi thành `PS E:\technical-dev>`:
```
cd E:\technical-dev
```

Sau đó, cả hai trường hợp làm tiếp:

Lệnh 3. Thêm địa chỉ repo deploy (đặt tên là `deploy`):
```
git remote add deploy https://techvvk2025@github.com/techvvk2025/technical.git
```

Lệnh 4. Kiểm tra:
```
git remote -v
```
Kết quả phải có 4 dòng: 2 dòng bắt đầu bằng `origin` (có chữ `technical-dev`) và 2 dòng bắt đầu bằng `deploy` (có chữ `technical.git`).

- Lệnh 3 báo `error: remote deploy already exists.` nghĩa là máy **đã nối sẵn** với repo deploy (ghi 20/12/2026, máy người dùng đã có). Không phải lỗi: bỏ qua Lệnh 3, chạy Lệnh 4 để xem.
- Chữ `techvvk2025@` trong địa chỉ: git đăng nhập GitHub bằng tài khoản `techvvk2025` cho repo đó. Hai repo cùng tài khoản nên một lần đăng nhập dùng được cho cả hai.

## 3. Đồng bộ bằng tay: repo thử nghiệm → repo deploy

Chỉ làm khi tính năng đã xong và người dùng đã duyệt. Mở PowerShell, chạy **từng lệnh một** theo thứ tự.

**Trước khi làm (một lần):** chạy `git remote -v` (mục 2.3, Lệnh 4). Có 2 dòng `deploy … technical.git` là đã nối, làm tiếp được. Chưa có thì làm mục 2.3, Lệnh 3. Nếu tên ở đầu dòng không phải `deploy`, thay chữ `deploy` trong các lệnh dưới bằng tên đó.

**`git pull` và `git pull origin main` khác gì (người dùng hỏi 20/12/2026):** khi đang đứng ở nhánh `main`, hai lệnh cho **cùng kết quả**. `git pull` lấy bản mới của **nhánh đang đứng** từ nhánh GitHub mà nó đã nối sẵn (`main` tạo từ `git clone` nối sẵn với `origin/main`). `git pull origin main` ghi rõ lấy từ `origin`, nhánh `main`. Nếu máy đang đứng ở nhánh khác (ví dụ `check-thiet-bi`), `git pull` lấy bản mới của nhánh đó chứ không phải `main`. Vì vậy luôn chạy `git checkout main` trước (Lệnh 2).

Lệnh 1. Vào thư mục code:
```
cd E:\technical-dev
```

Lệnh 2. Chuyển sang nhánh `main`:
```
git checkout main
```

Lệnh 3. Lấy code mới nhất của repo thử nghiệm:
```
git pull --ff-only origin main
```

Lệnh 4. Lấy thông tin mới nhất của repo deploy:
```
git fetch deploy
```

Lệnh 5. Đẩy sang repo deploy:
```
git push deploy main
```
- **Thành công:** dòng cuối dạng `abc1234..def5678  main -> main` (số đầu là commit cũ của repo deploy, số sau là commit mới nhất của repo thử nghiệm). Render tự build (nếu Auto-Deploy bật); nếu không: vào `dashboard.render.com` → bấm vào dịch vụ → góc trên phải **Manual Deploy** → **Deploy latest commit**.
- **Hiện cửa sổ đăng nhập GitHub:** đăng nhập bằng tài khoản `techvvk2025` (tài khoản có quyền ghi vào `techvvk2025/technical`), cách làm như mục 2.2, Lệnh 4.
- **Báo `Permission denied to <tên>` hoặc `403`:** máy đang nhớ một tài khoản GitHub khác. Bấm nút **Start** của Windows → gõ `Credential Manager` → mở → chọn **Windows Credentials** → tìm dòng **git:https://github.com** → bấm vào → **Remove**. Chạy lại Lệnh 5, đăng nhập bằng `techvvk2025`. (Chưa gặp thực tế trên máy người dùng; ghi sẵn để tra.)
- **Sau khi đẩy:** vào `dashboard.render.com` → bấm vào dịch vụ `technical-vo-van-kiet` → tab **Events**: thấy một lần deploy mới; chờ trạng thái **Live** (khoảng 18–20 phút ở gói miễn phí, xem README mục C5), rồi mở app kiểm tra theo README mục C10.
- **Bị từ chối** (`rejected (fetch first)` hoặc `non-fast-forward`): repo deploy có commit mà repo thử nghiệm chưa có. **Không dùng `--force`.** Làm tiếp 3 lệnh dưới, từng lệnh một:

Lệnh 6. Gộp commit của repo deploy vào:
```
git merge deploy/main
```
Nếu báo `CONFLICT` (xung đột): dừng lại, ghi lỗi theo mục 4, hỏi người viết code.

Lệnh 7. Đẩy bản đã gộp lên repo thử nghiệm:
```
git push origin main
```

Lệnh 8. Đẩy lại sang repo deploy:
```
git push deploy main
```

## 4. Ghi lỗi (bắt buộc)

- Mọi lỗi từ lúc build đến lúc deploy tính năng đều ghi vào **`read.md`**, mục "Nhật ký lỗi".
- Mỗi lỗi ghi: ngày, nơi xảy ra (build máy / GitHub / Render / app), thông báo lỗi (bỏ khóa, mật khẩu, email thật), nguyên nhân, **từng cách đã thử** (kể cả cách không được), cách sửa cuối cùng.
- Lỗi đang xử lý ghi trạng thái **"Đang sửa"**. Sửa xong phải **hỏi người dùng xác nhận "đã xong"**; người dùng xác nhận rồi mới đổi thành **"Đã xong"**.
- Mục tiêu: người dùng lần đầu đọc `read.md` tự xử lý được lỗi và tự đổi giao diện mà không cần hỏi AI.

## 5. Sắp xếp file code

Mục đích: người dùng mới tự tìm đúng chỗ để sửa giao diện hoặc khắc phục lỗi, không tốn nhiều công.

Chia theo 3 dạng, mỗi dạng theo cấp bậc **chung → từng thẻ → từng form trong thẻ**:

| Dạng | Quy tắc |
|---|---|
| **Bảo mật** | Dùng chung một cơ chế cho mọi thẻ (đăng nhập, phân quyền, công tắc). Chỉ khi thẻ có trường hợp riêng mới tách phần riêng đó vào thư mục của thẻ. |
| **Giao diện** | Khối dùng chung (khung trang, menu, nút, hộp thoại…) để riêng; khối của từng thẻ để trong thư mục thẻ; từng form trong thẻ để file riêng bên dưới thẻ. |
| **Logic xử lý (code)** | Cùng cấp bậc như giao diện: xử lý dùng chung để riêng; xử lý của thẻ trong thư mục thẻ; xử lý riêng của form đi cùng form. |

- Một số file **bắt buộc dùng chung**, không tách theo thẻ được (do cách Rust/Leptos/sqlx hoạt động): danh sách đường dẫn trang (`src/app.rs`), danh sách app/tính năng và công tắc (`src/apps.rs`), thứ tự lớp bảo mật (`src/main.rs`), thư mục `migrations/` (đánh số tăng dần, chạy chung), `Cargo.toml`. Thêm thẻ/form mới phải đăng ký ở các file này; `read.md` ghi rõ phải sửa dòng nào.
- Áp dụng cho code mới từ ngày 19/12/2026. Code cũ chưa theo quy tắc thì chuyển dần; mỗi lần chuyển là một việc sửa code riêng, phải được người dùng đồng ý trước.
- `read.md` có bảng "Thẻ/tính năng → thư mục" để tra nhanh.

### 5.1 Tối ưu khi viết code (người dùng yêu cầu 22/12/2026)

- Tối ưu là yêu cầu khi viết, không phải việc làm sau khi có lỗi. Có hai cách viết cho cùng kết quả thì chọn cách tốn ít RAM/thời gian build và chạy nhanh hơn; ghi lý do chọn trong báo cáo.
- **Build:** giữ cờ `erase_components` và hai bước dựng lần lượt trong `Dockerfile`. **Người dùng yêu cầu 23/12/2026: RAM khi dựng tối đa 4 GB** ("Giảm xuống còn 4gb. Chấp nhận build lâu hơn"; thay mức 7 GB). Đo trên 4 GB thì không merge, phải tối ưu trước.
- **App dựng thành 4 khối, khối sau dùng khối trước, không gọi ngược lên** (code vẫn nằm trong `src/`, chỉ khai báo ở file gốc của khối):

| Khối | File gốc | Gồm | RAM cao nhất khi dựng (máy chủ, 23/12/2026) |
|---|---|---|---|
| Nền `khoi_nen` | `src/nen.rs`, `crates/nen` | phần dùng chung, đăng nhập, phân quyền, database, Google Sheet, phần máy chủ của Bảo trì | 1.969 MB |
| Thẻ `khoi_the` | `src/the.rs`, `crates/the` | Lịch tiệc, Hồ sơ, Năng Lượng, Sửa chữa | 2.967 MB (lúc còn Tool hỗ trợ) |
| Hỗ trợ `khoi_ho_tro` | `src/ho_tro.rs`, `crates/ho_tro` | Tool hỗ trợ (Dữ liệu chung, Chuyển đổi dữ liệu, Đổi ID thiết bị, Mã QR). Ngang hàng khối thẻ, hai khối không gọi nhau | tách 24/12/2026, cao nhất 1.560 MB; cả bản dựng cao nhất 2.411 MB (`read.md` 9r) |
| Ứng dụng | `src/lib.rs`, `src/main.rs` | Trang chủ, các trang Bảo trì, Quản trị, bộ lập lịch, đường dẫn | 2.322 MB |

  - Thẻ mới: khai báo ở `src/the.rs`; tool mới: `src/ho_tro.rs`. Khối nào đo được trên 3,5 GB thì tách thêm một khối mới (thêm `crates/<tên>/Cargo.toml` trỏ tới `src/<tên>.rs`), không đợi chạm 4 GB.
  - Module con của `server`, `api`, `components` thuộc khối nào thì khai báo ở khối đó: khối nền ghi trong `mod.rs`, khối trên ghi trong file gốc của khối.
  - Thư viện mới: thêm vào `Cargo.toml` của khối dùng nó.
  - Khối nền cần gọi phần ở khối trên (ví dụ đánh thức bộ lập lịch) thì đưa phần dùng chung xuống khối nền (`sync_schedule::wake`), không gọi ngược.
  - Chạy test phải có `--workspace`, nếu thiếu thì chỉ chạy test của khối ứng dụng.
- Mỗi phần code lớn: đo RAM dựng bản chính thức (hai lệnh như `Dockerfile`, `CARGO_BUILD_JOBS=1`) trước khi merge và ghi số đo.
- **Thư viện mới:** chỉ thêm khi cần, bật ít tính năng nhất (`features`), chỉ cho phần dùng (`ssr` hoặc `hydrate`), và đo lại bộ nhớ build.
- **Chạy:** truy vấn database gọn (không đọc cả bảng khi chỉ cần vài dòng, tránh gọi lặp trong vòng lặp), không tải dữ liệu người dùng không cần (cùng ý "chỉ hiện cái người dùng cần").

> 🔒 **CHỐT 5.1 (22/12/2026):** người dùng đồng ý cả mục, gồm 3 điểm Claude tự chọn: "phần code lớn" = thẻ/tính năng mới hoặc thư viện mới; ngưỡng báo trước khi merge = còn dư dưới 2 GB so với 8 GB; ý truy vấn database gọn · `docs/quy-trinh-repo.md`, commit 0c2b0ad

## 6. Cách viết hướng dẫn trong docs (bắt buộc)

- Mỗi bước ghi rõ **vào từ đâu, bấm vào đâu, chọn gì** (vị trí trên màn hình, tên nút), như mục 2.1.
- Nếu màn hình người dùng khác hướng dẫn, người dùng gửi ảnh chụp; hướng dẫn được sửa lại theo ảnh và ghi vào docs.
- **Code/lệnh để chép:**
  - Một khối chép **một lần** (dán cả khối rồi chạy, ví dụ nội dung một đoạn file cấu hình) → để chung **một ô**.
  - Nhiều lệnh chạy **lần lượt** → **mỗi lệnh một ô riêng**, đánh số **Lệnh 1, Lệnh 2…** theo thứ tự làm, ghi ngắn lệnh đó để làm gì và kết quả đúng trông thế nào.
  - Ghi rõ chạy ở đâu (PowerShell, thư mục nào) trước lệnh đầu tiên.
  - Mọi lệnh `git` chạy khi dòng nhắc là `PS E:\technical-dev>`. Chạy ở chỗ khác sẽ báo `fatal: not a git repository` (lỗi L002).
- **Thư mục (thói quen của người dùng, mặc định):** thư mục đã có thì dùng luôn, không tạo thêm thư mục con trùng tên. Đã đứng trong thư mục chính thì `git clone <địa chỉ> .` (dấu chấm); chưa có thư mục thì `git clone <địa chỉ> <đường dẫn đầy đủ>`.

## 7. Cách làm việc với người dùng (người dùng yêu cầu 21/12/2026)

- Nguyên văn: "Có thông tin rồi thì làm, trước khi làm đọc file lại. Không nhắc nữa."
- Việc đã có thông tin (quy tắc, lựa chọn đã chốt trong docs): **làm luôn, không hỏi lại**, rồi báo kết quả.
- **Bảng và biểu đồ dài mới viết phải có nút Ẩn ▴ / Hiện ▾** (`src/components/ui/nut_an_hien.rs`), mở trang thì thu gọn (người dùng 21/12/2026: "dạng bảng đều thu gọn hết"; nhắc lại 23/12/2026 vì Năng Lượng bị thiếu).
- **Trước khi làm, đọc lại file liên quan** (docs, file task, bảng chọn) để làm đúng nội dung mới nhất.
- Không nhắc lại câu hỏi người dùng chưa trả lời. Chỉ hỏi khi thật sự thiếu thông tin; gom thành một câu ngắn, có sẵn đề xuất.
- Xưng hô: người dùng là anh, Claude xưng em.
