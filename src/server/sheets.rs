//! Google Sheets access shared by BANQUET sync and the maintenance sheet sources.
//! Token + read range + error classification + link/ID parsing.

use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use crate::server::google_keys::GoogleApp;
use crate::server::google_keys;

#[derive(Serialize)]
struct Claims<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: u64,
    exp: u64,
}

#[derive(Deserialize)]
struct TokenResp {
    access_token: String,
}

#[derive(Deserialize)]
struct ValuesResp<T> {
    values: Option<Vec<Vec<T>>>,
}

#[derive(Deserialize)]
struct MetaResp {
    sheets: Option<Vec<MetaSheet>>,
}

#[derive(Deserialize)]
struct MetaSheet {
    properties: Option<MetaProps>,
}

#[derive(Deserialize)]
struct MetaProps {
    #[serde(rename = "sheetId")]
    sheet_id: Option<i64>,
    title: Option<String>,
    #[serde(rename = "gridProperties")]
    grid: Option<GridProps>,
}

#[derive(Deserialize)]
struct GridProps {
    #[serde(rename = "rowCount")]
    row_count: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SheetError {
    NotShared,
    NotFound,
    BadRange,
    BadKey,
    Network,
    Empty,
    /// Dự án Google Cloud của khóa chưa bật Google Sheets API.
    ApiDisabled,
    /// File là Excel (.xlsx) lưu trên Drive, không phải Google Sheet gốc.
    NotGoogleSheet,
    Other(u16),
}

/// Only the client_email of the key used by `app` (AC-06). Never exposes anything else.
pub fn service_account_email(app: GoogleApp) -> Option<String> {
    google_keys::email_for(app)
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

async fn access_token(client: &reqwest::Client, app: GoogleApp) -> Result<String, SheetError> {
    access_token_scoped(client, app, "https://www.googleapis.com/auth/spreadsheets.readonly").await
}

/// Why a token request failed (no secret inside).
pub enum TokenFail {
    /// The private key cannot be read / used to sign.
    BadPem,
    Network,
    /// The token endpoint answered with an error: (status, body cut to 300 chars).
    Rejected(u16, String),
}

/// Sign a JWT with the given key material and ask the token endpoint for an access token.
/// Never logs the key or the JWT.
pub async fn request_token(
    client_email: &str,
    private_key: &str,
    token_uri: &str,
    scope: &str,
) -> Result<String, TokenFail> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| TokenFail::BadPem)?.as_secs();
    let claims = Claims { iss: client_email, scope, aud: token_uri, iat: now, exp: now + 3600 };
    let enc = jsonwebtoken::EncodingKey::from_rsa_pem(private_key.as_bytes()).map_err(|_| TokenFail::BadPem)?;
    let jwt = jsonwebtoken::encode(&jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256), &claims, &enc)
        .map_err(|_| TokenFail::BadPem)?;

    // The token call never follows a redirect (a valid Google address must not be able to bounce the signed request elsewhere).
    static TOKEN_CLIENT: std::sync::OnceLock<Option<reqwest::Client>> = std::sync::OnceLock::new();
    let client = TOKEN_CLIENT
        .get_or_init(|| reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(20)).build().ok())
        .as_ref()
        .ok_or(TokenFail::Network)?;
    let resp = client
        .post(token_uri)
        .form(&[("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"), ("assertion", jwt.as_str())])
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("sheets: token request failed: {}", e.without_url());
            TokenFail::Network
        })?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("sheets: token error {status}: {}", cut(&body, 300));
        return Err(TokenFail::Rejected(status.as_u16(), cut(&body, 300)));
    }
    let t: TokenResp = resp.json().await.map_err(|_| TokenFail::Rejected(200, "Phản hồi token không đọc được".to_string()))?;
    Ok(t.access_token)
}

