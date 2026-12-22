use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Json;
use axum::extract::{Path as AxumPath, State};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::{FromRow, SqlitePool};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::now;

const PROGRESS_DB_INTERVAL: Duration = Duration::from_millis(500);
const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(750);
const PROGRESS_BYTES_INTERVAL: i64 = 1_048_576;

pub struct DownloadControl {
    paused: AtomicBool,
    cancelled: AtomicBool,
}

impl DownloadControl {
    fn new() -> Self {
        Self {
            paused: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
        }
    }
}

/// Owns cooperative pause/cancel flags for in-flight downloads.
pub struct DownloadManager {
    controls: Mutex<HashMap<String, Arc<DownloadControl>>>,
    client: reqwest::Client,
}

impl DownloadManager {
    pub fn new(fallback: reqwest::Client) -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if redirect_target_allowed(attempt.previous(), attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()
            .unwrap_or(fallback);
        Self {
            controls: Mutex::new(HashMap::new()),
            client,
        }
    }

    fn register(&self, id: &str) -> Arc<DownloadControl> {
        let control = Arc::new(DownloadControl::new());
        self.controls
            .lock()
            .unwrap()
            .insert(id.to_string(), control.clone());
        control
    }

    fn get(&self, id: &str) -> Option<Arc<DownloadControl>> {
        self.controls.lock().unwrap().get(id).cloned()
    }

    fn remove(&self, id: &str, expected: &Arc<DownloadControl>) {
        let mut controls = self.controls.lock().unwrap();
        if controls
            .get(id)
            .is_some_and(|current| Arc::ptr_eq(current, expected))
        {
            controls.remove(id);
        }
    }
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DownloadRow {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub target_dir: String,
    pub dest_path: String,
    pub expected_sha256: Option<String>,
    pub size_bytes: Option<i64>,
    pub downloaded_bytes: i64,
    pub status: String,
    pub error: Option<String>,
    pub attempts: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub completed_at: Option<i64>,
}

const SELECT_DOWNLOAD: &str = "SELECT id, url, filename, target_dir, dest_path, expected_sha256, size_bytes, downloaded_bytes, status, error, attempts, created_at, updated_at, completed_at FROM downloads";

fn validate_url(raw: &str) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err("url must be 1..2048 characters".to_string());
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("url contains invalid characters".to_string());
    }
    let url =
        reqwest::Url::parse(trimmed).map_err(|_| "url must be an absolute URL".to_string())?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err("url must not contain embedded credentials".to_string());
    }
    match url.scheme() {
        "https" if url.host_str().is_some() => Ok(()),
        "http" if url.host_str().is_some_and(is_loopback_host) => Ok(()),
        "http" => {
            Err("plain http downloads are only allowed for loopback hosts; use https".to_string())
        }
        _ => Err("url must use https:// (or http:// for loopback hosts only)".to_string()),
    }
}

fn is_loopback_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<IpAddr>()
            .is_ok_and(|address| address.is_loopback())
}

fn is_loopback_url(url: &reqwest::Url) -> bool {
    url.host_str().is_some_and(is_loopback_host)
}

fn redirect_target_allowed(previous: &[reqwest::Url], next: &reqwest::Url) -> bool {
    let Some(initial) = previous.first() else {
        return false;
    };
    let Some(last) = previous.last() else {
        return false;
    };
    if !next.username().is_empty() || next.password().is_some() {
        return false;
    }
    if initial.scheme() == "https" {
        last.scheme() == "https" && next.scheme() == "https" && !is_loopback_url(next)
    } else if initial.scheme() == "http" && is_loopback_url(initial) {
        last.scheme() == "http" && next.scheme() == "http" && is_loopback_url(next)
    } else {
        false
    }
}

