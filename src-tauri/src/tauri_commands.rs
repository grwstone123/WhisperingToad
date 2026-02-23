use std::path::PathBuf;

use tauri::State;

use crate::crawler;
use crate::models::{
    ExportResult, ExportType, IssueFilters, PagedIssues, PagedPages, PageFilters, Profile, ProfileInput,
    Project, Run, RunStatus
};
use crate::AppState;

#[tauri::command]
pub fn create_project(state: State<'_, AppState>, name: String) -> Result<Project, String> {
    if name.trim().is_empty() {
        return Err("project name is required".to_string());
    }

    state
        .db
        .create_project(name.trim())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_projects(state: State<'_, AppState>) -> Result<Vec<Project>, String> {
    state.db.list_projects().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_profile(
    state: State<'_, AppState>,
    project_id: i64,
    profile_input: ProfileInput
) -> Result<Profile, String> {
    if profile_input.start_url.trim().is_empty() {
        return Err("start_url is required".to_string());
    }

    let normalized = ProfileInput {
        name: profile_input.name,
        start_url: profile_input.start_url,
        include_params: profile_input.include_params,
        exclude_params: profile_input.exclude_params,
        max_urls: profile_input.max_urls.max(1),
        max_depth: profile_input.max_depth.max(0),
        concurrency: profile_input.concurrency.clamp(1, 32)
    };

    state
        .db
        .create_profile(project_id, &normalized)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>, project_id: i64) -> Result<Vec<Profile>, String> {
    state
        .db
        .list_profiles(project_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_profile(
    state: State<'_, AppState>,
    profile_id: i64,
    profile_input: ProfileInput
) -> Result<Profile, String> {
    if profile_input.start_url.trim().is_empty() {
        return Err("start_url is required".to_string());
    }

    let normalized = ProfileInput {
        name: profile_input.name,
        start_url: profile_input.start_url,
        include_params: profile_input.include_params,
        exclude_params: profile_input.exclude_params,
        max_urls: profile_input.max_urls.max(1),
        max_depth: profile_input.max_depth.max(0),
        concurrency: profile_input.concurrency.clamp(1, 32)
    };

    state
        .db
        .update_profile(profile_id, &normalized)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_profile(state: State<'_, AppState>, profile_id: i64) -> Result<Profile, String> {
    state
        .db
        .get_profile(profile_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("profile {} not found", profile_id))
}

#[tauri::command]
pub fn get_run_status(state: State<'_, AppState>, run_id: i64) -> Result<RunStatus, String> {
    state
        .db
        .get_run_status(run_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("run {} not found", run_id))
}

#[tauri::command]
pub fn list_pages(
    state: State<'_, AppState>,
    run_id: i64,
    filters: Option<PageFilters>,
    page: Option<u32>,
    page_size: Option<u32>
) -> Result<PagedPages, String> {
    state
        .db
        .list_pages(run_id, filters, page.unwrap_or(1), page_size.unwrap_or(100))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_issues(
    state: State<'_, AppState>,
    run_id: i64,
    filters: Option<IssueFilters>,
    page: Option<u32>,
    page_size: Option<u32>
) -> Result<PagedIssues, String> {
    state
        .db
        .list_issues(run_id, filters, page.unwrap_or(1), page_size.unwrap_or(100))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_csv(
    state: State<'_, AppState>,
    run_id: i64,
    export_type: ExportType,
    destination_path: String
) -> Result<ExportResult, String> {
    let destination = PathBuf::from(destination_path.clone());
    let rows = match export_type {
        ExportType::Pages => state.db.export_pages_csv(run_id, &destination),
        ExportType::Issues => state.db.export_issues_csv(run_id, &destination)
    }
    .map_err(|e| e.to_string())?;

    Ok(ExportResult {
        path: destination_path,
        rows
    })
}

#[tauri::command]
pub fn start_run(state: State<'_, AppState>, project_id: i64, profile_id: i64) -> Result<Run, String> {
    let profile = state
        .db
        .get_profile(profile_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("profile {} not found", profile_id))?;

    let run = state
        .db
        .create_run(project_id, profile_id)
        .map_err(|e| e.to_string())?;

    let db = state.db.clone();
    let run_id = run.id;
    tauri::async_runtime::spawn(async move {
        if let Err(err) = crawler::execute_run(db.clone(), run_id, profile).await {
            let notes = serde_json::json!({ "error": err.to_string() }).to_string();
            let _ = db.complete_run(run_id, crate::models::RunState::Failed, 0, 1, &notes);
        }
    });

    Ok(run)
}
