use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Pending,
    Running,
    Finished,
    Failed
}

impl RunState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Finished => "finished",
            Self::Failed => "failed"
        }
    }

    pub fn from_str(raw: &str) -> Self {
        match raw {
            "pending" => Self::Pending,
            "running" => Self::Running,
            "finished" => Self::Finished,
            "failed" => Self::Failed,
            _ => Self::Failed
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueSeverity {
    Low,
    Medium,
    High
}

impl IssueSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high"
        }
    }

    pub fn from_str(raw: &str) -> Self {
        match raw {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            _ => Self::Low
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueCode {
    HttpError,
    MissingTitle,
    MissingMetaDescription,
    MissingH1,
    MultipleH1,
    MissingCanonical,
    LowWordCount
}

impl IssueCode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HttpError => "http_error",
            Self::MissingTitle => "missing_title",
            Self::MissingMetaDescription => "missing_meta_description",
            Self::MissingH1 => "missing_h1",
            Self::MultipleH1 => "multiple_h1",
            Self::MissingCanonical => "missing_canonical",
            Self::LowWordCount => "low_word_count"
        }
    }

    pub fn from_str(raw: &str) -> Self {
        match raw {
            "http_error" => Self::HttpError,
            "missing_title" => Self::MissingTitle,
            "missing_meta_description" => Self::MissingMetaDescription,
            "missing_h1" => Self::MissingH1,
            "multiple_h1" => Self::MultipleH1,
            "missing_canonical" => Self::MissingCanonical,
            "low_word_count" => Self::LowWordCount,
            _ => Self::LowWordCount
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub created_at: String,
    pub updated_at: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub start_url: String,
    pub include_params: Vec<String>,
    pub exclude_params: Vec<String>,
    pub max_urls: i64,
    pub max_depth: i64,
    pub concurrency: i64,
    pub created_at: String,
    pub updated_at: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileInput {
    pub name: String,
    pub start_url: String,
    pub include_params: Vec<String>,
    pub exclude_params: Vec<String>,
    pub max_urls: i64,
    pub max_depth: i64,
    pub concurrency: i64
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    pub id: i64,
    pub project_id: i64,
    pub profile_id: i64,
    pub status: RunState,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub pages_crawled: i64,
    pub errors_count: i64,
    pub notes_json: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunStatus {
    pub run_id: i64,
    pub status: RunState,
    pub pages_crawled: i64,
    pub errors_count: i64,
    pub started_at: String,
    pub finished_at: Option<String>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageRecord {
    pub id: i64,
    pub run_id: i64,
    pub url_raw: String,
    pub url_normalized: String,
    pub status_code: Option<i64>,
    pub title: Option<String>,
    pub meta_description: Option<String>,
    pub h1: Option<String>,
    pub canonical: Option<String>,
    pub word_count: i64,
    pub outlinks_count: i64,
    pub fetched_at: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewPageRecord {
    pub run_id: i64,
    pub url_raw: String,
    pub url_normalized: String,
    pub status_code: Option<i64>,
    pub title: Option<String>,
    pub meta_description: Option<String>,
    pub h1: Option<String>,
    pub canonical: Option<String>,
    pub word_count: i64,
    pub outlinks_count: i64
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueRecord {
    pub id: i64,
    pub run_id: i64,
    pub page_id: i64,
    pub code: IssueCode,
    pub severity: IssueSeverity,
    pub message: String,
    pub details_json: String,
    pub created_at: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedIssue {
    pub code: IssueCode,
    pub severity: IssueSeverity,
    pub message: String,
    pub details_json: String
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PageFilters {
    pub status_code: Option<i64>,
    pub url_contains: Option<String>
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IssueFilters {
    pub severity: Option<String>,
    pub code: Option<String>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PagedPages {
    pub items: Vec<PageRecord>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PagedIssues {
    pub items: Vec<IssueRecord>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportType {
    Pages,
    Issues
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub path: String,
    pub rows: usize,
}
