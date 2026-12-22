import { test, expect } from "@playwright/test";

// L031: "Kiểm tra kết nối" ở Cài đặt nguồn MAINTENANCE REQUIRED kiểm đúng giá trị đang có trong ô, chưa cần Lưu.
// Chạy với app thử (không dùng app thật): BASE_URL, ADMIN_USERNAME, ADMIN_PASSWORD. Không bấm Lưu nên không đổi cấu hình.
const base = process.env.BASE_URL ?? "http://127.0.0.1:3000";
const SHEET = "https://docs.google.com/spreadsheets/d/1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789/edit";
const FOLDER = "https://drive.google.com/drive/folders/ROOTFOLDER01";
const CHUA_LUU = "Đây là thông tin đang nhập, chưa lưu. Bấm Lưu để app dùng.";

test("Kiểm tra kết nối dùng giá trị đang nhập; Kiểm tra dữ liệu nhắc Lưu", async ({ page }) => {
  test.setTimeout(90_000);
  // Trang dựng sẵn từ máy chủ: chờ giao diện chạy (hydrate) rồi mới gõ, nếu không chữ gõ bị mất
  const mo = async (path: string) => {
    await page.goto(base + path, { waitUntil: "networkidle" });
    await page.waitForTimeout(4000);
  };
  await mo("/login");
  await page.fill("input[name=username]", process.env.ADMIN_USERNAME ?? "");
  await page.fill("input[name=password]", process.env.ADMIN_PASSWORD ?? "");
  await page.press("input[name=password]", "Enter");
  await page.waitForURL((u) => !u.pathname.startsWith("/login"));
  await mo("/settings?tab=sources&o=mr");

  await page.fill("#sc-sheet", SHEET);
  await page.fill("#sc-tab", "Phiếu SC");
  await page.fill("#sc-folder", FOLDER);
  await page.getByRole("button", { name: "Kiểm tra kết nối" }).click();
  await expect(page.getByText(CHUA_LUU)).toBeVisible();
  await expect(page.getByText("Chưa đặt Google Sheet")).toHaveCount(0);
  await expect(page.getByText("Chưa đặt thư mục")).toHaveCount(0);

  // Sửa ô thì kết quả cũ mất; "Kiểm tra dữ liệu" không gọi máy chủ khi chưa lưu
  await page.fill("#sc-sheet", "sai");
  await expect(page.getByText(CHUA_LUU)).toHaveCount(0);
  await page.getByTestId("kiem-tra-du-lieu").click();
  await expect(page.getByText("Có thay đổi chưa lưu. Bấm Lưu trước rồi kiểm tra lại.")).toBeVisible();

  // Link sai định dạng
  await page.getByRole("button", { name: "Kiểm tra kết nối" }).click();
  await expect(page.getByText("Link hoặc ID Google Sheet không đúng.")).toBeVisible();
});
