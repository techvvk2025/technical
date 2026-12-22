//! Máy chủ Google GIẢ dùng trong test (chỉ bản biên dịch test): nhớ thư mục/file trong bộ nhớ, ghi lại các lệnh ghi Sheet.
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

#[derive(Clone, Debug)]
pub struct FFile {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub parents: Vec<String>,
    pub modified: String,
    pub trashed: bool,
    pub data: Vec<u8>,
}

#[derive(Default)]
pub struct Fake {
    pub sheet: Value,
    pub batches: Vec<Value>,
    pub files: Vec<FFile>,
    pub next: u32,
    pub fail_batch: bool,
    pub can_edit_sheet: bool,
    /// Tab riêng theo tên (vd "HUONG DAN VAN HANH"); tab không có ở đây trả `sheet`.
    pub tabs: HashMap<String, Value>,
    /// true: tab không có trong `tabs` (và khác tên tab của `sheet`) trả lỗi 400 như Google khi sai tên tab.
    pub strict_tabs: bool,
    /// Các lệnh ghi theo thứ tự, kèm tên tab của sheetId (để test biết ghi vào tab nào).
    pub writes_by_gid: Vec<(i64, Value)>,
}

pub type Shared = Arc<Mutex<Fake>>;

pub const FOLDER: &str = "application/vnd.google-apps.folder";

impl Fake {
    pub fn add_folder(&mut self, id: &str, name: &str, parent: Option<&str>) {
        self.files.push(FFile { id: id.into(), name: name.into(), mime: FOLDER.into(), parents: parent.map(|p| vec![p.to_string()]).unwrap_or_default(), modified: "2026-01-01T00:00:00Z".into(), trashed: false, data: vec![] });
    }
    pub fn add_file(&mut self, id: &str, name: &str, parent: &str, modified: &str, data: &[u8]) {
        self.files.push(FFile { id: id.into(), name: name.into(), mime: "application/pdf".into(), parents: vec![parent.into()], modified: modified.into(), trashed: false, data: data.to_vec() });
    }
    pub fn children_of(&self, parent: &str) -> Vec<&FFile> {
        self.files.iter().filter(|f| f.parents.iter().any(|p| p == parent) && !f.trashed).collect()
    }
}

fn file_json(f: &FFile) -> Value {
    json!({ "id": f.id, "name": f.name, "mimeType": f.mime, "modifiedTime": f.modified, "size": f.data.len().to_string(), "parents": f.parents, "trashed": f.trashed,
            "capabilities": { "canEdit": true, "canAddChildren": true } })
}

