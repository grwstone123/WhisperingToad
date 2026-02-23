use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use reqwest::header::CONTENT_TYPE;
use serde_json::json;
use tokio::time::sleep;
use url::Url;

use crate::error::AppResult;
use crate::extract::{extract_from_html, ExtractedPage};
use crate::issues::detect_issues;
use crate::models::{DetectedIssue, NewPageRecord, Profile, RunState};
use crate::normalize::normalize_url;
use crate::storage::Database;

pub async fn execute_run(db: Database, run_id: i64, profile: Profile) -> AppResult<()> {
    let result = crawl(db.clone(), run_id, &profile).await;
    match result {
        Ok((pages_crawled, errors_count)) => {
            db.complete_run(run_id, RunState::Finished, pages_crawled, errors_count, "{}")?;
            Ok(())
        }
        Err(err) => {
            let notes = json!({ "error": err.to_string() }).to_string();
            let _ = db.complete_run(run_id, RunState::Failed, 0, 1, &notes);
            Err(err)
        }
    }
}

async fn crawl(db: Database, run_id: i64, profile: &Profile) -> AppResult<(i64, i64)> {
    let client = reqwest::Client::builder()
        .user_agent("WhisperingToad/0.1")
        .redirect(reqwest::redirect::Policy::limited(8))
        .timeout(Duration::from_secs(20))
        .build()?;

    let normalized_start = normalize_url(
        &profile.start_url,
        &profile.include_params,
        &profile.exclude_params
    )?;

    let root_url = Url::parse(&normalized_start)?;
    let root_host = root_url.host_str().unwrap_or_default().to_string();

    let max_urls = profile.max_urls.max(1) as usize;
    let max_depth = profile.max_depth.max(0) as usize;
    let delay = Duration::from_millis(250);

    let mut queue = VecDeque::new();
    queue.push_back((normalized_start, 0usize));

    let mut visited = HashSet::new();
    let mut host_last_hit: HashMap<String, Instant> = HashMap::new();

    let mut pages_crawled = 0i64;
    let mut errors_count = 0i64;

    while let Some((url, depth)) = queue.pop_front() {
        if pages_crawled as usize >= max_urls {
            break;
        }

        if !visited.insert(url.clone()) {
            continue;
        }

        if let Ok(parsed) = Url::parse(&url) {
            if let Some(host) = parsed.host_str() {
                if let Some(last_hit) = host_last_hit.get(host) {
                    let elapsed = last_hit.elapsed();
                    if elapsed < delay {
                        sleep(delay - elapsed).await;
                    }
                }
                host_last_hit.insert(host.to_string(), Instant::now());
            }
        }

        let response = client.get(&url).send().await;
        match response {
            Ok(resp) => {
                let status_code = resp.status().as_u16() as i64;
                let content_type = resp
                    .headers()
                    .get(CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default()
                    .to_ascii_lowercase();

                let body = resp.text().await.unwrap_or_default();
                let extracted: Option<ExtractedPage> = if content_type.contains("text/html") || body.contains("<html") {
                    Some(extract_from_html(&url, &body))
                } else {
                    None
                };

                let page_id = db.insert_page(&NewPageRecord {
                    run_id,
                    url_raw: url.clone(),
                    url_normalized: url.clone(),
                    status_code: Some(status_code),
                    title: extracted.as_ref().and_then(|e| e.title.clone()),
                    meta_description: extracted.as_ref().and_then(|e| e.meta_description.clone()),
                    h1: extracted.as_ref().and_then(|e| e.h1.clone()),
                    canonical: extracted.as_ref().and_then(|e| e.canonical.clone()),
                    word_count: extracted.as_ref().map(|e| e.word_count as i64).unwrap_or(0),
                    outlinks_count: extracted.as_ref().map(|e| e.outlinks.len() as i64).unwrap_or(0)
                })?;

                let issues = detect_issues(Some(status_code), extracted.as_ref());
                db.insert_issues(run_id, page_id, &issues)?;

                if depth < max_depth {
                    if let Some(page) = extracted {
                        for link in page.outlinks {
                            if !same_host(&root_host, &link) {
                                continue;
                            }

                            if let Ok(normalized) = normalize_url(
                                &link,
                                &profile.include_params,
                                &profile.exclude_params
                            ) {
                                if !visited.contains(&normalized) {
                                    queue.push_back((normalized, depth + 1));
                                }
                            }
                        }
                    }
                }
            }
            Err(err) => {
                errors_count += 1;
                let page_id = db.insert_page(&NewPageRecord {
                    run_id,
                    url_raw: url.clone(),
                    url_normalized: url,
                    status_code: None,
                    title: None,
                    meta_description: None,
                    h1: None,
                    canonical: None,
                    word_count: 0,
                    outlinks_count: 0
                })?;

                let issues = vec![DetectedIssue {
                    code: crate::models::IssueCode::HttpError,
                    severity: crate::models::IssueSeverity::High,
                    message: "Request failed".to_string(),
                    details_json: json!({ "error": err.to_string() }).to_string()
                }];
                db.insert_issues(run_id, page_id, &issues)?;
            }
        }

        pages_crawled += 1;
        db.set_run_progress(run_id, pages_crawled, errors_count)?;
    }

    Ok((pages_crawled, errors_count))
}

fn same_host(root: &str, url: &str) -> bool {
    Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.eq_ignore_ascii_case(root)))
        .unwrap_or(false)
}