fn validate_filename(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 200 {
        return Err("filename must be 1..200 characters".to_string());
    }
    if trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.chars().any(|c| c.is_control())
    {
        return Err("filename must not contain path separators or '..'".to_string());
    }
    if !trimmed.to_lowercase().ends_with(".gguf") {
        return Err("filename must end with .gguf".to_string());
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+' | ' '))
    {
        return Err("filename contains unsupported characters".to_string());
    }
    Ok(trimmed.to_string())
}

fn filename_from_url(raw: &str) -> Option<String> {
    let no_fragment = raw.split('#').next().unwrap_or(raw);
    let no_query = no_fragment.split('?').next().unwrap_or(no_fragment);
    let last = no_query.rsplit('/').next()?;
    if last.is_empty() {
        None
    } else {
        Some(last.to_string())
    }
}

fn part_path(dest: &Path) -> PathBuf {
    let mut name = dest.as_os_str().to_os_string();
    name.push(".part");
    PathBuf::from(name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParsedContentRange {
    Partial {
        start: u64,
        end: u64,
        total: Option<u64>,
    },
    Unsatisfied {
        total: u64,
    },
}

fn parse_content_range(value: &str) -> Option<ParsedContentRange> {
    let (unit, range) = value.trim().split_once(' ')?;
    if !unit.eq_ignore_ascii_case("bytes") {
        return None;
    }
    if let Some(total) = range.strip_prefix("*/") {
        return Some(ParsedContentRange::Unsatisfied {
            total: total.parse().ok()?,
        });
    }
    let (span, raw_total) = range.split_once('/')?;
    let (raw_start, raw_end) = span.split_once('-')?;
    let start: u64 = raw_start.parse().ok()?;
    let end: u64 = raw_end.parse().ok()?;
    let total = if raw_total == "*" {
        None
    } else {
        Some(raw_total.parse().ok()?)
    };
    if end < start || total.is_some_and(|total| total <= end) {
        return None;
    }
    Some(ParsedContentRange::Partial { start, end, total })
}

pub async fn load_download(pool: &SqlitePool, id: &str) -> ApiResult<DownloadRow> {
    let sql = format!("{SELECT_DOWNLOAD} WHERE id = ?1");
    sqlx::query_as::<_, DownloadRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiError::not_found("download_not_found", "Download does not exist."))
}

async fn sha256_file(path: &Path) -> ApiResult<String> {
    let mut file = tokio::fs::File::open(path)
        .await
        .map_err(|e| ApiError::internal(format!("cannot hash downloaded file: {e}")))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .await
            .map_err(|e| ApiError::internal(format!("cannot read downloaded file: {e}")))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Marks downloads interrupted by a previous process exit as paused so they can be resumed.
pub async fn recover_interrupted(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE downloads SET status = 'paused', error = 'Interrupted by server restart; resume to continue.', updated_at = ?1 WHERE status IN ('queued','downloading')",
    )
    .bind(now())
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}

#[derive(Debug, Deserialize)]
pub struct CreateDownloadRequest {
    pub url: String,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default)]
    pub expected_sha256: Option<String>,
    #[serde(default)]
    pub size_bytes: Option<i64>,
    #[serde(default)]
    pub target_dir: Option<String>,
}