async fn sheet_get(State(s): State<Shared>, Path(_id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let f = s.lock().unwrap();
    // "'TÊN TAB'!A:Z" -> "TÊN TAB"
    let range = q.get("ranges").cloned().unwrap_or_default();
    let tab = range.rsplit_once('!').map(|(t, _)| t.trim_matches('\'').replace("''", "'")).unwrap_or_default();
    if let Some(v) = f.tabs.get(&tab) {
        return Json(v.clone()).into_response();
    }
    if f.strict_tabs && f.sheet["sheets"][0]["properties"]["title"].as_str() != Some(tab.as_str()) {
        return (StatusCode::BAD_REQUEST, format!("Unable to parse range: {range}")).into_response();
    }
    Json(f.sheet.clone()).into_response()
}

async fn sheet_post(State(s): State<Shared>, Path(seg): Path<String>, Json(body): Json<Value>) -> Response {
    let mut f = s.lock().unwrap();
    if !seg.ends_with(":batchUpdate") {
        return StatusCode::NOT_FOUND.into_response();
    }
    if f.fail_batch {
        return (StatusCode::FORBIDDEN, "PERMISSION_DENIED").into_response();
    }
    for r in body["requests"].as_array().into_iter().flatten() {
        let gid = r["updateCells"]["start"]["sheetId"].as_i64().unwrap_or(-1);
        f.writes_by_gid.push((gid, r.clone()));
    }
    f.batches.push(body);
    Json(json!({})).into_response()
}

async fn drive_list(State(s): State<Shared>, Query(q): Query<HashMap<String, String>>) -> Response {
    let f = s.lock().unwrap();
    let query = q.get("q").cloned().unwrap_or_default();
    let parent = query.split('\'').nth(1).unwrap_or("").to_string();
    let only_folders = query.contains("mimeType");
    let files: Vec<Value> = f.children_of(&parent).into_iter().filter(|x| !only_folders || x.mime == FOLDER).map(file_json).collect();
    Json(json!({ "files": files })).into_response()
}

async fn drive_get(State(s): State<Shared>, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let f = s.lock().unwrap();
    let Some(file) = f.files.iter().find(|x| x.id == id) else { return (StatusCode::NOT_FOUND, "not found").into_response() };
    if q.get("alt").map(|a| a == "media").unwrap_or(false) {
        return file.data.clone().into_response();
    }
    let mut j = file_json(file);
    // Sheet cũng là một "file" khi hỏi quyền
    if file.mime == "application/vnd.google-apps.spreadsheet" {
        j["capabilities"]["canEdit"] = json!(f.can_edit_sheet);
    }
    Json(j).into_response()
}

async fn drive_create(State(s): State<Shared>, Json(body): Json<Value>) -> Response {
    let mut f = s.lock().unwrap();
    f.next += 1;
    let id = format!("NEWID{:04}", f.next);
    let parent = body["parents"][0].as_str().unwrap_or("").to_string();
    f.add_folder(&id, body["name"].as_str().unwrap_or(""), Some(&parent));
    Json(json!({ "id": id, "name": body["name"] })).into_response()
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

async fn drive_upload(State(s): State<Shared>, headers: HeaderMap, body: Bytes) -> Response {
    let ct = headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let Some(boundary) = ct.split("boundary=").nth(1) else { return StatusCode::BAD_REQUEST.into_response() };
    let b = body.to_vec();
    let delim = format!("--{boundary}");
    // phần 1: metadata
    let p1 = find(&b, b"\r\n\r\n", 0).unwrap() + 4;
    let e1 = find(&b, format!("\r\n{delim}").as_bytes(), p1).unwrap();
    let meta: Value = serde_json::from_slice(&b[p1..e1]).unwrap();
    // phần 2: nội dung
    let h2 = find(&b, b"\r\n\r\n", e1).unwrap() + 4;
    let end = find(&b, format!("\r\n{delim}--").as_bytes(), h2).unwrap();
    let data = b[h2..end].to_vec();
    let mut f = s.lock().unwrap();
    f.next += 1;
    let id = format!("FILEID{:04}", f.next);
    let parent = meta["parents"][0].as_str().unwrap_or("").to_string();
    f.add_file(&id, meta["name"].as_str().unwrap_or(""), &parent, "2026-12-13T01:00:00Z", &data);
    Json(json!({ "id": id, "name": meta["name"] })).into_response()
}

/// Bật máy giả trên cổng ngẫu nhiên; trả về địa chỉ gốc và trạng thái dùng chung.
pub async fn start() -> (String, Shared) {
    start_on(0).await
}

/// Như `start` nhưng chọn cổng (0 = ngẫu nhiên). Dùng cho test chạy tay để chụp màn hình giao diện.
pub async fn start_on(port: u16) -> (String, Shared) {
    let shared: Shared = Arc::new(Mutex::new(Fake { can_edit_sheet: true, ..Default::default() }));
    let app = Router::new()
        .route("/v4/spreadsheets/{seg}", get(sheet_get).post(sheet_post))
        .route("/drive/v3/files", get(drive_list).post(drive_create))
        .route("/drive/v3/files/{id}", get(drive_get))
        .route("/upload/drive/v3/files", post(drive_upload))
        .route("/token", post(|| async { Json(json!({ "access_token": "fake-token", "expires_in": 3600 })) }))
        .with_state(shared.clone());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (format!("http://{addr}"), shared)
}
