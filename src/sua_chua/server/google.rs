//! Gọi Google Sheets (API `values`) và Google Drive bằng Service Account cho mục Sửa chữa.
//! Chỉ làm việc "một lệnh gọi"; logic nghiệp vụ ở `sync.rs` và `service.rs`.
//! Địa chỉ gốc đổi được bằng `GOOGLE_SHEETS_API_BASE`, `GOOGLE_DRIVE_API_BASE` CHỈ để kiểm thử với máy Google giả.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

pub const SCOPES: &str = "https://www.googleapis.com/auth/spreadsheets https://www.googleapis.com/auth/drive";
pub const FOLDER_MIME: &str = "application/vnd.google-apps.folder";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Api {
    Sheets,
    Drive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GErr {
    NotShared(Api),
    NotFound(Api),
    ApiDisabled(Api),
    BadRange,
    /// Tên tab không có trong file; mang danh sách tab thật
    TabMissing { wanted: String, tabs: Vec<String> },
    /// Không lấy được token (chưa cấu hình khóa Service Account hoặc khóa sai)
    NoKey,
    Network,
    RateLimited,
    Other(Api, u16),
}

impl GErr {
    /// Câu tiếng Việt có cách sửa. Không chứa token hay khóa.
    pub fn message(&self, sa_email: Option<&str>) -> String {
        let email = sa_email.unwrap_or("(chưa đọc được email Service Account)");
        match self {
            GErr::NotShared(Api::Sheets) => format!("Chưa có quyền với Google Sheet. Mở Sheet → Chia sẻ → thêm {email} với quyền Người chỉnh sửa."),
            GErr::NotShared(Api::Drive) => format!("Chưa đủ quyền với Drive. Mở thư mục ảnh → Chia sẻ → thêm {email} với quyền Người chỉnh sửa."),
            GErr::NotFound(Api::Sheets) => "Không tìm thấy Google Sheet (hoặc chưa chia sẻ cho Service Account). Kiểm tra link và quyền chia sẻ.".to_string(),
            GErr::NotFound(Api::Drive) => format!("Không thấy thư mục/file trên Drive, hoặc chưa chia sẻ cho {email}."),
            GErr::ApiDisabled(Api::Sheets) => "Dự án Google Cloud của khóa này chưa bật Google Sheets API.".to_string(),
            GErr::ApiDisabled(Api::Drive) => "Dự án Google Cloud của khóa này chưa bật Google Drive API.".to_string(),
            GErr::BadRange => "Tên tab không đúng. Kiểm tra lại tên tab trong Cài đặt.".to_string(),
            GErr::TabMissing { wanted, tabs } if tabs.is_empty() => format!("Không thấy tab “{wanted}” (file chưa có tab nào đọc được)."),
            GErr::TabMissing { wanted, tabs } => format!("Không thấy tab “{wanted}” trong file. Các tab hiện có: {}. Chép đúng tên tab vào Cài đặt.", tabs.iter().map(|t| format!("“{t}”")).collect::<Vec<_>>().join(", ")),
            GErr::NoKey => "Chưa có khóa Service Account dùng được. Admin vào Quản trị › Nguồn dữ liệu › Cài đặt để thêm hoặc thay khóa.".to_string(),
            GErr::Network => "Không kết nối được Google. Sẽ tự thử lại.".to_string(),
            GErr::RateLimited => "Google đang giới hạn tần suất gọi. Sẽ tự thử lại.".to_string(),
            GErr::Other(_, s) => format!("Google trả lỗi {s}. Sẽ tự thử lại."),
        }
    }
}

/// Phân loại lỗi HTTP của Google (hàm thuần, có test).
pub fn classify(api: Api, status: u16, body: &str) -> GErr {
    let api_off = body.contains("SERVICE_DISABLED") || body.contains("accessNotConfigured") || body.contains("has not been used in project");
    if status == 403 && api_off {
        GErr::ApiDisabled(api)
    } else if status == 429 || body.to_lowercase().contains("ratelimitexceeded") || body.contains("RATE_LIMIT_EXCEEDED") {
        GErr::RateLimited
    } else if status == 400 && body.contains("Unable to parse range") {
        GErr::BadRange
    } else if status == 403 || body.contains("PERMISSION_DENIED") {
        GErr::NotShared(api)
    } else if status == 404 {
        GErr::NotFound(api)
    } else if status == 401 {
        GErr::NoKey
    } else {
        GErr::Other(api, status)
    }
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Cached token with the (key id, key version) it was issued for; a different key drops it.
static TOKEN: Mutex<Option<(String, Instant, Option<(sqlx::types::Uuid, i32)>)>> = Mutex::new(None);

pub struct Google {
    client: reqwest::Client,
    token: String,
    sheets: String,
    drive: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TabInfo {
    pub title: String,
    pub id: i64,
    pub columns: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DriveMeta {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub can_add_children: bool,
}

fn base_from_env(var: &str, default: &str) -> String {
    std::env::var(var).ok().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| default.to_string()).trim_end_matches('/').to_string()
}

/// Mã hóa phần trăm một đoạn đường dẫn URL.
fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

impl Google {
    pub async fn connect() -> Result<Google, GErr> {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(60)).build().map_err(|_| GErr::Network)?;
        crate::server::google_keys::ensure_fresh().await;
        let stamp = crate::server::google_keys::key_stamp(crate::server::sheets::GoogleApp::SuaChua);
        let cached = TOKEN.lock().ok().and_then(|g| g.as_ref().filter(|(_, at, st)| at.elapsed() < Duration::from_secs(3000) && *st == stamp).map(|(t, _, _)| t.clone()));
        let token = match cached {
            Some(t) => t,
            None => {
                let t = crate::server::sheets::access_token_scoped(&client, crate::server::sheets::GoogleApp::SuaChua, SCOPES).await.map_err(|e| match e {
                    crate::server::sheets::SheetError::Network => GErr::Network,
                    _ => GErr::NoKey,
                })?;
                if let Ok(mut g) = TOKEN.lock() {
                    *g = Some((t.clone(), Instant::now(), stamp));
                }
                t
            }
        };
        Ok(Google {
            client,
            token,
            sheets: base_from_env("GOOGLE_SHEETS_API_BASE", "https://sheets.googleapis.com"),
            drive: base_from_env("GOOGLE_DRIVE_API_BASE", "https://www.googleapis.com"),
        })
    }

    /// Dùng cho test: máy Google giả thay Google.
    #[cfg(test)]
    pub fn with_bases(sheets: &str, drive: &str) -> Google {
        Google { client: reqwest::Client::new(), token: "test-token".into(), sheets: sheets.into(), drive: drive.into() }
    }

    async fn send(&self, api: Api, rb: reqwest::RequestBuilder) -> Result<reqwest::Response, GErr> {
        let resp = rb.bearer_auth(&self.token).send().await.map_err(|e| {
            tracing::warn!("sua_chua: gọi Google thất bại: {}", e.without_url());
            GErr::Network
        })?;
        if resp.status().is_success() {
            return Ok(resp);
        }
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("sua_chua: Google trả {status}: {}", cut(&body, 300));
        Err(classify(api, status.as_u16(), &body))
    }

    async fn json(&self, api: Api, rb: reqwest::RequestBuilder) -> Result<Value, GErr> {
        let resp = self.send(api, rb).await?;
        resp.json::<Value>().await.map_err(|_| GErr::Other(api, 200))
    }

    // ------------------------------------------------------------ Sheets

    /// Các tab của file Sheet kèm kích thước lưới.
    pub async fn tab_infos(&self, sheet_id: &str) -> Result<Vec<TabInfo>, GErr> {
        let url = format!("{}/v4/spreadsheets/{}", self.sheets, enc(sheet_id));
        let v = self
            .json(Api::Sheets, self.client.get(url).query(&[("fields", "sheets.properties(sheetId,title,gridProperties(rowCount,columnCount))")]))
            .await?;
        Ok(v["sheets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| {
                let p = &s["properties"];
                Some(TabInfo {
                    title: p["title"].as_str()?.to_string(),
                    id: p["sheetId"].as_i64().unwrap_or(0),
                    columns: p["gridProperties"]["columnCount"].as_u64().unwrap_or(0) as usize,
                })
            })
            .collect())
    }

    /// Tab thật ứng với tên đã nhập (không phân biệt hoa/thường, dấu, cách thừa); không khớp thì báo kèm danh sách tab hiện có.
    pub async fn resolve_tab(&self, sheet_id: &str, wanted: &str) -> Result<TabInfo, GErr> {
        let infos = self.tab_infos(sheet_id).await?;
        let titles: Vec<String> = infos.iter().map(|t| t.title.clone()).collect();
        match crate::sua_chua::sheet_map::resolve_tab(wanted, &titles) {
            Ok(title) => Ok(infos.into_iter().find(|t| t.title == title).expect("tab vừa tìm thấy")),
            Err(tabs) => Err(GErr::TabMissing { wanted: wanted.trim().to_string(), tabs }),
        }
    }

    /// Nới lưới của tab cho đủ `need` cột (Sheets không tự nới khi ghi vào ô ngoài lưới).
    pub async fn ensure_columns(&self, sheet_id: &str, tab: &TabInfo, need: usize) -> Result<(), GErr> {
        if tab.columns >= need {
            return Ok(());
        }
        let url = format!("{}/v4/spreadsheets/{}:batchUpdate", self.sheets, enc(sheet_id));
        let body = json!({ "requests": [{ "appendDimension": { "sheetId": tab.id, "dimension": "COLUMNS", "length": need - tab.columns } }] });
        self.send(Api::Sheets, self.client.post(url).json(&body)).await.map(|_| ())
    }

    /// Toàn bộ chữ hiển thị của tab (hàng đầu là hàng tiêu đề; các dòng có thể ngắn hơn số cột).
    pub async fn read(&self, sheet_id: &str, tab: &str) -> Result<Vec<Vec<String>>, GErr> {
        // Chỉ tên tab: lấy toàn bộ vùng có dữ liệu, không phụ thuộc số cột của lưới
        let range = crate::sua_chua::sheet_map::quote_tab(tab);
        let url = format!("{}/v4/spreadsheets/{}/values/{}", self.sheets, enc(sheet_id), enc(&range));
        let v = self
            .json(Api::Sheets, self.client.get(url).query(&[("valueRenderOption", "FORMATTED_VALUE"), ("majorDimension", "ROWS")]))
            .await?;
        Ok(v["values"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| row.as_array().into_iter().flatten().map(|c| c.as_str().map(String::from).unwrap_or_else(|| c.to_string())).collect())
            .collect())
    }

    /// Ghi nhiều vùng một lệnh. `RAW`: chữ bắt đầu bằng `=` giữ nguyên là chữ, không thành công thức.
    pub async fn write(&self, sheet_id: &str, data: &[(String, Vec<Vec<String>>)]) -> Result<(), GErr> {
        if data.is_empty() {
            return Ok(());
        }
        let url = format!("{}/v4/spreadsheets/{}/values:batchUpdate", self.sheets, enc(sheet_id));
        let body = json!({
            "valueInputOption": "RAW",
            "data": data.iter().map(|(range, values)| json!({ "range": range, "majorDimension": "ROWS", "values": values })).collect::<Vec<_>>(),
        });
        self.send(Api::Sheets, self.client.post(url).json(&body)).await.map(|_| ())
    }

    /// Thêm dòng vào cuối bảng của tab.
    pub async fn append(&self, sheet_id: &str, tab: &str, rows: &[Vec<String>]) -> Result<(), GErr> {
        if rows.is_empty() {
            return Ok(());
        }
        let range = format!("{}!A:A", crate::sua_chua::sheet_map::quote_tab(tab));
        let url = format!("{}/v4/spreadsheets/{}/values/{}:append", self.sheets, enc(sheet_id), enc(&range));
        let body = json!({ "majorDimension": "ROWS", "values": rows });
        self.send(Api::Sheets, self.client.post(url).query(&[("valueInputOption", "RAW"), ("insertDataOption", "INSERT_ROWS")]).json(&body)).await.map(|_| ())
    }

    // ------------------------------------------------------------ Drive

    pub async fn meta(&self, id: &str) -> Result<DriveMeta, GErr> {
        let url = format!("{}/drive/v3/files/{}", self.drive, enc(id));
        let v = self
            .json(Api::Drive, self.client.get(url).query(&[("fields", "id,name,mimeType,capabilities(canAddChildren)"), ("supportsAllDrives", "true")]))
            .await?;
        Ok(DriveMeta {
            id: v["id"].as_str().unwrap_or(id).to_string(),
            name: v["name"].as_str().unwrap_or("").to_string(),
            mime: v["mimeType"].as_str().unwrap_or("").to_string(),
            can_add_children: v["capabilities"]["canAddChildren"].as_bool().unwrap_or(false),
        })
    }

    /// ID thư mục con theo tên (nếu có).
    pub async fn find_folder(&self, parent: &str, name: &str) -> Result<Option<String>, GErr> {
        let q = format!("'{}' in parents and trashed = false and mimeType = '{FOLDER_MIME}' and name = '{}'", parent.replace('\'', ""), name.replace('\\', "\\\\").replace('\'', "\\'"));
        let url = format!("{}/drive/v3/files", self.drive);
        let v = self
            .json(
                Api::Drive,
                self.client.get(url).query(&[
                    ("q", q.as_str()),
                    ("fields", "files(id,name)"),
                    ("pageSize", "10"),
                    ("supportsAllDrives", "true"),
                    ("includeItemsFromAllDrives", "true"),
                ]),
            )
            .await?;
        Ok(v["files"].as_array().and_then(|a| a.iter().find(|f| f["name"].as_str() == Some(name)).or(a.first())).and_then(|f| f["id"].as_str()).map(String::from))
    }

    pub async fn create_folder(&self, parent: &str, name: &str) -> Result<String, GErr> {
        let url = format!("{}/drive/v3/files", self.drive);
        let body = json!({ "name": name, "mimeType": FOLDER_MIME, "parents": [parent] });
        let v = self.json(Api::Drive, self.client.post(url).query(&[("supportsAllDrives", "true"), ("fields", "id,name")]).json(&body)).await?;
        v["id"].as_str().map(String::from).ok_or(GErr::Other(Api::Drive, 200))
    }

    pub async fn upload(&self, parent: &str, name: &str, mime: &str, data: &[u8]) -> Result<String, GErr> {
        let url = format!("{}/upload/drive/v3/files", self.drive);
        let meta = json!({ "name": name, "parents": [parent] }).to_string();
        let boundary = pick_boundary(data);
        let body = multipart_related(&boundary, &meta, mime, data);
        let rb = self
            .client
            .post(url)
            .query(&[("uploadType", "multipart"), ("supportsAllDrives", "true"), ("fields", "id,name")])
            .header("Content-Type", format!("multipart/related; boundary={boundary}"))
            .body(body);
        let v = self.json(Api::Drive, rb).await?;
        v["id"].as_str().map(String::from).ok_or(GErr::Other(Api::Drive, 200))
    }

    pub async fn download(&self, id: &str) -> Result<Vec<u8>, GErr> {
        let rb = self.client.get(format!("{}/drive/v3/files/{}", self.drive, enc(id))).query(&[("alt", "media"), ("supportsAllDrives", "true")]);
        let resp = self.send(Api::Drive, rb).await?;
        resp.bytes().await.map(|b| b.to_vec()).map_err(|_| GErr::Network)
    }
}

pub fn multipart_related(boundary: &str, meta_json: &str, mime: &str, data: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(data.len() + 512);
    b.extend_from_slice(format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{meta_json}\r\n--{boundary}\r\nContent-Type: {mime}\r\n\r\n").as_bytes());
    b.extend_from_slice(data);
    b.extend_from_slice(format!("\r\n--{boundary}--").as_bytes());
    b
}

/// Chuỗi phân cách không xuất hiện trong dữ liệu file.
pub fn pick_boundary(data: &[u8]) -> String {
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    for i in 0..50u32 {
        let b = format!("suachua{:x}{:x}", seed, i);
        if !data.windows(b.len()).any(|w| w == b.as_bytes()) {
            return b;
        }
    }
    format!("suachua-fallback-{seed:x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_classified() {
        let off = r#"{"error":{"status":"PERMISSION_DENIED","details":[{"reason":"SERVICE_DISABLED"}]}}"#;
        assert_eq!(classify(Api::Drive, 403, off), GErr::ApiDisabled(Api::Drive));
        assert_eq!(classify(Api::Sheets, 403, "PERMISSION_DENIED"), GErr::NotShared(Api::Sheets));
        assert_eq!(classify(Api::Sheets, 404, ""), GErr::NotFound(Api::Sheets));
        assert_eq!(classify(Api::Sheets, 400, "Unable to parse range: X!A:ZZ"), GErr::BadRange);
        assert_eq!(classify(Api::Sheets, 429, ""), GErr::RateLimited);
        assert_eq!(classify(Api::Drive, 401, ""), GErr::NoKey);
        assert_eq!(classify(Api::Drive, 500, ""), GErr::Other(Api::Drive, 500));
    }

    #[test]
    fn messages_never_leak_secrets_and_say_what_to_do() {
        let m = GErr::NotShared(Api::Sheets).message(Some("sa@proj.iam.gserviceaccount.com"));
        assert!(m.contains("sa@proj.iam.gserviceaccount.com") && m.contains("Chia sẻ"));
        assert!(GErr::NoKey.message(None).contains("Nguồn dữ liệu › Cài đặt"));
    }

    #[test]
    fn path_segments_are_percent_encoded() {
        assert_eq!(enc("'Phiếu SC'!A:ZZ"), "%27Phi%E1%BA%BFu%20SC%27%21A%3AZZ");
    }

    #[test]
    fn multipart_has_both_parts() {
        let b = multipart_related("BB", "{\"name\":\"a\"}", "image/jpeg", &[1, 2, 3]);
        let s = String::from_utf8_lossy(&b);
        assert!(s.starts_with("--BB\r\nContent-Type: application/json"));
        assert!(s.ends_with("\r\n--BB--"));
        assert_eq!(pick_boundary(&[1, 2, 3]).starts_with("suachua"), true);
    }
}
