use crate::extract::ExtractedPage;
use crate::models::{DetectedIssue, IssueCode, IssueSeverity};

pub fn detect_issues(status_code: Option<i64>, extracted: Option<&ExtractedPage>) -> Vec<DetectedIssue> {
    let mut issues = Vec::new();

    if let Some(code) = status_code {
        if code >= 400 {
            issues.push(DetectedIssue {
                code: IssueCode::HttpError,
                severity: IssueSeverity::High,
                message: format!("HTTP status code {} indicates an error", code),
                details_json: format!("{{\"status_code\":{}}}", code)
            });
        }
    }

    let Some(page) = extracted else {
        return issues;
    };

    if page.title.as_deref().map(str::is_empty).unwrap_or(true) {
        issues.push(DetectedIssue {
            code: IssueCode::MissingTitle,
            severity: IssueSeverity::High,
            message: "Missing <title> element".to_string(),
            details_json: "{}".to_string()
        });
    }

    if page.meta_description.as_deref().map(str::is_empty).unwrap_or(true) {
        issues.push(DetectedIssue {
            code: IssueCode::MissingMetaDescription,
            severity: IssueSeverity::Medium,
            message: "Missing meta description".to_string(),
            details_json: "{}".to_string()
        });
    }

    if page.h1.as_deref().map(str::is_empty).unwrap_or(true) {
        issues.push(DetectedIssue {
            code: IssueCode::MissingH1,
            severity: IssueSeverity::Medium,
            message: "Missing H1".to_string(),
            details_json: "{}".to_string()
        });
    }

    if page.h1_count > 1 {
        issues.push(DetectedIssue {
            code: IssueCode::MultipleH1,
            severity: IssueSeverity::Low,
            message: format!("Found {} H1 elements", page.h1_count),
            details_json: format!("{{\"h1_count\":{}}}", page.h1_count)
        });
    }

    if page.canonical.as_deref().map(str::is_empty).unwrap_or(true) {
        issues.push(DetectedIssue {
            code: IssueCode::MissingCanonical,
            severity: IssueSeverity::Low,
            message: "Missing canonical link element".to_string(),
            details_json: "{}".to_string()
        });
    }

    if page.word_count < 100 {
        issues.push(DetectedIssue {
            code: IssueCode::LowWordCount,
            severity: IssueSeverity::Low,
            message: format!("Low word count: {}", page.word_count),
            details_json: format!("{{\"word_count\":{}}}", page.word_count)
        });
    }

    issues
}

#[cfg(test)]
mod tests {
    use crate::extract::ExtractedPage;

    use super::detect_issues;

    #[test]
    fn missing_fields_raise_expected_issues() {
        let extracted = ExtractedPage {
            title: None,
            meta_description: None,
            h1: None,
            h1_count: 0,
            canonical: None,
            word_count: 20,
            outlinks: vec![]
        };

        let issues = detect_issues(Some(404), Some(&extracted));
        assert!(issues.iter().any(|i| i.code.as_str() == "http_error"));
        assert!(issues.iter().any(|i| i.code.as_str() == "missing_title"));
        assert!(issues.iter().any(|i| i.code.as_str() == "missing_meta_description"));
        assert!(issues.iter().any(|i| i.code.as_str() == "missing_h1"));
        assert!(issues.iter().any(|i| i.code.as_str() == "missing_canonical"));
        assert!(issues.iter().any(|i| i.code.as_str() == "low_word_count"));
    }

    #[test]
    fn healthy_page_avoids_content_issues() {
        let extracted = ExtractedPage {
            title: Some("Home".to_string()),
            meta_description: Some("Desc".to_string()),
            h1: Some("Heading".to_string()),
            h1_count: 1,
            canonical: Some("https://example.com/".to_string()),
            word_count: 250,
            outlinks: vec![]
        };

        let issues = detect_issues(Some(200), Some(&extracted));
        assert!(issues.is_empty());
    }
}