/// Lấy token của Service Account (khóa của ứng dụng `app`) cho một (hoặc nhiều, cách nhau bằng dấu cách) scope.
/// Dùng cho app Hồ sơ kỹ thuật (cần quyền ghi Sheet và Drive); các chỗ đọc cũ vẫn chỉ xin quyền đọc.
/// Kết quả (kết nối được / lỗi khóa) được ghi vào trạng thái của khóa.
/// `_client` is kept for the callers; the token call always uses its own no-redirect client (`request_token`).
pub async fn access_token_scoped(_client: &reqwest::Client, app: GoogleApp, scope: &str) -> Result<String, SheetError> {
    google_keys::ensure_fresh().await;
    let key = google_keys::key_for(app)?;
    match request_token(&key.client_email, &key.private_key, &key.token_uri, scope).await {
        Ok(t) => {
            google_keys::record_ok(key.id).await;
            Ok(t)
        }
        Err(TokenFail::Network) => Err(SheetError::Network),
        Err(TokenFail::BadPem) => {
            google_keys::record_error(key.id, "Khóa hỏng: không đọc được private_key").await;
            Err(SheetError::BadKey)
        }
        Err(TokenFail::Rejected(status, body)) => {
            google_keys::record_error(key.id, &format!("Google trả lỗi {status}: {body}")).await;
            Err(SheetError::BadKey)
        }
    }
}

/// Pure: map a Google HTTP failure to a SheetError (AC-05).
pub fn classify(status: u16, body: &str) -> SheetError {
    // 403 vì dự án Google Cloud chưa bật Sheets API: chia sẻ sheet lại cũng không hết lỗi, nên phải báo riêng.
    let api_off = body.contains("SERVICE_DISABLED")
        || body.contains("accessNotConfigured")
        || body.contains("has not been used in project");
    if status == 403 && api_off {
        SheetError::ApiDisabled
    } else if status == 400
        && (body.contains("not supported for this document") || body.contains("FAILED_PRECONDITION"))
    {
        SheetError::NotGoogleSheet
    } else if status == 403 || body.contains("PERMISSION_DENIED") {
        SheetError::NotShared
    } else if status == 404 {
        SheetError::NotFound
    } else if status == 400 && body.contains("Unable to parse range") {
        SheetError::BadRange
    } else if status == 401 {
        SheetError::BadKey
    } else {
        SheetError::Other(status)
    }
}

/// Message of `SheetError::BadKey`. `source_issues::unreadable_code` recognises a key problem by this text.
pub const BAD_KEY_MESSAGE: &str = "Chưa có khóa Service Account dùng được. Admin vào Quản trị › Nguồn dữ liệu › Cài đặt để thêm hoặc thay khóa.";

/// Vietnamese message for the user. Never contains tokens or keys.
pub fn user_message(e: &SheetError, sheet_id: &str, range: &str, sa_email: Option<&str>) -> String {
    match e {
        SheetError::NotShared => format!(
            "Sheet chưa được chia sẻ cho Service Account. Mở sheet, bấm Chia sẻ, thêm email {} với quyền Người chỉnh sửa (Lịch tiệc, Năng Lượng: Người xem là đủ).",
            sa_email.unwrap_or("(chưa đọc được email Service Account)")
        ),
        SheetError::NotFound => format!("Không tìm thấy sheet có ID {sheet_id}. Kiểm tra lại link hoặc ID."),
        SheetError::BadRange => format!("Tên tab hoặc vùng đọc không đúng: {range}"),
        SheetError::BadKey => BAD_KEY_MESSAGE.to_string(),
        SheetError::Network => "Không kết nối được Google. Thử lại sau.".to_string(),
        SheetError::Empty => format!("Sheet không có dữ liệu trong vùng {range}"),
        SheetError::ApiDisabled => {
            "Dự án Google Cloud của khóa này chưa bật Google Sheets API. Bật API đó rồi thử lại (chia sẻ lại sheet sẽ không hết lỗi)."
                .to_string()
        }
        SheetError::NotGoogleSheet => {
            "File này là Excel (.xlsx) lưu trên Drive, không phải Google Sheet gốc. Mở file, chọn Tệp → Lưu dưới dạng Google Trang tính, rồi dùng ID của file mới."
                .to_string()
        }
        SheetError::Other(s) => format!("Google trả lỗi {s}. Thử lại sau."),
    }
}

/// Rút gọn vùng đọc toàn cột ("Tab!A:Z") thành vùng có giới hạn dòng ("Tab!A1:Z{max_rows}") để kiểm tra nhanh.
/// Vùng đã có số dòng hoặc chỉ là tên tab thì giữ nguyên.
pub fn preview_range(range: &str, max_rows: usize) -> String {
    let (prefix, cells) = match range.rfind('!') {
        Some(p) => (&range[..=p], &range[p + 1..]),
        None => ("", range),
    };
    let is_col = |s: &str| !s.is_empty() && s.len() <= 3 && s.chars().all(|c| c.is_ascii_alphabetic());
    match cells.split_once(':') {
        Some((a, b)) if is_col(a) && is_col(b) => format!("{prefix}{a}1:{b}{max_rows}"),
        _ => range.to_string(),
    }
}

