//! Đọc và ghi một vùng của Google Sheet bằng một token có quyền ghi. Tách thành trait `Bang` để kiểm thử bằng Sheet giả.

use std::future::Future;

use serde_json::{json, Value};

use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheets::{self, GoogleApp, SheetError};

const QUYEN_GHI: &str = "https://www.googleapis.com/auth/spreadsheets";

/// Nội dung vùng đọc: chữ hiển thị của từng ô, công thức của từng ô (ô không phải công thức = rỗng) và số gốc (ô số, ô ngày).
#[derive(Debug, Clone, Default)]
pub struct NoiDung {
    pub chu: Vec<Vec<String>>,
    pub cong_thuc: Vec<Vec<String>>,
    pub so: Vec<Vec<Option<f64>>>,
}

pub trait Bang: Sync {
    fn doc(&self) -> impl Future<Output = Result<NoiDung, SheetError>> + Send;
    /// Giá trị gốc của từng ô (số, ngày dạng số, chữ), kể cả ô công thức. Chỉ Năng Lượng cần.
    fn doc_goc(&self) -> impl Future<Output = Result<Vec<Vec<Value>>, SheetError>> + Send {
        async { Ok(Vec::new()) }
    }
    /// (gid của tab, số dòng của tab)
    fn tab(&self) -> impl Future<Output = Result<Option<(i64, usize)>, SheetError>> + Send;
    /// Gửi một lô lệnh: Google làm hết hoặc không làm gì.
    fn gui(&self, lenh: Vec<Value>) -> impl Future<Output = Result<(), SheetError>> + Send;
}

pub struct SheetThat {
    client: reqwest::Client,
    token: String,
    sheet_id: String,
    vung: String,
}

impl SheetThat {
    pub async fn mo(src: &SheetSourceRow) -> Result<Self, SheetError> {
        let client = sheets::http_client()?;
        let token = sheets::access_token_scoped(&client, GoogleApp::from_source_kind(&src.kind), QUYEN_GHI).await?;
        Ok(Self { client, token, sheet_id: src.sheet_id.clone(), vung: src.sheet_range.clone() })
    }

    /// Một tab không nằm trong Nguồn dữ liệu (Tool hỗ trợ › Chuyển đổi dữ liệu).
    pub async fn mo_tab(app: GoogleApp, sheet_id: &str, vung: &str) -> Result<Self, SheetError> {
        let client = sheets::http_client()?;
        let token = sheets::access_token_scoped(&client, app, QUYEN_GHI).await?;
        Ok(Self { client, token, sheet_id: sheet_id.to_string(), vung: vung.to_string() })
    }
}

impl Bang for SheetThat {
    async fn doc(&self) -> Result<NoiDung, SheetError> {
        let doc_chu = sheets::read_range_with::<String>(&self.client, &self.token, &self.sheet_id, &self.vung, &[]);
        let doc_ct = sheets::read_range_with::<Value>(&self.client, &self.token, &self.sheet_id, &self.vung, &[("valueRenderOption", "FORMULA")]);
        let (chu, ct) = tokio::try_join!(doc_chu, doc_ct)?;
        let so = ct.iter().map(|r| r.iter().map(Value::as_f64).collect()).collect();
        let cong_thuc = ct
            .into_iter()
            .map(|r| r.into_iter().map(|v| v.as_str().filter(|s| s.starts_with('=')).unwrap_or_default().to_string()).collect())
            .collect();
        Ok(NoiDung { chu, cong_thuc, so })
    }

    async fn doc_goc(&self) -> Result<Vec<Vec<Value>>, SheetError> {
        let q = [("valueRenderOption", "UNFORMATTED_VALUE"), ("dateTimeRenderOption", "SERIAL_NUMBER")];
        sheets::read_range_with::<Value>(&self.client, &self.token, &self.sheet_id, &self.vung, &q).await
    }

    async fn tab(&self) -> Result<Option<(i64, usize)>, SheetError> {
        sheets::tab_with(&self.client, &self.token, &self.sheet_id, &vung_tim_tab(&self.vung)).await
    }

    async fn gui(&self, lenh: Vec<Value>) -> Result<(), SheetError> {
        let url = sheets::api_url(&[&format!("{}:batchUpdate", self.sheet_id)])?;
        let resp = self.client.post(url).bearer_auth(&self.token).json(&json!({ "requests": lenh })).send().await.map_err(|e| {
            tracing::warn!("ghi Sheet: không gửi được: {}", e.without_url());
            SheetError::Network
        })?;
        if resp.status().is_success() {
            return Ok(());
        }
        let status = resp.status();
        let body: String = resp.text().await.unwrap_or_default().chars().take(300).collect();
        tracing::warn!("ghi Sheet: Google trả {status}: {body}");
        Err(sheets::classify(status.as_u16(), &body))
    }
}

/// Vùng là cả tab ('Tên tab', không có dấu !) thì thêm một ô: `tab_with` coi tên không có dấu ! là vùng đặt tên, không phải tab.
fn vung_tim_tab(vung: &str) -> String {
    if vung.len() > 1 && vung.starts_with('\'') && vung.ends_with('\'') { format!("{vung}!A1") } else { vung.to_string() }
}

/// Câu báo khi ghi lỗi. Khác câu của lượt đọc: ghi cần quyền "Người chỉnh sửa".
pub fn cau_loi(e: &SheetError, src: &SheetSourceRow) -> String {
    let email = sheets::service_account_email(GoogleApp::from_source_kind(&src.kind));
    match e {
        SheetError::NotShared => format!(
            "Chưa có quyền ghi vào Sheet. Mở Sheet, bấm Chia sẻ, đặt email {} thành Người chỉnh sửa (hoặc vùng này đang được bảo vệ).",
            email.as_deref().unwrap_or("(chưa đọc được email của khóa)")
        ),
        e => sheets::user_message(e, &src.sheet_id, &src.sheet_range, email.as_deref()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ca_tab_van_tim_ra_tab() {
        let l = vec![(Some(0), Some("Tổng hợp".to_string())), (Some(7), Some("Tháng 11".to_string())), (Some(8), Some("Kho! 'A'".to_string()))];
        let tim = |t: &str| sheets::pick_gid(&l, &vung_tim_tab(&crate::server::du_lieu_chung::doc_sheet::ten_tab(t)));
        assert_eq!((tim("Tháng 11"), tim("Kho! 'A'"), tim("Không có")), (Some(7), Some(8), None));
        assert_eq!(vung_tim_tab("'Tháng 11'!A:Z"), "'Tháng 11'!A:Z");
    }
}
