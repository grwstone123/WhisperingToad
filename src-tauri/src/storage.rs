use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{AppError, AppResult};
use crate::models::{
    DetectedIssue, IssueCode, IssueFilters, IssueRecord, IssueSeverity, NewPageRecord, PageFilters,
    PageRecord, PagedIssues, PagedPages, Profile, ProfileInput, Project, Run, RunState, RunStatus
};

#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf
}

impl Database {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf()
        }
    }

    fn connect(&self) -> AppResult<Connection> {
        Ok(Connection::open(&self.path)?)
    }

    pub fn migrate(&self) -> AppResult<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }

        let conn = self.connect()?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS projects (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              name TEXT NOT NULL,
              created_at TEXT NOT NULL,
              updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS profiles (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              project_id INTEGER NOT NULL,
              name TEXT NOT NULL,
              start_url TEXT NOT NULL,
              include_params_json TEXT NOT NULL,
              exclude_params_json TEXT NOT NULL,
              max_urls INTEGER NOT NULL,
              max_depth INTEGER NOT NULL,
              concurrency INTEGER NOT NULL,
              created_at TEXT NOT NULL,
              updated_at TEXT NOT NULL,
              FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS runs (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              project_id INTEGER NOT NULL,
              profile_id INTEGER NOT NULL,
              status TEXT NOT NULL,
              started_at TEXT NOT NULL,
              finished_at TEXT,
              pages_crawled INTEGER NOT NULL,
              errors_count INTEGER NOT NULL,
              notes_json TEXT NOT NULL,
              FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE,
              FOREIGN KEY(profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS pages (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              run_id INTEGER NOT NULL,
              url_raw TEXT NOT NULL,
              url_normalized TEXT NOT NULL,
              status_code INTEGER,
              title TEXT,
              meta_description TEXT,
              h1 TEXT,
              canonical TEXT,
              word_count INTEGER NOT NULL,
              outlinks_count INTEGER NOT NULL,
              fetched_at TEXT NOT NULL,
              FOREIGN KEY(run_id) REFERENCES runs(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS issues (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              run_id INTEGER NOT NULL,
              page_id INTEGER NOT NULL,
              code TEXT NOT NULL,
              severity TEXT NOT NULL,
              message TEXT NOT NULL,
              details_json TEXT NOT NULL,
              created_at TEXT NOT NULL,
              FOREIGN KEY(run_id) REFERENCES runs(id) ON DELETE CASCADE,
              FOREIGN KEY(page_id) REFERENCES pages(id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_profiles_project ON profiles(project_id);
            CREATE INDEX IF NOT EXISTS idx_runs_project ON runs(project_id);
            CREATE INDEX IF NOT EXISTS idx_runs_profile ON runs(profile_id);
            CREATE INDEX IF NOT EXISTS idx_pages_run ON pages(run_id);
            CREATE INDEX IF NOT EXISTS idx_issues_run ON issues(run_id);
            CREATE INDEX IF NOT EXISTS idx_issues_page ON issues(page_id);"
        )?;

        Ok(())
    }

    pub fn create_project(&self, name: &str) -> AppResult<Project> {
        let now = now_ts();
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO projects(name, created_at, updated_at) VALUES(?1, ?2, ?3)",
            params![name, &now, &now]
        )?;
        let id = conn.last_insert_rowid();
        Ok(Project {
            id,
            name: name.to_string(),
            created_at: now.clone(),
            updated_at: now
        })
    }

    pub fn list_projects(&self) -> AppResult<Vec<Project>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, created_at, updated_at FROM projects ORDER BY updated_at DESC, id DESC"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?
            })
        })?;

        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }

    pub fn create_profile(&self, project_id: i64, input: &ProfileInput) -> AppResult<Profile> {
        let now = now_ts();
        let include_json = serde_json::to_string(&input.include_params)?;
        let exclude_json = serde_json::to_string(&input.exclude_params)?;

        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO profiles(
               project_id, name, start_url, include_params_json, exclude_params_json,
               max_urls, max_depth, concurrency, created_at, updated_at
             ) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                project_id,
                &input.name,
                &input.start_url,
                &include_json,
                &exclude_json,
                input.max_urls,
                input.max_depth,
                input.concurrency,
                &now,
                &now
            ]
        )?;

        let id = conn.last_insert_rowid();
        self.get_profile(id)?
            .ok_or_else(|| AppError::Invalid("failed to read inserted profile".to_string()))
    }

    pub fn list_profiles(&self, project_id: i64) -> AppResult<Vec<Profile>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, name, start_url, include_params_json, exclude_params_json,
                    max_urls, max_depth, concurrency, created_at, updated_at
             FROM profiles
             WHERE project_id = ?1
             ORDER BY updated_at DESC, id DESC"
        )?;

        let rows = stmt.query_map(params![project_id], |row| {
            let include_json: String = row.get(4)?;
            let exclude_json: String = row.get(5)?;
            let include_params: Vec<String> = serde_json::from_str(&include_json).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    4,
                    rusqlite::types::Type::Text,
                    Box::new(e)
                )
            })?;
            let exclude_params: Vec<String> = serde_json::from_str(&exclude_json).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    5,
                    rusqlite::types::Type::Text,
                    Box::new(e)
                )
            })?;

            Ok(Profile {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                start_url: row.get(3)?,
                include_params,
                exclude_params,
                max_urls: row.get(6)?,
                max_depth: row.get(7)?,
                concurrency: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?
            })
        })?;

        let mut profiles = Vec::new();
        for row in rows {
            profiles.push(row?);
        }
        Ok(profiles)
    }

    pub fn update_profile(&self, profile_id: i64, input: &ProfileInput) -> AppResult<Profile> {
        let include_json = serde_json::to_string(&input.include_params)?;
        let exclude_json = serde_json::to_string(&input.exclude_params)?;
        let now = now_ts();

        let conn = self.connect()?;
        let rows = conn.execute(
            "UPDATE profiles
             SET name = ?1, start_url = ?2, include_params_json = ?3, exclude_params_json = ?4,
                 max_urls = ?5, max_depth = ?6, concurrency = ?7, updated_at = ?8
             WHERE id = ?9",
            params![
                &input.name,
                &input.start_url,
                &include_json,
                &exclude_json,
                input.max_urls,
                input.max_depth,
                input.concurrency,
                &now,
                profile_id
            ]
        )?;

        if rows == 0 {
            return Err(AppError::Invalid(format!("profile {} not found", profile_id)));
        }

        self.get_profile(profile_id)?
            .ok_or_else(|| AppError::Invalid(format!("failed to read updated profile {}", profile_id)))
    }

    pub fn get_profile(&self, profile_id: i64) -> AppResult<Option<Profile>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, name, start_url, include_params_json, exclude_params_json,
                    max_urls, max_depth, concurrency, created_at, updated_at
             FROM profiles WHERE id = ?1"
        )?;

        let profile = stmt
            .query_row(params![profile_id], |row| {
                let include_json: String = row.get(4)?;
                let exclude_json: String = row.get(5)?;
                let include_params: Vec<String> = serde_json::from_str(&include_json).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        4,
                        rusqlite::types::Type::Text,
                        Box::new(e)
                    )
                })?;
                let exclude_params: Vec<String> = serde_json::from_str(&exclude_json).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        5,
                        rusqlite::types::Type::Text,
                        Box::new(e)
                    )
                })?;

                Ok(Profile {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    name: row.get(2)?,
                    start_url: row.get(3)?,
                    include_params,
                    exclude_params,
                    max_urls: row.get(6)?,
                    max_depth: row.get(7)?,
                    concurrency: row.get(8)?,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?
                })
            })
            .optional()?;

        Ok(profile)
    }

    pub fn create_run(&self, project_id: i64, profile_id: i64) -> AppResult<Run> {
        let started_at = now_ts();
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO runs(
               project_id, profile_id, status, started_at, finished_at,
               pages_crawled, errors_count, notes_json
             ) VALUES(?1, ?2, ?3, ?4, NULL, 0, 0, ?5)",
            params![project_id, profile_id, RunState::Running.as_str(), &started_at, "{}"]
        )?;

        let id = conn.last_insert_rowid();
        self.get_run(id)?
            .ok_or_else(|| AppError::Invalid("failed to read inserted run".to_string()))
    }

    pub fn get_run(&self, run_id: i64) -> AppResult<Option<Run>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, profile_id, status, started_at, finished_at, pages_crawled,
                    errors_count, notes_json
             FROM runs WHERE id = ?1"
        )?;

        let run = stmt
            .query_row(params![run_id], |row| {
                let status_raw: String = row.get(3)?;
                Ok(Run {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    profile_id: row.get(2)?,
                    status: RunState::from_str(&status_raw),
                    started_at: row.get(4)?,
                    finished_at: row.get(5)?,
                    pages_crawled: row.get(6)?,
                    errors_count: row.get(7)?,
                    notes_json: row.get(8)?
                })
            })
            .optional()?;

        Ok(run)
    }

    pub fn set_run_progress(&self, run_id: i64, pages_crawled: i64, errors_count: i64) -> AppResult<()> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE runs SET pages_crawled = ?1, errors_count = ?2 WHERE id = ?3",
            params![pages_crawled, errors_count, run_id]
        )?;
        Ok(())
    }

    pub fn complete_run(
        &self,
        run_id: i64,
        status: RunState,
        pages_crawled: i64,
        errors_count: i64,
        notes_json: &str
    ) -> AppResult<()> {
        let finished_at = now_ts();
        let conn = self.connect()?;
        conn.execute(
            "UPDATE runs
             SET status = ?1, finished_at = ?2, pages_crawled = ?3, errors_count = ?4, notes_json = ?5
             WHERE id = ?6",
            params![status.as_str(), &finished_at, pages_crawled, errors_count, notes_json, run_id]
        )?;
        Ok(())
    }

    pub fn get_run_status(&self, run_id: i64) -> AppResult<Option<RunStatus>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, status, pages_crawled, errors_count, started_at, finished_at
             FROM runs WHERE id = ?1"
        )?;

        let status = stmt
            .query_row(params![run_id], |row| {
                let status_raw: String = row.get(1)?;
                Ok(RunStatus {
                    run_id: row.get(0)?,
                    status: RunState::from_str(&status_raw),
                    pages_crawled: row.get(2)?,
                    errors_count: row.get(3)?,
                    started_at: row.get(4)?,
                    finished_at: row.get(5)?
                })
            })
            .optional()?;

        Ok(status)
    }

    pub fn insert_page(&self, input: &NewPageRecord) -> AppResult<i64> {
        let fetched_at = now_ts();
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO pages(
               run_id, url_raw, url_normalized, status_code, title, meta_description,
               h1, canonical, word_count, outlinks_count, fetched_at
             ) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                input.run_id,
                &input.url_raw,
                &input.url_normalized,
                input.status_code,
                input.title.as_deref(),
                input.meta_description.as_deref(),
                input.h1.as_deref(),
                input.canonical.as_deref(),
                input.word_count,
                input.outlinks_count,
                fetched_at
            ]
        )?;

        Ok(conn.last_insert_rowid())
    }

    pub fn insert_issues(&self, run_id: i64, page_id: i64, issues: &[DetectedIssue]) -> AppResult<()> {
        if issues.is_empty() {
            return Ok(());
        }

        let mut conn = self.connect()?;
        let tx = conn.transaction()?;
        let now = now_ts();

        {
            let mut stmt = tx.prepare(
                "INSERT INTO issues(run_id, page_id, code, severity, message, details_json, created_at)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7)"
            )?;

            for issue in issues {
                stmt.execute(params![
                    run_id,
                    page_id,
                    issue.code.as_str(),
                    issue.severity.as_str(),
                    &issue.message,
                    &issue.details_json,
                    &now
                ])?;
            }
        }

        tx.commit()?;
        Ok(())
    }

    pub fn list_pages(
        &self,
        run_id: i64,
        filters: Option<PageFilters>,
        page: u32,
        page_size: u32
    ) -> AppResult<PagedPages> {
        let filters = filters.unwrap_or_default();
        let page = page.max(1);
        let page_size = page_size.clamp(1, 500);
        let offset = ((page - 1) * page_size) as i64;
        let status_code = filters.status_code;
        let url_contains = filters.url_contains.clone();

        let conn = self.connect()?;
        let total: i64 = conn.query_row(
            "SELECT COUNT(*) FROM pages
             WHERE run_id = ?1
               AND (?2 IS NULL OR status_code = ?2)
               AND (?3 IS NULL OR url_normalized LIKE '%' || ?3 || '%')",
            params![run_id, status_code, url_contains],
            |row| row.get(0)
        )?;

        let mut stmt = conn.prepare(
            "SELECT id, run_id, url_raw, url_normalized, status_code, title, meta_description,
                    h1, canonical, word_count, outlinks_count, fetched_at
             FROM pages
             WHERE run_id = ?1
               AND (?2 IS NULL OR status_code = ?2)
               AND (?3 IS NULL OR url_normalized LIKE '%' || ?3 || '%')
             ORDER BY id DESC
             LIMIT ?4 OFFSET ?5"
        )?;

        let rows = stmt.query_map(
            params![run_id, status_code, filters.url_contains, page_size, offset],
            |row| {
                Ok(PageRecord {
                    id: row.get(0)?,
                    run_id: row.get(1)?,
                    url_raw: row.get(2)?,
                    url_normalized: row.get(3)?,
                    status_code: row.get(4)?,
                    title: row.get(5)?,
                    meta_description: row.get(6)?,
                    h1: row.get(7)?,
                    canonical: row.get(8)?,
                    word_count: row.get(9)?,
                    outlinks_count: row.get(10)?,
                    fetched_at: row.get(11)?
                })
            }
        )?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }

        Ok(PagedPages {
            items,
            total,
            page,
            page_size
        })
    }

    pub fn list_issues(
        &self,
        run_id: i64,
        filters: Option<IssueFilters>,
        page: u32,
        page_size: u32
    ) -> AppResult<PagedIssues> {
        let filters = filters.unwrap_or_default();
        let page = page.max(1);
        let page_size = page_size.clamp(1, 500);
        let offset = ((page - 1) * page_size) as i64;
        let severity = filters.severity.clone();
        let code = filters.code.clone();

        let conn = self.connect()?;
        let total: i64 = conn.query_row(
            "SELECT COUNT(*) FROM issues
             WHERE run_id = ?1
               AND (?2 IS NULL OR severity = ?2)
               AND (?3 IS NULL OR code = ?3)",
            params![run_id, severity, code],
            |row| row.get(0)
        )?;

        let mut stmt = conn.prepare(
            "SELECT id, run_id, page_id, code, severity, message, details_json, created_at
             FROM issues
             WHERE run_id = ?1
               AND (?2 IS NULL OR severity = ?2)
               AND (?3 IS NULL OR code = ?3)
             ORDER BY id DESC
             LIMIT ?4 OFFSET ?5"
        )?;

        let rows = stmt.query_map(
            params![run_id, filters.severity, filters.code, page_size, offset],
            |row| {
                let code_raw: String = row.get(3)?;
                let severity_raw: String = row.get(4)?;

                Ok(IssueRecord {
                    id: row.get(0)?,
                    run_id: row.get(1)?,
                    page_id: row.get(2)?,
                    code: IssueCode::from_str(&code_raw),
                    severity: IssueSeverity::from_str(&severity_raw),
                    message: row.get(5)?,
                    details_json: row.get(6)?,
                    created_at: row.get(7)?
                })
            }
        )?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }

        Ok(PagedIssues {
            items,
            total,
            page,
            page_size
        })
    }

    pub fn export_pages_csv(&self, run_id: i64, destination: impl AsRef<Path>) -> AppResult<usize> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, url_raw, url_normalized, status_code, title, meta_description, h1,
                    canonical, word_count, outlinks_count, fetched_at
             FROM pages
             WHERE run_id = ?1
             ORDER BY id ASC"
        )?;

        let mut writer = csv::WriterBuilder::new().from_path(destination)?;
        writer.write_record([
            "id",
            "url_raw",
            "url_normalized",
            "status_code",
            "title",
            "meta_description",
            "h1",
            "canonical",
            "word_count",
            "outlinks_count",
            "fetched_at"
        ])?;

        let rows = stmt.query_map(params![run_id], |row| {
            Ok([
                row.get::<_, i64>(0)?.to_string(),
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<i64>>(3)?.map(|v| v.to_string()).unwrap_or_default(),
                row.get::<_, Option<String>>(4)?.unwrap_or_default(),
                row.get::<_, Option<String>>(5)?.unwrap_or_default(),
                row.get::<_, Option<String>>(6)?.unwrap_or_default(),
                row.get::<_, Option<String>>(7)?.unwrap_or_default(),
                row.get::<_, i64>(8)?.to_string(),
                row.get::<_, i64>(9)?.to_string(),
                row.get::<_, String>(10)?
            ])
        })?;

        let mut count = 0usize;
        for row in rows {
            writer.write_record(row?)?;
            count += 1;
        }

        writer.flush()?;
        Ok(count)
    }

    pub fn export_issues_csv(&self, run_id: i64, destination: impl AsRef<Path>) -> AppResult<usize> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, page_id, code, severity, message, details_json, created_at
             FROM issues
             WHERE run_id = ?1
             ORDER BY id ASC"
        )?;

        let mut writer = csv::WriterBuilder::new().from_path(destination)?;
        writer.write_record([
            "id",
            "page_id",
            "code",
            "severity",
            "message",
            "details_json",
            "created_at"
        ])?;

        let rows = stmt.query_map(params![run_id], |row| {
            Ok([
                row.get::<_, i64>(0)?.to_string(),
                row.get::<_, i64>(1)?.to_string(),
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?
            ])
        })?;

        let mut count = 0usize;
        for row in rows {
            writer.write_record(row?)?;
            count += 1;
        }

        writer.flush()?;
        Ok(count)
    }
}