pub async fn create_download(
    State(state): State<AppState>,
    Json(request): Json<CreateDownloadRequest>,
) -> ApiResult<Json<DownloadRow>> {
    let url = request.url.trim().to_string();
    validate_url(&url).map_err(|e| ApiError::validation(e, "url"))?;
    let raw_filename = match request
        .filename
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(name) => name.to_string(),
        None => filename_from_url(&url).ok_or_else(|| {
            ApiError::validation("filename is required when the url has no path", "filename")
        })?,
    };
    let filename =
        validate_filename(&raw_filename).map_err(|e| ApiError::validation(e, "filename"))?;
    let expected_sha256 = match request
        .expected_sha256
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(hash) => {
            let lower = hash.to_lowercase();
            if lower.len() != 64 || !lower.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(ApiError::validation(
                    "expected_sha256 must be a 64-character hex digest",
                    "expected_sha256",
                ));
            }
            lower
        }
        None => {
            return Err(ApiError::validation(
                "expected_sha256 is required for model downloads",
                "expected_sha256",
            ));
        }
    };
    if let Some(size) = request.size_bytes
        && size <= 0
    {
        return Err(ApiError::validation(
            "size_bytes must be positive",
            "size_bytes",
        ));
    }
    let target_dir = match request
        .target_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(dir) => PathBuf::from(dir),
        None => state.config.data_dir.join("models"),
    };
    tokio::fs::create_dir_all(&target_dir).await.map_err(|e| {
        ApiError::internal(format!(
            "cannot create download target directory '{}': {e}",
            target_dir.display()
        ))
    })?;
    let canonical_dir = target_dir.canonicalize().map_err(|e| {
        ApiError::validation(
            format!(
                "target directory '{}' cannot be resolved: {e}",
                target_dir.display()
            ),
            "target_dir",
        )
    })?;
    let dest = canonical_dir.join(&filename);
    if !dest.starts_with(&canonical_dir) {
        return Err(ApiError::validation(
            "filename escapes the target directory",
            "filename",
        ));
    }
    if dest.exists() {
        return Err(ApiError::conflict(
            "download_dest_exists",
            format!(
                "Destination '{}' already exists; refusing to overwrite.",
                dest.display()
            ),
        ));
    }
    let id = format!("dl_{}", &uuid::Uuid::new_v4().simple().to_string()[..16]);
    let timestamp = now();
    sqlx::query(
        "INSERT INTO downloads (id, url, filename, target_dir, dest_path, expected_sha256, size_bytes, downloaded_bytes, status, attempts, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,0,'queued',0,?8,?8)",
    )
    .bind(&id)
    .bind(&url)
    .bind(&filename)
    .bind(canonical_dir.to_string_lossy().to_string())
    .bind(dest.to_string_lossy().to_string())
    .bind(&expected_sha256)
    .bind(request.size_bytes)
    .bind(timestamp)
    .execute(&state.pool)
    .await?;
    let control = state.downloads.register(&id);
    let row = load_download(&state.pool, &id).await?;
    spawn_download(state.clone(), id, control, false);
    Ok(Json(row))
}

pub async fn list_downloads(State(state): State<AppState>) -> ApiResult<Json<Vec<DownloadRow>>> {
    let sql = format!("{SELECT_DOWNLOAD} ORDER BY created_at DESC, id");
    let rows: Vec<DownloadRow> = sqlx::query_as(&sql).fetch_all(&state.pool).await?;
    Ok(Json(rows))
}