fn valid_sheet_id(s: &str) -> bool {
    (20..=100).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Link or bare ID -> sheet ID (AC-02).
pub fn parse_sheet_input(input: &str) -> Result<String, String> {
    const ERR: &str = "Link/ID Google Sheet không hợp lệ";
    let t = input.trim();
    // Accepts /spreadsheets/d/<ID>, /spreadsheets/u/<n>/d/<ID> and /u/<n>/spreadsheets/d/<ID>.
    let candidate = match t.find("/spreadsheets/") {
        Some(p) => {
            let mut rest = &t[p + "/spreadsheets/".len()..];
            if let Some(after_u) = rest.strip_prefix("u/") {
                let digits = after_u.chars().take_while(|c| c.is_ascii_digit()).count();
                if digits > 0 && after_u[digits..].starts_with('/') {
                    rest = &after_u[digits + 1..];
                }
            }
            match rest.strip_prefix("d/") {
                Some(r) => &r[..r.find(['/', '?', '#']).unwrap_or(r.len())],
                None => "",
            }
        }
        None => t,
    };
    if valid_sheet_id(candidate) {
        Ok(candidate.to_string())
    } else {
        Err(ERR.to_string())
    }
}

/// 0 -> "A", 25 -> "Z", 26 -> "AA".
pub fn column_letter(index: usize) -> String {
    let mut n = index + 1;
    let mut s = String::new();
    while n > 0 {
        let r = (n - 1) % 26;
        s.insert(0, (b'A' + r as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

/// Read one range. Rows are returned as Google gives them (ragged).
pub async fn fetch_values(app: GoogleApp, sheet_id: &str, range: &str) -> Result<Vec<Vec<String>>, SheetError> {
    read_range(app, sheet_id, range, &[]).await
}

/// Same, but number cells come as numbers (no "3.379" vs "3,379" guessing) and date cells as Google serial numbers,
/// so the result does not depend on how the sheet formats them.
pub async fn fetch_cells(app: GoogleApp, sheet_id: &str, range: &str) -> Result<Vec<Vec<serde_json::Value>>, SheetError> {
    read_range(app, sheet_id, range, &[("valueRenderOption", "UNFORMATTED_VALUE"), ("dateTimeRenderOption", "SERIAL_NUMBER")]).await
}

/// `<base>/v4/spreadsheets/<parts...>`; path_segments_mut percent-encodes tab names with spaces/Vietnamese.
/// GOOGLE_SHEETS_API_BASE is for tests only (local mock); default is the real API.
pub(crate) fn api_url(parts: &[&str]) -> Result<reqwest::Url, SheetError> {
    let base = std::env::var("GOOGLE_SHEETS_API_BASE")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "https://sheets.googleapis.com".to_string());
    let mut url = reqwest::Url::parse(&format!("{}/v4/spreadsheets", base.trim_end_matches('/')))
        .map_err(|_| SheetError::Network)?;
    url.path_segments_mut().map_err(|_| SheetError::Network)?.extend(parts);
    Ok(url)
}

pub(crate) fn http_client() -> Result<reqwest::Client, SheetError> {
    reqwest::Client::builder().timeout(Duration::from_secs(20)).build().map_err(|_| SheetError::Network)
}

async fn read_range<T: serde::de::DeserializeOwned>(
    app: GoogleApp,
    sheet_id: &str,
    range: &str,
    options: &[(&str, &str)],
) -> Result<Vec<Vec<T>>, SheetError> {
    let client = http_client()?;
    let token = access_token(&client, app).await?;
    read_range_with(&client, &token, sheet_id, range, options).await
}

/// `read_range` with a token the caller already has (write flows read, write and read again with one token).
pub(crate) async fn read_range_with<T: serde::de::DeserializeOwned>(
    client: &reqwest::Client,
    token: &str,
    sheet_id: &str,
    range: &str,
    options: &[(&str, &str)],
) -> Result<Vec<Vec<T>>, SheetError> {
    let mut url = api_url(&[sheet_id, "values", range])?;
    if !options.is_empty() {
        url.query_pairs_mut().extend_pairs(options);
    }

    let resp = client.get(url).bearer_auth(token).send().await.map_err(|e| {
        tracing::warn!("sheets: read request failed: {}", e.without_url());
        SheetError::Network
    })?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("sheets: read error {status}: {}", cut(&body, 300));
        return Err(classify(status.as_u16(), &body));
    }
    let v: ValuesResp<T> = resp.json().await.map_err(|_| SheetError::Other(200))?;
    Ok(v.values.unwrap_or_default())
}

/// Tab name of an A1 range ("Tab 1!A:Z" or "'Tab 1'!A:Z" -> "Tab 1"); `None` when the range has no tab part.
pub fn range_tab(range: &str) -> Option<String> {
    // Dấu ! cuối cùng: tên tab có thể chứa dấu !, phần ô thì không
    let (tab, _) = range.rsplit_once('!')?;
    let tab = tab.trim();
    let tab = tab.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')).unwrap_or(tab);
    let tab = tab.replace("''", "'");
    (!tab.is_empty()).then_some(tab)
}

/// A plain A1 range without a tab ("A:Z", "A1:C9", "$B$2", "5:9"), as opposed to a named range ("MyRange", "ABC").
/// A part is a column ("A", "XFD": 1-3 letters, at most column XFD), a cell ("A1") or a row number ("5").
/// A letters-only part is a column only when it is a real column of the sheet, but a bare name such as "ABC"
/// is also a legal named range; a lone letters-only range (no ":") is therefore treated as a named range,
/// and only a pair like "A:Z" counts as columns.
fn is_plain_a1(range: &str) -> bool {
    let range = range.trim();
    let parts: Vec<&str> = range.split(':').collect();
    let part_ok = |p: &str| {
        let p = p.replace('$', "");
        let letters = p.chars().take_while(|c| c.is_ascii_alphabetic()).count();
        let digits = &p[letters..];
        let col_ok = letters <= 3 && (letters == 0 || column_index(&p[..letters]) <= 16384);
        !p.is_empty() && col_ok && digits.chars().all(|c| c.is_ascii_digit())
    };
    let letters_only = |p: &str| {
        let p = p.replace('$', "");
        !p.is_empty() && p.chars().all(|c| c.is_ascii_alphabetic())
    };
    if parts.len() == 1 && letters_only(parts[0]) {
        return false;
    }
    parts.len() <= 2 && parts.iter().all(|p| part_ok(p))
}

/// 1-based column number of letters ("A" = 1, "Z" = 26, "AA" = 27, "XFD" = 16384).
fn column_index(letters: &str) -> u32 {
    letters.to_ascii_uppercase().bytes().fold(0, |n, b| n * 26 + (b - b'A' + 1) as u32)
}

/// Pick the `sheetId` (gid) of the tab named in `range`, or of the first tab when the range names none.
/// A named range (no tab part, not plain A1) says nothing about the tab: no gid rather than a wrong one.
pub fn pick_gid(sheets: &[(Option<i64>, Option<String>)], range: &str) -> Option<i64> {
    match range_tab(range) {
        Some(tab) => sheets
            .iter()
            .find(|(_, t)| t.as_deref() == Some(tab.as_str()))
            .or_else(|| sheets.iter().find(|(_, t)| t.as_deref().is_some_and(|t| t.eq_ignore_ascii_case(&tab))))
            .and_then(|(id, _)| *id),
        None if is_plain_a1(range) => sheets.first().and_then(|(id, _)| *id),
        None => None,
    }
}

/// gid of the tab behind `range` (Sheets API `spreadsheets.get`, metadata only; same read-only scope).
pub async fn tab_gid(app: GoogleApp, sheet_id: &str, range: &str) -> Result<Option<i64>, SheetError> {
    let client = http_client()?;
    let token = access_token(&client, app).await?;
    Ok(tab_with(&client, &token, sheet_id, range).await?.map(|(gid, _)| gid))
}

async fn tab_props(client: &reqwest::Client, token: &str, sheet_id: &str) -> Result<Vec<MetaProps>, SheetError> {
    let mut url = api_url(&[sheet_id])?;
    url.query_pairs_mut().append_pair("fields", "sheets.properties(sheetId,title,gridProperties(rowCount))");
    let resp = client.get(url).bearer_auth(token).send().await.map_err(|e| {
        tracing::warn!("sheets: metadata request failed: {}", e.without_url());
        SheetError::Network
    })?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("sheets: metadata error {status}: {}", cut(&body, 300));
        return Err(classify(status.as_u16(), &body));
    }
    let meta: MetaResp = resp.json().await.map_err(|_| SheetError::Other(200))?;
    Ok(meta.sheets.unwrap_or_default().into_iter().filter_map(|s| s.properties).collect())
}

/// Tên file Google Sheet.
pub async fn ten_file(app: GoogleApp, sheet_id: &str) -> Result<String, SheetError> {
    let client = http_client()?;
    let token = access_token(&client, app).await?;
    let mut url = api_url(&[sheet_id])?;
    url.query_pairs_mut().append_pair("fields", "properties(title)");
    let resp = client.get(url).bearer_auth(token).send().await.map_err(|_| SheetError::Network)?;
    if !resp.status().is_success() {
        let status = resp.status();
        return Err(classify(status.as_u16(), &resp.text().await.unwrap_or_default()));
    }
    let v: serde_json::Value = resp.json().await.map_err(|_| SheetError::Other(200))?;
    Ok(v["properties"]["title"].as_str().unwrap_or_default().to_string())
}

/// Every tab of the file: (title, number of rows), in the order of the file.
pub async fn tabs(app: GoogleApp, sheet_id: &str) -> Result<Vec<(String, usize)>, SheetError> {
    let client = http_client()?;
    let token = access_token(&client, app).await?;
    let props = tab_props(&client, &token, sheet_id).await?;
    Ok(props.into_iter().filter_map(|p| Some((p.title?, p.grid.and_then(|g| g.row_count).unwrap_or(0)))).collect())
}

/// (gid, number of rows of the tab) behind `range`; `None` when the tab is unknown.
pub(crate) async fn tab_with(client: &reqwest::Client, token: &str, sheet_id: &str, range: &str) -> Result<Option<(i64, usize)>, SheetError> {
    let props = tab_props(client, token, sheet_id).await?;
    let list: Vec<(Option<i64>, Option<String>)> = props.iter().map(|p| (p.sheet_id, p.title.clone())).collect();
    Ok(pick_gid(&list, range).map(|gid| {
        let rows = props.iter().find(|p| p.sheet_id == Some(gid)).and_then(|p| p.grid.as_ref()).and_then(|g| g.row_count);
        (gid, rows.unwrap_or(0))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_tab_and_gid_pick() {
        assert_eq!(range_tab("Lịch sử!A:Z").as_deref(), Some("Lịch sử"));
        assert_eq!(range_tab("'Tab o''k'!A1:B2").as_deref(), Some("Tab o'k"));
        assert_eq!(range_tab("A:Z"), None);
        let l = vec![(Some(0), Some("Một".to_string())), (Some(77), Some("Hai".to_string()))];
        assert_eq!(pick_gid(&l, "Hai!A:Z"), Some(77));
        assert_eq!(pick_gid(&l, "A:Z"), Some(0));
        assert_eq!(pick_gid(&l, "Ba!A:Z"), None);
        assert_eq!(pick_gid(&[], "A:Z"), None);
        assert_eq!(pick_gid(&l, "hai!A:Z"), Some(77), "tab names are case-insensitive");
        assert_eq!(pick_gid(&l, "A1:C9"), Some(0));
        assert_eq!(pick_gid(&l, "DanhSachThietBi"), None, "named range: tab unknown");
        assert_eq!(pick_gid(&l, "ABC"), None, "a short letters-only name is a named range, not a column (RV-3-02)");
        assert_eq!(pick_gid(&l, "Abc"), None);
        assert_eq!(pick_gid(&l, "ZZZZ:ZZZZ"), None, "past column XFD");
        assert_eq!(pick_gid(&l, "$A$1:$C$9"), Some(0));
        assert_eq!(pick_gid(&l, "B:B"), Some(0));
        assert_eq!(pick_gid(&l, "5:9"), Some(0), "row range");
    }

    const ID: &str = "TEST_sheet_id_0123456789abcdefABCDEF";

    #[test]
    fn parse_links_and_ids() {
        assert_eq!(parse_sheet_input(&format!("https://docs.google.com/spreadsheets/d/{ID}/edit?gid=0#gid=0")).unwrap(), ID);
        assert_eq!(parse_sheet_input(&format!("https://docs.google.com/spreadsheets/d/{ID}")).unwrap(), ID);
        assert_eq!(parse_sheet_input(&format!("  {ID} ")).unwrap(), ID);
        assert!(parse_sheet_input("hello world").is_err());
        assert!(parse_sheet_input("abc123").is_err());
        assert!(parse_sheet_input("").is_err());
        assert_eq!(parse_sheet_input("x").unwrap_err(), "Link/ID Google Sheet không hợp lệ");
    }

    #[test]
    fn parse_link_with_account_index() {
        let l = format!("https://docs.google.com/spreadsheets/u/1/d/{ID}/edit?gid=0");
        assert_eq!(parse_sheet_input(&l).unwrap(), ID);
        assert!(parse_sheet_input(&format!("https://docs.google.com/spreadsheets/u/x/d/{ID}/edit")).is_err());
    }

    #[test]
    fn parse_link_with_user_prefix() {
        // Real links with account index look like /spreadsheets/u/0/d/<ID>/edit
        // and /u/0/spreadsheets/d/<ID>/edit; the PRD wants the latter style accepted.
        let l = format!("https://docs.google.com/u/0/spreadsheets/d/{ID}/edit");
        assert_eq!(parse_sheet_input(&l).unwrap(), ID);
    }

    #[test]
    fn classify_cases() {
        assert_eq!(classify(403, ""), SheetError::NotShared);
        assert_eq!(classify(200, "PERMISSION_DENIED"), SheetError::NotShared);
        assert_eq!(classify(404, ""), SheetError::NotFound);
        assert_eq!(classify(400, "Unable to parse range: X"), SheetError::BadRange);
        assert_eq!(classify(401, ""), SheetError::BadKey);
        assert_eq!(classify(500, "x"), SheetError::Other(500));
        assert_eq!(classify(400, "other"), SheetError::Other(400));
    }

    #[test]
    fn classify_api_disabled_and_xlsx() {
        let off = r#"{"error":{"code":403,"status":"PERMISSION_DENIED","details":[{"reason":"SERVICE_DISABLED"}]}}"#;
        assert_eq!(classify(403, off), SheetError::ApiDisabled);
        assert_eq!(classify(403, "The caller does not have permission"), SheetError::NotShared);
        assert_eq!(classify(403, ""), SheetError::NotShared);
        assert_eq!(
            classify(400, "This operation is not supported for this document"),
            SheetError::NotGoogleSheet
        );
        assert_eq!(classify(400, r#"{"status":"FAILED_PRECONDITION"}"#), SheetError::NotGoogleSheet);
        assert!(user_message(&SheetError::ApiDisabled, ID, "A:Z", Some("sa@x.iam")).contains("Google Sheets API"));
        // Không được bảo người dùng share lại khi lỗi là API chưa bật
        assert!(!user_message(&SheetError::ApiDisabled, ID, "A:Z", Some("sa@x.iam")).contains("sa@x.iam"));
        assert!(user_message(&SheetError::NotGoogleSheet, ID, "A:Z", None).contains(".xlsx"));
    }

    #[test]
    fn preview_range_limits_rows() {
        assert_eq!(preview_range("A:Z", 60), "A1:Z60");
        assert_eq!(preview_range("Sheet1!A:Z", 61), "Sheet1!A1:Z61");
        assert_eq!(preview_range("'Danh sách'!A:AB", 60), "'Danh sách'!A1:AB60");
        assert_eq!(preview_range("Sheet1!A2:F500", 60), "Sheet1!A2:F500");
        assert_eq!(preview_range("Sheet1", 60), "Sheet1");
        assert_eq!(preview_range("'Tab: 1'!A:C", 10), "'Tab: 1'!A1:C10");
    }

    #[test]
    fn messages() {
        let m = user_message(&SheetError::NotShared, ID, "A:Z", Some("sa@x.iam"));
        assert!(m.contains("chưa được chia sẻ") && m.contains("sa@x.iam"), "{m}");
        let m = user_message(&SheetError::NotShared, ID, "A:Z", None);
        assert!(m.contains("chưa đọc được email"));
        assert!(user_message(&SheetError::NotFound, ID, "A:Z", None).contains(ID));
        assert!(user_message(&SheetError::BadRange, ID, "Tab!A:Z", None).contains("Tên tab hoặc vùng đọc không đúng"));
        assert!(user_message(&SheetError::BadKey, ID, "A:Z", None).contains("Nguồn dữ liệu › Cài đặt"));
        assert!(user_message(&SheetError::Network, ID, "A:Z", None).contains("Không kết nối được Google"));
        assert!(user_message(&SheetError::Empty, ID, "A:Z", None).contains("Sheet không có dữ liệu trong vùng A:Z"));
    }

    #[test]
    fn column_letters() {
        assert_eq!(column_letter(0), "A");
        assert_eq!(column_letter(25), "Z");
        assert_eq!(column_letter(26), "AA");
        assert_eq!(column_letter(51), "AZ");
        assert_eq!(column_letter(52), "BA");
    }
}