fn now_ts() -> String {
    Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::Database;
    use crate::models::{DetectedIssue, IssueCode, IssueSeverity, NewPageRecord, ProfileInput};

    #[test]
    fn migration_is_idempotent() {
        let tmp = tempdir().expect("temp dir should exist");
        let db = Database::new(tmp.path().join("test.db"));
        db.migrate().expect("first migration should pass");
        db.migrate().expect("second migration should pass");
    }

    #[test]
    fn create_and_query_records() {
        let tmp = tempdir().expect("temp dir should exist");
        let db = Database::new(tmp.path().join("test.db"));
        db.migrate().expect("migration should pass");

        let project = db.create_project("Demo").expect("project should be created");
        let profile = db
            .create_profile(
                project.id,
                &ProfileInput {
                    name: "default".to_string(),
                    start_url: "https://example.com".to_string(),
                    include_params: vec![],
                    exclude_params: vec!["utm_source".to_string()],
                    max_urls: 1000,
                    max_depth: 3,
                    concurrency: 4
                }
            )
            .expect("profile should be created");

        let run = db
            .create_run(project.id, profile.id)
            .expect("run should be created");

        let page_id = db
            .insert_page(&NewPageRecord {
                run_id: run.id,
                url_raw: "https://example.com".to_string(),
                url_normalized: "https://example.com/".to_string(),
                status_code: Some(200),
                title: Some("Home".to_string()),
                meta_description: Some("Desc".to_string()),
                h1: Some("Heading".to_string()),
                canonical: Some("https://example.com/".to_string()),
                word_count: 200,
                outlinks_count: 2
            })
            .expect("page should be inserted");

        db.insert_issues(
            run.id,
            page_id,
            &[DetectedIssue {
                code: IssueCode::LowWordCount,
                severity: IssueSeverity::Low,
                message: "Low word count".to_string(),
                details_json: "{}".to_string()
            }]
        )
        .expect("issue should be inserted");

        let pages = db
            .list_pages(run.id, None, 1, 100)
            .expect("pages should list");
        let issues = db
            .list_issues(run.id, None, 1, 100)
            .expect("issues should list");
        assert_eq!(pages.total, 1);
        assert_eq!(issues.total, 1);

        let listed_profiles = db
            .list_profiles(project.id)
            .expect("profiles should list");
        assert_eq!(listed_profiles.len(), 1);

        let updated = db
            .update_profile(
                profile.id,
                &ProfileInput {
                    name: "updated".to_string(),
                    start_url: "https://example.com/start".to_string(),
                    include_params: vec!["id".to_string()],
                    exclude_params: vec!["utm_source".to_string()],
                    max_urls: 500,
                    max_depth: 2,
                    concurrency: 3
                }
            )
            .expect("profile should update");

        assert_eq!(updated.name, "updated");
        assert_eq!(updated.start_url, "https://example.com/start");
    }

    #[test]
    fn csv_export_has_header_and_rows() {
        let tmp = tempdir().expect("temp dir should exist");
        let db = Database::new(tmp.path().join("test.db"));
        db.migrate().expect("migration should pass");

        let project = db.create_project("Demo").expect("project should be created");
        let profile = db
            .create_profile(
                project.id,
                &ProfileInput {
                    name: "default".to_string(),
                    start_url: "https://example.com".to_string(),
                    include_params: vec![],
                    exclude_params: vec![],
                    max_urls: 1000,
                    max_depth: 3,
                    concurrency: 4
                }
            )
            .expect("profile should be created");
        let run = db
            .create_run(project.id, profile.id)
            .expect("run should be created");
        db.insert_page(&NewPageRecord {
            run_id: run.id,
            url_raw: "https://example.com".to_string(),
            url_normalized: "https://example.com/".to_string(),
            status_code: Some(200),
            title: Some("Home".to_string()),
            meta_description: Some("Desc".to_string()),
            h1: Some("Heading".to_string()),
            canonical: Some("https://example.com/".to_string()),
            word_count: 200,
            outlinks_count: 2
        })
        .expect("page should be inserted");

        let csv_path = tmp.path().join("pages.csv");
        let rows = db
            .export_pages_csv(run.id, &csv_path)
            .expect("export should succeed");
        assert_eq!(rows, 1);

        let contents = fs::read_to_string(csv_path).expect("csv should exist");
        assert!(contents.lines().next().unwrap_or_default().contains("id,url_raw,url_normalized"));
    }
}