pub async fn get_download(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<DownloadRow>> {
    Ok(Json(load_download(&state.pool, &id).await?))
}

pub async fn pause_download(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<DownloadRow>> {
    let row = load_download(&state.pool, &id).await?;
    if !matches!(row.status.as_str(), "queued" | "downloading") {
        return Err(ApiError::conflict(
            "download_not_active",
            format!("Cannot pause a download in status '{}'.", row.status),
        ));
    }
    if let Some(control) = state.downloads.get(&id) {
        control.paused.store(true, Ordering::SeqCst);
    } else {
        sqlx::query("UPDATE downloads SET status = 'paused', updated_at = ?1 WHERE id = ?2")
            .bind(now())
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    Ok(Json(load_download(&state.pool, &id).await?))
}

pub async fn resume_download(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<DownloadRow>> {
    let row = load_download(&state.pool, &id).await?;
    if !matches!(row.status.as_str(), "paused" | "failed" | "queued") {
        return Err(ApiError::conflict(
            "download_not_active",
            format!("Cannot resume a download in status '{}'.", row.status),
        ));
    }
    if row.status == "queued" && state.downloads.get(&id).is_some() {
        return Ok(Json(row));
    }
    if row.status == "failed" && Path::new(&row.dest_path).exists() {
        return Err(ApiError::conflict(
            "download_dest_exists",
            "Destination already exists; refusing to overwrite.",
        ));
    }
    sqlx::query(
        "UPDATE downloads SET status = 'queued', error = NULL, updated_at = ?1 WHERE id = ?2",
    )
    .bind(now())
    .bind(&id)
    .execute(&state.pool)
    .await?;
    let control = state.downloads.register(&id);
    spawn_download(state.clone(), id.clone(), control, true);
    Ok(Json(load_download(&state.pool, &id).await?))
}

pub async fn cancel_download(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<DownloadRow>> {
    let row = load_download(&state.pool, &id).await?;
    if matches!(row.status.as_str(), "completed" | "cancelled") {
        return Err(ApiError::conflict(
            "download_not_active",
            format!("Cannot cancel a download in status '{}'.", row.status),
        ));
    }
    let control = state.downloads.get(&id);
    if let Some(control) = &control {
        control.cancelled.store(true, Ordering::SeqCst);
    }
    if row.status != "downloading" {
        let _ = tokio::fs::remove_file(part_path(Path::new(&row.dest_path))).await;
        sqlx::query("UPDATE downloads SET status = 'cancelled', updated_at = ?1 WHERE id = ?2 AND status <> 'completed'")
            .bind(now())
            .bind(&id)
            .execute(&state.pool)
            .await?;
        if let Some(control) = &control {
            state.downloads.remove(&id, control);
        }
        state
            .emit(None, None, "download.cancelled", json!({"download_id": id}))
            .await?;
    }
    Ok(Json(load_download(&state.pool, &id).await?))
}

fn spawn_download(state: AppState, id: String, control: Arc<DownloadControl>, resume: bool) {
    tokio::spawn(async move {
        let result = run_download(&state, &id, &control, resume).await;
        state.downloads.remove(&id, &control);
        if let Err(err) = result {
            tracing::warn!(download_id = %id, error = %err.detail, "download task failed unexpectedly");
            let _ = fail_download(&state, &id, None, &err.detail).await;
        }
    });
}

async fn fail_download(
    state: &AppState,
    id: &str,
    part: Option<&Path>,
    message: &str,
) -> ApiResult<()> {
    if let Some(part) = part {
        let _ = tokio::fs::remove_file(part).await;
    } else if let Ok(row) = load_download(&state.pool, id).await {
        let _ = tokio::fs::remove_file(part_path(Path::new(&row.dest_path))).await;
    }
    sqlx::query(
        "UPDATE downloads SET status = 'failed', error = ?1, updated_at = ?2 WHERE id = ?3 AND status IN ('queued','downloading','paused')",
    )
    .bind(message)
    .bind(now())
    .bind(id)
    .execute(&state.pool)
    .await?;
    state
        .emit(
            None,
            None,
            "download.failed",
            json!({"download_id": id, "error": message}),
        )
        .await?;
    Ok(())
}

async fn finish_cancel(state: &AppState, id: &str, part: &Path) -> ApiResult<()> {
    let _ = tokio::fs::remove_file(part).await;
    sqlx::query(
        "UPDATE downloads SET status = 'cancelled', error = NULL, updated_at = ?1 WHERE id = ?2",
    )
    .bind(now())
    .bind(id)
    .execute(&state.pool)
    .await?;
    state
        .emit(None, None, "download.cancelled", json!({"download_id": id}))
        .await?;
    Ok(())
}

async fn run_download(
    state: &AppState,
    id: &str,
    control: &DownloadControl,
    resume: bool,
) -> ApiResult<()> {
    let row = load_download(&state.pool, id).await?;
    let dest = PathBuf::from(&row.dest_path);
    let part = part_path(&dest);
    let mut existing: u64 = if resume && part.exists() {
        std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0)
    } else {
        let _ = tokio::fs::remove_file(&part).await;
        0
    };
    if control.cancelled.load(Ordering::SeqCst) {
        finish_cancel(state, id, &part).await?;
        return Ok(());
    }
    sqlx::query(
        "UPDATE downloads SET status = 'downloading', error = NULL, attempts = attempts + 1, downloaded_bytes = ?1, updated_at = ?2 WHERE id = ?3",
    )
    .bind(existing as i64)
    .bind(now())
    .bind(id)
    .execute(&state.pool)
    .await?;
    state
        .emit(
            None,
            None,
            "download.started",
            json!({"download_id": id, "filename": row.filename, "resumed_from": existing}),
        )
        .await?;

    let mut request = state.downloads.client.get(&row.url);
    if existing > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={existing}-"));
    }
    let response = match request.send().await {
        Ok(response) => response,
        Err(err) => {
            fail_download(
                state,
                id,
                Some(&part),
                &format!("download request failed: {err}"),
            )
            .await?;
            return Ok(());
        }
    };
    let status = response.status();
    let mut append = existing > 0;
    let mut expected_size_bytes = row.size_bytes;
    let raw_content_range = response
        .headers()
        .get(reqwest::header::CONTENT_RANGE)
        .and_then(|value| value.to_str().ok());
    let parsed_content_range = raw_content_range.and_then(parse_content_range);
    if status == reqwest::StatusCode::PARTIAL_CONTENT {
        let Some(ParsedContentRange::Partial {
            start,
            end,
            total: Some(total),
        }) = parsed_content_range
        else {
            fail_download(
                state,
                id,
                Some(&part),
                "invalid Content-Range for HTTP 206 response",
            )
            .await?;
            return Ok(());
        };
        if start != existing
            || end.saturating_add(1) != total
            || i64::try_from(total).is_err()
            || row
                .size_bytes
                .is_some_and(|expected| u64::try_from(expected).ok() != Some(total))
        {
            fail_download(
                state,
                id,
                Some(&part),
                "inconsistent Content-Range for HTTP 206 response",
            )
            .await?;
            return Ok(());
        }
        expected_size_bytes = Some(total as i64);
    } else if status == reqwest::StatusCode::OK {
        append = false;
        existing = 0;
        if let Some(content_length) = response.content_length() {
            if i64::try_from(content_length).is_err()
                || row
                    .size_bytes
                    .is_some_and(|expected| u64::try_from(expected).ok() != Some(content_length))
            {
                fail_download(
                    state,
                    id,
                    Some(&part),
                    "response Content-Length does not match the expected model size",
                )
                .await?;
                return Ok(());
            }
            expected_size_bytes = Some(content_length as i64);
        }
    } else if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE && existing > 0 {
        let Some(ParsedContentRange::Unsatisfied { total }) = parsed_content_range else {
            fail_download(
                state,
                id,
                Some(&part),
                "invalid Content-Range for HTTP 416 response",
            )
            .await?;
            return Ok(());
        };
        if total != existing
            || i64::try_from(total).is_err()
            || row
                .size_bytes
                .is_some_and(|expected| u64::try_from(expected).ok() != Some(total))
        {
            fail_download(
                state,
                id,
                Some(&part),
                "inconsistent Content-Range for HTTP 416 response",
            )
            .await?;
            return Ok(());
        }
        expected_size_bytes = Some(total as i64);
    } else {
        fail_download(
            state,
            id,
            Some(&part),
            &format!("download server returned HTTP {status}"),
        )
        .await?;
        return Ok(());
    }
    if row.size_bytes.is_none()
        && let Some(expected_size) = expected_size_bytes
    {
        sqlx::query("UPDATE downloads SET size_bytes = ?1 WHERE id = ?2")
            .bind(expected_size)
            .bind(id)
            .execute(&state.pool)
            .await?;
    }

    let mut file = if append {
        tokio::fs::OpenOptions::new().append(true).open(&part).await
    } else {
        tokio::fs::File::create(&part).await
    }
    .map_err(|e| ApiError::internal(format!("cannot open download temp file: {e}")))?;
    let mut downloaded = existing as i64;

    if status != reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
        let mut stream = response.bytes_stream();
        let mut last_db = tokio::time::Instant::now();
        let mut last_emit = tokio::time::Instant::now();
        let mut last_db_bytes = downloaded;
        while let Some(chunk) = stream.next().await {
            if control.cancelled.load(Ordering::SeqCst) {
                drop(file);
                finish_cancel(state, id, &part).await?;
                return Ok(());
            }
            if control.paused.load(Ordering::SeqCst) {
                let _ = file.flush().await;
                drop(file);
                sqlx::query(
                    "UPDATE downloads SET status = 'paused', downloaded_bytes = ?1, updated_at = ?2 WHERE id = ?3",
                )
                .bind(downloaded)
                .bind(now())
                .bind(id)
                .execute(&state.pool)
                .await?;
                state
                    .emit(
                        None,
                        None,
                        "download.paused",
                        json!({"download_id": id, "downloaded_bytes": downloaded}),
                    )
                    .await?;
                return Ok(());
            }
            let bytes = match chunk {
                Ok(bytes) => bytes,
                Err(err) => {
                    drop(file);
                    fail_download(
                        state,
                        id,
                        Some(&part),
                        &format!("download stream failed: {err}"),
                    )
                    .await?;
                    return Ok(());
                }
            };
            if let Err(err) = file.write_all(&bytes).await {
                drop(file);
                fail_download(
                    state,
                    id,
                    Some(&part),
                    &format!("cannot write download temp file: {err}"),
                )
                .await?;
                return Ok(());
            }
            downloaded += bytes.len() as i64;
            if last_db.elapsed() >= PROGRESS_DB_INTERVAL
                || downloaded - last_db_bytes >= PROGRESS_BYTES_INTERVAL
            {
                sqlx::query(
                    "UPDATE downloads SET downloaded_bytes = ?1, updated_at = ?2 WHERE id = ?3",
                )
                .bind(downloaded)
                .bind(now())
                .bind(id)
                .execute(&state.pool)
                .await?;
                last_db = tokio::time::Instant::now();
                last_db_bytes = downloaded;
            }
            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                state
                    .emit(
                        None,
                        None,
                        "download.progress",
                        json!({
                            "download_id": id,
                            "downloaded_bytes": downloaded,
                            "size_bytes": expected_size_bytes,
                        }),
                    )
                    .await?;
                last_emit = tokio::time::Instant::now();
            }
        }
    }
    let _ = file.flush().await;
    drop(file);

    if control.cancelled.load(Ordering::SeqCst) {
        finish_cancel(state, id, &part).await?;
        return Ok(());
    }

    let Some(expected) = &row.expected_sha256 else {
        fail_download(
            state,
            id,
            Some(&part),
            "missing expected_sha256; refusing to promote unverified download",
        )
        .await?;
        return Ok(());
    };
    let actual = sha256_file(&part).await?;
    if !actual.eq_ignore_ascii_case(expected) {
        fail_download(
            state,
            id,
            Some(&part),
            &format!("checksum mismatch: expected {expected}, got {actual}"),
        )
        .await?;
        return Ok(());
    }
    let actual_size = std::fs::metadata(&part)
        .map(|m| m.len() as i64)
        .unwrap_or(0);
    if let Some(expected_size) = expected_size_bytes
        && actual_size != expected_size
    {
        fail_download(
            state,
            id,
            Some(&part),
            &format!("size mismatch: expected {expected_size} bytes, got {actual_size}"),
        )
        .await?;
        return Ok(());
    }
    downloaded = actual_size;
    if dest.exists() {
        fail_download(
            state,
            id,
            Some(&part),
            "destination already exists; refusing to overwrite",
        )
        .await?;
        return Ok(());
    }
    tokio::fs::rename(&part, &dest)
        .await
        .map_err(|e| ApiError::internal(format!("cannot promote download atomically: {e}")))?;
    let timestamp = now();
    sqlx::query(
        "UPDATE downloads SET status = 'completed', downloaded_bytes = ?1, error = NULL, updated_at = ?2, completed_at = ?2 WHERE id = ?3",
    )
    .bind(downloaded)
    .bind(timestamp)
    .bind(id)
    .execute(&state.pool)
    .await?;

    let mut model_id: Option<String> = None;
    match crate::catalog::import_model_path(&state.pool, &dest, "download", None).await {
        Ok(models) => model_id = models.first().map(|m| m.id.clone()),
        Err(err) => {
            tracing::warn!(download_id = %id, error = %err.detail, "downloaded model could not be catalogued");
        }
    }
    state
        .emit(
            None,
            None,
            "download.completed",
            json!({
                "download_id": id,
                "dest_path": dest.to_string_lossy(),
                "downloaded_bytes": downloaded,
                "model_id": model_id,
            }),
        )
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(value: &str) -> reqwest::Url {
        reqwest::Url::parse(value).unwrap()
    }

    #[test]
    fn download_url_validation_allows_https_and_loopback_http_only() {
        assert!(validate_url("https://models.example/model.gguf").is_ok());
        assert!(validate_url("http://127.0.0.1:1241/model.gguf").is_ok());
        assert!(validate_url("http://[::1]:1241/model.gguf").is_ok());
        assert!(validate_url("http://localhost:1241/model.gguf").is_ok());
        assert!(validate_url("http://models.example/model.gguf").is_err());
        assert!(validate_url("ftp://models.example/model.gguf").is_err());
        assert!(validate_url("https://user:secret@models.example/model.gguf").is_err());
    }

    #[test]
    fn redirects_preserve_transport_and_cannot_jump_from_external_https_to_loopback() {
        let public = url("https://models.example/model.gguf");
        let cdn = url("https://cdn.example/model.gguf");
        let downgrade = url("http://127.0.0.1:1240/private");
        let secure_loopback = url("https://127.0.0.1/private");
        assert!(redirect_target_allowed(std::slice::from_ref(&public), &cdn));
        assert!(!redirect_target_allowed(
            std::slice::from_ref(&public),
            &downgrade
        ));
        assert!(!redirect_target_allowed(
            std::slice::from_ref(&public),
            &secure_loopback
        ));

        let local = url("http://127.0.0.1:1241/model.gguf");
        let local_alias = url("http://localhost:1241/model.gguf");
        let external_http = url("http://models.example/model.gguf");
        assert!(redirect_target_allowed(
            std::slice::from_ref(&local),
            &local_alias
        ));
        assert!(!redirect_target_allowed(
            std::slice::from_ref(&local),
            &external_http
        ));
    }

    #[test]
    fn content_range_parser_rejects_malformed_or_inconsistent_ranges() {
        assert_eq!(
            parse_content_range("bytes 10-19/20"),
            Some(ParsedContentRange::Partial {
                start: 10,
                end: 19,
                total: Some(20),
            })
        );
        assert_eq!(
            parse_content_range("bytes */20"),
            Some(ParsedContentRange::Unsatisfied { total: 20 })
        );
        assert!(parse_content_range("bytes 20-19/30").is_none());
        assert!(parse_content_range("bytes 10-20/20").is_none());
        assert!(parse_content_range("items 10-19/20").is_none());
        assert!(parse_content_range("bytes 10/20").is_none());
    }

    #[test]
    fn given_replacement_control_when_stale_download_task_unregisters_then_replacement_remains() {
        let manager = DownloadManager::new(reqwest::Client::new());
        let stale = manager.register("dl_same");
        let replacement = manager.register("dl_same");

        // Simulate an older task completing after a newer resume has replaced it.
        manager.remove("dl_same", &stale);

        let current = manager
            .get("dl_same")
            .expect("stale task cleanup must not remove a replacement control");
        assert!(Arc::ptr_eq(&current, &replacement));

        manager.remove("dl_same", &replacement);
        assert!(manager.get("dl_same").is_none());
    }
}
