//! Máy chủ Google GIẢ dùng trong test (chỉ bản biên dịch test): nhớ ô Sheet, thư mục/file Drive trong bộ nhớ.
//! Nó chỉ mô phỏng hình dạng yêu cầu/phản hồi theo tài liệu Google; KHÔNG chứng minh Google thật xử lý giống vậy.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

pub const FOLDER: &str = "application/vnd.google-apps.folder";

#[derive(Clone, Debug)]
pub struct FFile {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub parents: Vec<String>,
    pub data: Vec<u8>,
}

#[derive(Default)]
pub struct Fake {
    pub tab: String,
    pub rows: Vec<Vec<String>>,
    pub files: Vec<FFile>,
    pub next: u32,
    pub fail_sheet: bool,
    pub fail_drive: bool,
    /// valueInputOption của từng lệnh ghi (phải luôn là RAW)
    pub input_options: Vec<String>,
    pub writes: usize,
    pub appends: usize,
    /// Số cột của lưới (0 = không giới hạn). Ghi vào ô ngoài lưới bị từ chối như Google thật.
    pub cols: usize,
    pub grid_expansions: usize,
}

pub type Shared = Arc<Mutex<Fake>>;

impl Fake {
    pub fn add_folder(&mut self, id: &str, name: &str, parent: Option<&str>) {
        self.files.push(FFile { id: id.into(), name: name.into(), mime: FOLDER.into(), parents: parent.map(|p| vec![p.to_string()]).unwrap_or_default(), data: vec![] });
    }
    pub fn children_of(&self, parent: &str) -> Vec<&FFile> {
        self.files.iter().filter(|f| f.parents.iter().any(|p| p == parent)).collect()
    }
    /// Đường dẫn "a/b/c" của một file (từ thư mục gốc không có cha).
    pub fn path_of(&self, id: &str) -> String {
        let mut parts = Vec::new();
        let mut cur = self.files.iter().find(|f| f.id == id);
        while let Some(f) = cur {
            parts.push(f.name.clone());
            cur = f.parents.first().and_then(|p| self.files.iter().find(|x| &x.id == p));
        }
        parts.reverse();
        parts.join("/")
    }
    pub fn cell(&self, row1: usize, col0: usize) -> String {
        self.rows.get(row1 - 1).and_then(|r| r.get(col0)).cloned().unwrap_or_default()
    }
}

fn col_index(letters: &str) -> usize {
    letters.bytes().fold(0usize, |a, b| a * 26 + (b - b'A') as usize + 1) - 1
}

/// `'Tab'!A5:K5` hoặc `'Tab'!P7` -> (dòng 1-based, cột 0-based của ô đầu)
fn parse_start(range: &str) -> Option<(usize, usize)> {
    let a1 = range.rsplit('!').next()?;
    let first = a1.split(':').next()?;
    let letters: String = first.chars().take_while(|c| c.is_ascii_uppercase()).collect();
    let digits: String = first.chars().skip(letters.len()).collect();
    Some((digits.parse().ok()?, col_index(&letters)))
}

