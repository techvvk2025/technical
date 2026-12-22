use crate::api::import::IssueDto;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// Dòng này không nhập được, hoặc cần người dùng xử lý.
    Error,
    /// Nhập được nhưng đáng chú ý.
    Warning,
    Info,
}

/// Loại lỗi, dùng để chọn câu "Cách sửa" (`sheet_sync::hints`) và lưu vào `sheet_source_issues.code`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IssueCode {
    MissingId,
    UnknownId,
    BadDate,
    FutureDate,
    CodeFormat,
    Duplicate,
    BadFrequency,
    MissingColumn,
    WrongSheet,
    Unreadable,
    /// The app's Google key is missing or rejected (not a problem of the sheet itself).
    KeyError,
    MissingValue,
    HiddenEquipment,
    #[default]
    Other,
}

impl IssueCode {
    pub const ALL: [IssueCode; 14] = [
        IssueCode::MissingId,
        IssueCode::UnknownId,
        IssueCode::BadDate,
        IssueCode::FutureDate,
        IssueCode::CodeFormat,
        IssueCode::Duplicate,
        IssueCode::BadFrequency,
        IssueCode::MissingColumn,
        IssueCode::WrongSheet,
        IssueCode::Unreadable,
        IssueCode::KeyError,
        IssueCode::MissingValue,
        IssueCode::HiddenEquipment,
        IssueCode::Other,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            IssueCode::MissingId => "missing_id",
            IssueCode::UnknownId => "unknown_id",
            IssueCode::BadDate => "bad_date",
            IssueCode::FutureDate => "future_date",
            IssueCode::CodeFormat => "code_format",
            IssueCode::Duplicate => "duplicate",
            IssueCode::BadFrequency => "bad_frequency",
            IssueCode::MissingColumn => "missing_column",
            IssueCode::WrongSheet => "wrong_sheet",
            IssueCode::Unreadable => "unreadable",
            IssueCode::KeyError => "key_error",
            IssueCode::MissingValue => "missing_value",
            IssueCode::HiddenEquipment => "hidden_equipment",
            IssueCode::Other => "other",
        }
    }

    /// Unknown strings (older rows, hand-edited data) read as `Other`.
    pub fn from_str(s: &str) -> IssueCode {
        Self::ALL.into_iter().find(|c| c.as_str() == s).unwrap_or(IssueCode::Other)
    }
}

#[derive(Clone, Debug)]
pub struct Issue {
    /// Số dòng trong file CSV (khớp số dòng khi mở bằng Excel). 0 = vấn đề của cả file.
    pub line: usize,
    pub severity: Severity,
    pub message: String,
    /// Ô trong sheet ("D37"), nếu biết.
    pub cell: Option<String>,
    /// Nội dung ô đọc được, nếu có.
    pub content: Option<String>,
    pub code: IssueCode,
}

impl Issue {
    pub fn new(line: usize, severity: Severity, message: impl Into<String>) -> Self {
        Self {
            line,
            severity,
            message: message.into(),
            cell: None,
            content: None,
            code: IssueCode::Other,
        }
    }

    /// Gắn ô và nội dung ô (TASK-182). `cell` rỗng = không biết ô.
    pub fn at(mut self, cell: Option<String>, content: impl Into<String>) -> Self {
        self.cell = cell;
        let c: String = content.into();
        self.content = (!c.is_empty()).then_some(c);
        self
    }

    pub fn with_code(mut self, code: IssueCode) -> Self {
        self.code = code;
        self
    }

    pub fn error(line: usize, message: impl Into<String>) -> Self {
        Self::new(line, Severity::Error, message)
    }

    pub fn warning(line: usize, message: impl Into<String>) -> Self {
        Self::new(line, Severity::Warning, message)
    }

    pub fn info(line: usize, message: impl Into<String>) -> Self {
        Self::new(line, Severity::Info, message)
    }
}

pub fn count(issues: &[Issue], severity: Severity) -> usize {
    issues.iter().filter(|i| i.severity == severity).count()
}

const MAX_ISSUES: usize = 200;

/// Chuyển các vấn đề sang dạng gửi xuống trình duyệt: lỗi trước, rồi cảnh báo, rồi ghi chú; mỗi nhóm theo số dòng.
/// Tối đa 200 mục; trả thêm cờ cho biết có bị cắt bớt không.
pub fn issue_dtos(issues: &[Issue]) -> (Vec<IssueDto>, bool) {
    let rank = |s: Severity| match s {
        Severity::Error => 0,
        Severity::Warning => 1,
        Severity::Info => 2,
    };
    let mut sorted: Vec<&Issue> = issues.iter().collect();
    sorted.sort_by_key(|i| (rank(i.severity), i.line));
    let truncated = sorted.len() > MAX_ISSUES;
    let dtos = sorted
        .into_iter()
        .take(MAX_ISSUES)
        .map(|i| IssueDto {
            line: i.line,
            severity: match i.severity {
                Severity::Error => "ERROR",
                Severity::Warning => "WARNING",
                Severity::Info => "INFO",
            }
            .to_string(),
            message: i.message.clone(),
            cell: i.cell.clone().unwrap_or_default(),
            content: i.content.clone().unwrap_or_default(),
            code: i.code.as_str().to_string(),
            hint: crate::server::sheet_sync::hints::hint(i.code).to_string(),
        })
        .collect();
    (dtos, truncated)
}

