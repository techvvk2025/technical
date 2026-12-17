//! Gọi Google Sheets và Google Drive bằng Service Account cho app Hồ sơ kỹ thuật.
//! Chỉ làm việc "một lệnh gọi": đọc lưới ô, ghi ô, liệt kê/tạo thư mục, tải lên, tải xuống. Logic nghiệp vụ ở `service.rs`.
//! Địa chỉ gốc của hai API đổi được bằng biến môi trường (`GOOGLE_SHEETS_API_BASE`, `GOOGLE_DRIVE_API_BASE`) CHỈ để kiểm thử với máy giả.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::ho_so::logic::{Cell, CellValue, CellWrite};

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
    BadKey,
    Network,
    NotGoogleSheet,
    RateLimited,
    Other(Api, u16),
}

impl GErr {
    /// Câu tiếng Việt cho người dùng, có cách sửa. Không chứa token hay khóa.
    pub fn message(&self, sa_email: Option<&str>) -> String {
        let email = sa_email.unwrap_or("(chưa đọc được email Service Account)");
        match self {
            GErr::NotShared(Api::Sheets) => format!("Chưa có quyền với Google Sheet. Mở Sheet → Chia sẻ → thêm {email} với quyền Người chỉnh sửa."),
            GErr::NotShared(Api::Drive) => format!("Chưa đủ quyền với Drive. Mở thư mục gốc hồ sơ → Chia sẻ → thêm {email} với quyền Người chỉnh sửa."),
            GErr::NotFound(Api::Sheets) => "Không tìm thấy Google Sheet. Kiểm tra lại link hoặc ID trong Cài đặt.".to_string(),
            GErr::NotFound(Api::Drive) => format!("Không thấy thư mục/file trên Drive, hoặc chưa chia sẻ cho {email}. Kiểm tra link thư mục gốc và quyền chia sẻ."),
            GErr::ApiDisabled(Api::Sheets) => "Dự án Google Cloud của khóa này chưa bật Google Sheets API. Bật API đó rồi thử lại.".to_string(),
            GErr::ApiDisabled(Api::Drive) => "Dự án Google Cloud của khóa này chưa bật Google Drive API. Bật API đó rồi thử lại.".to_string(),
            GErr::BadRange => "Tên tab không đúng. Kiểm tra lại tên tab trong Cài đặt.".to_string(),
            GErr::BadKey => "Chưa có khóa Service Account dùng được. Admin vào Quản trị › Nguồn dữ liệu › Cài đặt để thêm hoặc thay khóa.".to_string(),
            GErr::Network => "Không kết nối được Google. Thử lại sau.".to_string(),
            GErr::NotGoogleSheet => "File này là Excel (.xlsx) lưu trên Drive, không phải Google Sheet gốc.".to_string(),
            GErr::RateLimited => "Google đang giới hạn tần suất gọi. Đợi một lát rồi thử lại.".to_string(),
            GErr::Other(_, s) => format!("Google trả lỗi {s}. Thử lại sau."),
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
    } else if api == Api::Sheets && status == 400 && (body.contains("not supported for this document") || body.contains("FAILED_PRECONDITION")) {
        GErr::NotGoogleSheet
    } else if status == 403 || body.contains("PERMISSION_DENIED") {
        GErr::NotShared(api)
    } else if status == 404 {
        GErr::NotFound(api)
    } else if status == 401 {
        GErr::BadKey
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
pub struct Grid {
    /// Mã tab (gid) dùng khi ghi ô.
    pub gid: i64,
    pub rows: Vec<Vec<Cell>>,
    /// Danh sách chọn (ONE_OF_LIST) theo chỉ số cột.
    pub lists: BTreeMap<usize, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DriveItem {
    pub id: String,
    pub name: String,
    pub mime: String,
    /// RFC 3339
    pub modified: String,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Meta {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub size: Option<u64>,
    pub parents: Vec<String>,
    pub trashed: bool,
    pub can_edit: bool,
    pub can_add_children: bool,
}

fn base_from_env(var: &str, default: &str) -> String {
    std::env::var(var).ok().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| default.to_string()).trim_end_matches('/').to_string()
}

impl Google {
    /// Token của Service Account (có nhớ tạm khoảng 50 phút để khỏi xin lại mỗi lần).
    pub async fn connect() -> Result<Google, GErr> {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(60)).build().map_err(|_| GErr::Network)?;
        crate::server::google_keys::ensure_fresh().await;
        let stamp = crate::server::google_keys::key_stamp(crate::server::sheets::GoogleApp::HoSo);
        let cached = TOKEN.lock().ok().and_then(|g| g.as_ref().filter(|(_, at, st)| at.elapsed() < Duration::from_secs(3000) && *st == stamp).map(|(t, _, _)| t.clone()));
        let token = match cached {
            Some(t) => t,
            None => {
                let t = crate::server::sheets::access_token_scoped(&client, crate::server::sheets::GoogleApp::HoSo, SCOPES).await.map_err(|e| match e {
                    crate::server::sheets::SheetError::Network => GErr::Network,
                    _ => GErr::BadKey,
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

    /// Dùng cho test: máy giả thay Google.
    #[cfg(test)]
    pub fn with_bases(sheets: &str, drive: &str) -> Google {
        Google { client: reqwest::Client::new(), token: "test-token".into(), sheets: sheets.into(), drive: drive.into() }
    }

    async fn send(&self, api: Api, rb: reqwest::RequestBuilder) -> Result<reqwest::Response, GErr> {
        let resp = rb.bearer_auth(&self.token).send().await.map_err(|e| {
            tracing::warn!("ho_so: gọi Google thất bại: {}", e.without_url());
            GErr::Network
        })?;
        if resp.status().is_success() {
            return Ok(resp);
        }
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("ho_so: Google trả {status}: {}", cut(&body, 300));
        Err(classify(api, status.as_u16(), &body))
    }

    async fn json(&self, api: Api, rb: reqwest::RequestBuilder) -> Result<Value, GErr> {
        let resp = self.send(api, rb).await?;
        resp.json::<Value>().await.map_err(|_| GErr::Other(api, 200))
    }

    // ------------------------------------------------------------ Sheets

    /// Đọc cả tab: chữ hiển thị, giá trị số (ngày là số thứ tự), chip file và danh sách chọn của từng ô.
    pub async fn grid(&self, sheet_id: &str, tab: &str) -> Result<Grid, GErr> {
        let range = format!("'{}'!A:Z", tab.replace('\'', "''"));
        let fields = "sheets(properties(sheetId,title),data(rowData(values(formattedValue,effectiveValue(numberValue),chipRuns,dataValidation(condition(type,values(userEnteredValue)))))))";
        let url = format!("{}/v4/spreadsheets/{}", self.sheets, sheet_id);
        let v = self
            .json(Api::Sheets, self.client.get(url).query(&[("includeGridData", "true"), ("ranges", range.as_str()), ("fields", fields)]))
            .await?;
        Ok(parse_grid(&v))
    }

    /// Ghi các ô của một dòng (chỉ số dòng từ 0). Mỗi ô là một lệnh `updateCells` riêng, chỉ đổi giá trị nhập (giữ nguyên định dạng).
    pub async fn write_cells(&self, sheet_id: &str, gid: i64, row0: usize, writes: &[CellWrite]) -> Result<(), GErr> {
        let url = format!("{}/v4/spreadsheets/{}:batchUpdate", self.sheets, sheet_id);
        let body = json!({ "requests": cell_requests(gid, row0, writes) });
        self.send(Api::Sheets, self.client.post(url).json(&body)).await.map(|_| ())
    }

    // ------------------------------------------------------------ Drive

    pub async fn meta(&self, id: &str) -> Result<Meta, GErr> {
        let url = format!("{}/drive/v3/files/{}", self.drive, id);
        let v = self
            .json(
                Api::Drive,
                self.client.get(url).query(&[
                    ("fields", "id,name,mimeType,size,parents,trashed,capabilities(canEdit,canAddChildren)"),
                    ("supportsAllDrives", "true"),
                ]),
            )
            .await?;
        Ok(Meta {
            id: v["id"].as_str().unwrap_or(id).to_string(),
            name: v["name"].as_str().unwrap_or("").to_string(),
            mime: v["mimeType"].as_str().unwrap_or("").to_string(),
            size: v["size"].as_str().and_then(|s| s.parse().ok()),
            parents: v["parents"].as_array().map(|a| a.iter().filter_map(|p| p.as_str().map(String::from)).collect()).unwrap_or_default(),
            trashed: v["trashed"].as_bool().unwrap_or(false),
            can_edit: v["capabilities"]["canEdit"].as_bool().unwrap_or(false),
            can_add_children: v["capabilities"]["canAddChildren"].as_bool().unwrap_or(false),
        })
    }

    /// Các mục con trực tiếp của một thư mục (không lấy mục đã vào thùng rác). `folders_only`: chỉ lấy thư mục.
    pub async fn children(&self, parent: &str, folders_only: bool) -> Result<Vec<DriveItem>, GErr> {
        let mut q = format!("'{parent}' in parents and trashed = false");
        if folders_only {
            q.push_str(&format!(" and mimeType = '{FOLDER_MIME}'"));
        }
        let url = format!("{}/drive/v3/files", self.drive);
        let mut out = Vec::new();
        let mut page: Option<String> = None;
        for _ in 0..10 {
            let mut params = vec![
                ("q", q.clone()),
                ("fields", "nextPageToken,files(id,name,mimeType,modifiedTime,size)".to_string()),
                ("pageSize", "1000".to_string()),
                ("supportsAllDrives", "true".to_string()),
                ("includeItemsFromAllDrives", "true".to_string()),
                ("orderBy", "name".to_string()),
            ];
            if let Some(t) = &page {
                params.push(("pageToken", t.clone()));
            }
            let v = self.json(Api::Drive, self.client.get(&url).query(&params)).await?;
            for f in v["files"].as_array().into_iter().flatten() {
                out.push(DriveItem {
                    id: f["id"].as_str().unwrap_or("").to_string(),
                    name: f["name"].as_str().unwrap_or("").to_string(),
                    mime: f["mimeType"].as_str().unwrap_or("").to_string(),
                    modified: f["modifiedTime"].as_str().unwrap_or("").to_string(),
                    size: f["size"].as_str().and_then(|s| s.parse().ok()),
                });
            }
            page = v["nextPageToken"].as_str().map(String::from);
            if page.is_none() {
                break;
            }
        }
        Ok(out)
    }

    pub async fn create_folder(&self, parent: &str, name: &str) -> Result<String, GErr> {
        let url = format!("{}/drive/v3/files", self.drive);
        let body = json!({ "name": name, "mimeType": FOLDER_MIME, "parents": [parent] });
        let v = self.json(Api::Drive, self.client.post(url).query(&[("supportsAllDrives", "true"), ("fields", "id,name")]).json(&body)).await?;
        v["id"].as_str().map(String::from).ok_or(GErr::Other(Api::Drive, 200))
    }

    /// Tải một file lên thư mục. Trả về ID file mới.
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

    /// Nội dung file. File của Google (Docs/Sheets/Slides) được xuất sang PDF.
    pub async fn download(&self, id: &str, mime: &str) -> Result<Vec<u8>, GErr> {
        let rb = if mime.starts_with("application/vnd.google-apps.") {
            self.client.get(format!("{}/drive/v3/files/{}/export", self.drive, id)).query(&[("mimeType", "application/pdf")])
        } else {
            self.client.get(format!("{}/drive/v3/files/{}", self.drive, id)).query(&[("alt", "media"), ("supportsAllDrives", "true")])
        };
        let resp = self.send(Api::Drive, rb).await?;
        resp.bytes().await.map(|b| b.to_vec()).map_err(|_| GErr::Network)
    }
}

// ---------------------------------------------------------------- Hàm thuần (có test)

/// JSON `spreadsheets.get` -> lưới ô.
pub fn parse_grid(v: &Value) -> Grid {
    let sheet = &v["sheets"][0];
    let gid = sheet["properties"]["sheetId"].as_i64().unwrap_or(0);
    let mut rows = Vec::new();
    let mut lists: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for row in sheet["data"][0]["rowData"].as_array().into_iter().flatten() {
        let mut cells = Vec::new();
        for (col, c) in row["values"].as_array().into_iter().flatten().enumerate() {
            let chip_uri = c["chipRuns"]
                .as_array()
                .and_then(|runs| runs.iter().find_map(|r| r["chip"]["richLinkProperties"]["uri"].as_str().map(String::from)));
            cells.push(Cell {
                text: c["formattedValue"].as_str().unwrap_or("").to_string(),
                number: c["effectiveValue"]["numberValue"].as_f64(),
                chip_uri,
            });
            let cond = &c["dataValidation"]["condition"];
            if cond["type"].as_str() == Some("ONE_OF_LIST") && !lists.contains_key(&col) {
                let vals: Vec<String> = cond["values"].as_array().into_iter().flatten().filter_map(|x| x["userEnteredValue"].as_str().map(String::from)).collect();
                if !vals.is_empty() {
                    lists.insert(col, vals);
                }
            }
        }
        rows.push(cells);
    }
    Grid { gid, rows, lists }
}

/// Danh sách lệnh `updateCells` cho các ô của một dòng.
pub fn cell_requests(gid: i64, row0: usize, writes: &[CellWrite]) -> Vec<Value> {
    writes
        .iter()
        .map(|w| {
            let (cell, fields) = match &w.value {
                CellValue::Text(t) => (json!({ "userEnteredValue": { "stringValue": t } }), "userEnteredValue"),
                CellValue::Number(n) => (json!({ "userEnteredValue": { "numberValue": n } }), "userEnteredValue"),
                CellValue::Chip(uri) => (
                    json!({ "userEnteredValue": { "stringValue": "@" }, "chipRuns": [ { "chip": { "richLinkProperties": { "uri": uri } } } ] }),
                    "userEnteredValue,chipRuns",
                ),
            };
            json!({
                "updateCells": {
                    "rows": [ { "values": [cell] } ],
                    "fields": fields,
                    "start": { "sheetId": gid, "rowIndex": row0, "columnIndex": w.col },
                }
            })
        })
        .collect()
}

/// Thân yêu cầu `multipart/related` của Drive: phần 1 là metadata JSON, phần 2 là nội dung file.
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
        let b = format!("hoso{:x}{:x}", seed, i);
        if !data.windows(b.len()).any(|w| w == b.as_bytes()) {
            return b;
        }
    }
    format!("hoso-fallback-{seed:x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_classified() {
        let off = r#"{"error":{"status":"PERMISSION_DENIED","details":[{"reason":"SERVICE_DISABLED"}]}}"#;
        assert_eq!(classify(Api::Drive, 403, off), GErr::ApiDisabled(Api::Drive));
        assert_eq!(classify(Api::Sheets, 403, "The caller does not have permission"), GErr::NotShared(Api::Sheets));
        assert_eq!(classify(Api::Drive, 404, ""), GErr::NotFound(Api::Drive));
        assert_eq!(classify(Api::Sheets, 400, "Unable to parse range: X!A:Z"), GErr::BadRange);
        assert_eq!(classify(Api::Sheets, 400, "This operation is not supported for this document"), GErr::NotGoogleSheet);
        assert_eq!(classify(Api::Drive, 403, r#"{"errors":[{"reason":"userRateLimitExceeded"}]}"#), GErr::RateLimited);
        assert_eq!(classify(Api::Drive, 401, ""), GErr::BadKey);
        assert_eq!(classify(Api::Drive, 500, "x"), GErr::Other(Api::Drive, 500));
    }

    #[test]
    fn messages_name_the_fix_without_secrets() {
        let m = GErr::NotShared(Api::Drive).message(Some("sa@x.iam"));
        assert!(m.contains("sa@x.iam") && m.contains("Người chỉnh sửa"), "{m}");
        let m = GErr::NotShared(Api::Sheets).message(None);
        assert!(m.contains("chưa đọc được email"));
        assert!(GErr::ApiDisabled(Api::Drive).message(None).contains("Drive API"));
        assert!(!GErr::ApiDisabled(Api::Drive).message(Some("sa@x.iam")).contains("sa@x.iam"));
    }

    #[test]
    fn grid_json_becomes_cells_with_chips_numbers_and_lists() {
        let v = json!({"sheets":[{"properties":{"sheetId":987,"title":"T"},"data":[{"rowData":[
            {"values":[{"formattedValue":"STT"},{"formattedValue":"Loại"}]},
            {"values":[
              {"formattedValue":"8","effectiveValue":{"numberValue":8}},
              {"formattedValue":"Kiểm định","dataValidation":{"condition":{"type":"ONE_OF_LIST","values":[{"userEnteredValue":"Giấy phép"},{"userEnteredValue":"Kiểm định"}]}}},
              {"formattedValue":"09/12/2026","effectiveValue":{"numberValue":46365}},
              {"formattedValue":"a.pdf","chipRuns":[{"chip":{"richLinkProperties":{"uri":"https://drive.google.com/file/d/ID123456789/view"}}}]}
            ]},
            {}
        ]}]}]});
        let g = parse_grid(&v);
        assert_eq!(g.gid, 987);
        assert_eq!(g.rows.len(), 3);
        assert_eq!(g.rows[1][0].number, Some(8.0));
        assert_eq!(g.rows[1][2].number, Some(46365.0));
        assert_eq!(g.rows[1][3].chip_uri.as_deref(), Some("https://drive.google.com/file/d/ID123456789/view"));
        assert_eq!(g.lists.get(&1).unwrap(), &vec!["Giấy phép".to_string(), "Kiểm định".to_string()]);
        assert!(g.rows[2].is_empty());
        // JSON rỗng không làm panic
        assert!(parse_grid(&json!({})).rows.is_empty());
    }

    #[test]
    fn cell_requests_only_touch_user_entered_value_and_chips() {
        let w = vec![
            CellWrite { col: 6, value: CellValue::Number(46365.0) },
            CellWrite { col: 9, value: CellValue::Chip("https://drive.google.com/file/d/X/view".into()) },
            CellWrite { col: 1, value: CellValue::Text("Hệ thống PCCC".into()) },
        ];
        let r = cell_requests(987, 11, &w);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0]["updateCells"]["fields"], "userEnteredValue");
        assert_eq!(r[0]["updateCells"]["start"], json!({"sheetId":987,"rowIndex":11,"columnIndex":6}));
        assert_eq!(r[0]["updateCells"]["rows"][0]["values"][0]["userEnteredValue"]["numberValue"], 46365.0);
        assert_eq!(r[1]["updateCells"]["fields"], "userEnteredValue,chipRuns");
        assert_eq!(r[1]["updateCells"]["rows"][0]["values"][0]["userEnteredValue"]["stringValue"], "@");
        assert_eq!(r[1]["updateCells"]["rows"][0]["values"][0]["chipRuns"][0]["chip"]["richLinkProperties"]["uri"], "https://drive.google.com/file/d/X/view");
        assert_eq!(r[2]["updateCells"]["rows"][0]["values"][0]["userEnteredValue"]["stringValue"], "Hệ thống PCCC");
    }

    #[test]
    fn multipart_body_is_well_formed_and_boundary_is_unique() {
        let data = b"%PDF-1.4 binary \x00\xff data";
        let b = pick_boundary(data);
        let body = multipart_related(&b, r#"{"name":"a.pdf"}"#, "application/pdf", data);
        let text = String::from_utf8_lossy(&body);
        assert!(text.starts_with(&format!("--{b}\r\nContent-Type: application/json")));
        assert!(text.ends_with(&format!("\r\n--{b}--")));
        assert_eq!(body.windows(data.len()).filter(|w| *w == data).count(), 1);
    }
}