async fn sheet_meta(State(s): State<Shared>, Path(_id): Path<String>) -> Response {
    let f = s.lock().unwrap();
    if f.fail_sheet {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    let cols = if f.cols == 0 { 1000 } else { f.cols };
    Json(json!({ "sheets": [{ "properties": { "sheetId": 7, "title": f.tab, "gridProperties": { "rowCount": 1000, "columnCount": cols } } }] })).into_response()
}

async fn values_get(State(s): State<Shared>, Path((_id, range)): Path<(String, String)>) -> Response {
    let f = s.lock().unwrap();
    if f.fail_sheet {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    if !range.contains(&f.tab) {
        return (StatusCode::BAD_REQUEST, "Unable to parse range").into_response();
    }
    // Google bỏ các ô trống ở cuối dòng và bỏ dòng trống ở cuối bảng
    let mut rows: Vec<Vec<String>> = f.rows.iter().map(|r| {
        let mut r = r.clone();
        while r.last().is_some_and(|c| c.is_empty()) {
            r.pop();
        }
        r
    }).collect();
    while rows.last().is_some_and(|r| r.is_empty()) {
        rows.pop();
    }
    Json(json!({ "range": range, "majorDimension": "ROWS", "values": rows })).into_response()
}

async fn values_batch(State(s): State<Shared>, Path(_id): Path<String>, Json(body): Json<Value>) -> Response {
    let mut f = s.lock().unwrap();
    if f.fail_sheet {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    f.input_options.push(body["valueInputOption"].as_str().unwrap_or("").to_string());
    f.writes += 1;
    for d in body["data"].as_array().cloned().unwrap_or_default() {
        if f.cols > 0 {
            let start = parse_start(d["range"].as_str().unwrap_or("")).map(|x| x.1).unwrap_or(0);
            let width = d["values"].as_array().into_iter().flatten().map(|r| r.as_array().map_or(0, |a| a.len())).max().unwrap_or(0);
            if start + width > f.cols {
                return (StatusCode::BAD_REQUEST, format!("Range exceeds grid limits. Max columns: {}", f.cols)).into_response();
            }
        }
        let Some((row1, col0)) = parse_start(d["range"].as_str().unwrap_or("")) else { return (StatusCode::BAD_REQUEST, "Unable to parse range").into_response() };
        for (i, vals) in d["values"].as_array().cloned().unwrap_or_default().into_iter().enumerate() {
            let r = row1 - 1 + i;
            while f.rows.len() <= r {
                f.rows.push(Vec::new());
            }
            for (j, v) in vals.as_array().cloned().unwrap_or_default().into_iter().enumerate() {
                let c = col0 + j;
                while f.rows[r].len() <= c {
                    f.rows[r].push(String::new());
                }
                f.rows[r][c] = v.as_str().unwrap_or("").to_string();
            }
        }
    }
    Json(json!({})).into_response()
}

/// `POST /v4/spreadsheets/{id}:batchUpdate` — chỉ hiểu appendDimension COLUMNS.
async fn sheet_op(State(s): State<Shared>, Path(op): Path<String>, Json(body): Json<Value>) -> Response {
    if !op.ends_with(":batchUpdate") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let mut f = s.lock().unwrap();
    for r in body["requests"].as_array().cloned().unwrap_or_default() {
        let a = &r["appendDimension"];
        if a["dimension"] == "COLUMNS" {
            f.cols += a["length"].as_u64().unwrap_or(0) as usize;
            f.grid_expansions += 1;
        }
    }
    Json(json!({})).into_response()
}

async fn values_post(State(s): State<Shared>, Path((_id, range)): Path<(String, String)>, Query(q): Query<HashMap<String, String>>, Json(body): Json<Value>) -> Response {
    let mut f = s.lock().unwrap();
    if f.fail_sheet {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    if !range.ends_with(":append") {
        return StatusCode::NOT_FOUND.into_response();
    }
    f.input_options.push(q.get("valueInputOption").cloned().unwrap_or_default());
    f.appends += 1;
    for vals in body["values"].as_array().cloned().unwrap_or_default() {
        f.rows.push(vals.as_array().cloned().unwrap_or_default().into_iter().map(|v| v.as_str().unwrap_or("").to_string()).collect());
    }
    Json(json!({})).into_response()
}

fn file_json(f: &FFile) -> Value {
    json!({ "id": f.id, "name": f.name, "mimeType": f.mime, "parents": f.parents, "capabilities": { "canAddChildren": true } })
}

async fn drive_list(State(s): State<Shared>, Query(q): Query<HashMap<String, String>>) -> Response {
    let f = s.lock().unwrap();
    if f.fail_drive {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    let query = q.get("q").cloned().unwrap_or_default();
    let parent = query.split('\'').nth(1).unwrap_or("").to_string();
    let name = query.split("name = '").nth(1).map(|r| r.trim_end_matches('\'').replace("\\'", "'").replace("\\\\", "\\"));
    let files: Vec<Value> = f.children_of(&parent).into_iter().filter(|x| x.mime == FOLDER && name.as_ref().map_or(true, |n| &x.name == n)).map(file_json).collect();
    Json(json!({ "files": files })).into_response()
}

async fn drive_get(State(s): State<Shared>, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let f = s.lock().unwrap();
    if f.fail_drive {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    let Some(file) = f.files.iter().find(|x| x.id == id) else { return (StatusCode::NOT_FOUND, "not found").into_response() };
    if q.get("alt").is_some_and(|a| a == "media") {
        return file.data.clone().into_response();
    }
    Json(file_json(file)).into_response()
}

async fn drive_create(State(s): State<Shared>, Json(body): Json<Value>) -> Response {
    let mut f = s.lock().unwrap();
    if f.fail_drive {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    f.next += 1;
    let id = format!("NEWFOLDER{:04}", f.next);
    let parent = body["parents"][0].as_str().unwrap_or("").to_string();
    f.add_folder(&id, body["name"].as_str().unwrap_or(""), Some(&parent));
    Json(json!({ "id": id, "name": body["name"] })).into_response()
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

async fn drive_upload(State(s): State<Shared>, headers: HeaderMap, body: Bytes) -> Response {
    if s.lock().unwrap().fail_drive {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    let ct = headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let Some(boundary) = ct.split("boundary=").nth(1) else { return StatusCode::BAD_REQUEST.into_response() };
    let b = body.to_vec();
    let delim = format!("--{boundary}");
    let p1 = find(&b, b"\r\n\r\n", 0).unwrap() + 4;
    let e1 = find(&b, format!("\r\n{delim}").as_bytes(), p1).unwrap();
    let meta: Value = serde_json::from_slice(&b[p1..e1]).unwrap();
    let h2 = find(&b, b"\r\n\r\n", e1).unwrap() + 4;
    let end = find(&b, format!("\r\n{delim}--").as_bytes(), h2).unwrap();
    let data = b[h2..end].to_vec();
    let mut f = s.lock().unwrap();
    f.next += 1;
    let id = format!("FILEID{:04}", f.next);
    let parent = meta["parents"][0].as_str().unwrap_or("").to_string();
    f.files.push(FFile { id: id.clone(), name: meta["name"].as_str().unwrap_or("").to_string(), mime: "image/jpeg".into(), parents: vec![parent], data });
    Json(json!({ "id": id, "name": meta["name"] })).into_response()
}

/// Bật máy giả trên cổng chọn trước (0 = ngẫu nhiên); trả về địa chỉ gốc và trạng thái dùng chung.
pub async fn start_on(port: u16, tab: &str) -> (String, Shared) {
    let shared: Shared = Arc::new(Mutex::new(Fake { tab: tab.to_string(), ..Default::default() }));
    let app = Router::new()
        .route("/v4/spreadsheets/{id}", get(sheet_meta).post(sheet_op))
        .route("/v4/spreadsheets/{id}/values:batchUpdate", post(values_batch))
        .route("/v4/spreadsheets/{id}/values/{*range}", get(values_get).post(values_post))
        .route("/drive/v3/files", get(drive_list).post(drive_create))
        .route("/drive/v3/files/{id}", get(drive_get))
        .route("/upload/drive/v3/files", post(drive_upload))
        .with_state(shared.clone());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (format!("http://{addr}"), shared)
}

pub async fn start(tab: &str) -> (String, Shared) {
    start_on(0, tab).await
}
