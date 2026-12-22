use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use crate::error::{ApiError, ApiResult};

#[derive(Debug, Clone)]
pub struct Config {
    pub data_dir: PathBuf,
    pub database_path: PathBuf,
    pub listen: SocketAddr,
    pub runtime_base: String,
    pub runtime_key: String,
    pub default_model: String,
    pub control_token: String,
    pub allowed_origins: Vec<String>,
    pub project_root: PathBuf,
    pub worker_enabled: bool,
    pub lease_seconds: i64,
    pub runtime_kind: String,
    pub model_roots: Vec<PathBuf>,
}

impl Config {
    /// Loads configuration from environment variables and local files.
    /// Never writes outside the configured data directory and never falls back to a different drive.
    pub fn from_env() -> ApiResult<Self> {
        let cwd = std::env::current_dir()
            .map_err(|e| ApiError::internal(format!("Cannot determine working directory: {e}")))?;
        let data_dir = std::env::var_os("MNA_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| cwd.join("data"));
        let database_path = data_dir.join("studio-rust.sqlite3");
        let listen_raw =
            std::env::var("MNA_CORE_LISTEN").unwrap_or_else(|_| "127.0.0.1:1240".to_string());
        let listen: SocketAddr = listen_raw.parse().map_err(|_| {
            ApiError::bad_request(format!(
                "MNA_CORE_LISTEN must be a valid socket address, got '{listen_raw}'"
            ))
        })?;
        let runtime_base = std::env::var("MNA_RUNTIME_BASE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:1235/v1".to_string())
            .trim_end_matches('/')
            .to_string();
        let runtime_key = match std::env::var("MNA_RUNTIME_KEY_FILE") {
            Ok(path) if !path.trim().is_empty() => read_optional_secret(Path::new(path.trim()))?,
            _ => read_optional_secret(&data_dir.join("runtime.key"))?,
        };
        let default_model = std::env::var("MNA_MODEL_ID")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "local-model".to_string());
        let project_root = std::env::var_os("MNA_PROJECT_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| cwd.clone());
        let project_root = project_root.canonicalize().map_err(|e| {
            ApiError::bad_request(format!(
                "MNA_PROJECT_ROOT '{}' cannot be resolved: {e}",
                project_root.display()
            ))
        })?;
        let allowed_origins = std::env::var("MNA_ALLOWED_ORIGINS")
            .ok()
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| {
                vec![
                    "http://localhost:1420".to_string(),
                    "http://127.0.0.1:1420".to_string(),
                    "tauri://localhost".to_string(),
                    "http://tauri.localhost".to_string(),
                    "https://tauri.localhost".to_string(),
                ]
            });
        let worker_enabled = std::env::var("MNA_WORKER_ENABLED")
            .map(|v| !(v == "0" || v.eq_ignore_ascii_case("false")))
            .unwrap_or(true);
        let lease_seconds = std::env::var("MNA_LEASE_SECONDS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|v| (5..=3600).contains(v))
            .unwrap_or(60);
        let control_token = load_or_create_token(&data_dir)?;
        let runtime_kind = std::env::var("MNA_RUNTIME_KIND")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "llama.cpp".to_string());
        let model_roots = std::env::var("MNA_MODEL_ROOTS")
            .ok()
            .map(|raw| {
                raw.split(';')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(PathBuf::from)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        Ok(Self {
            data_dir,
            database_path,
            listen,
            runtime_base,
            runtime_key,
            default_model,
            control_token,
            allowed_origins,
            project_root,
            worker_enabled,
            lease_seconds,
            runtime_kind,
            model_roots,
        })
    }

    pub fn for_tests(data_dir: PathBuf, runtime_base: String, project_root: PathBuf) -> Self {
        let database_path = data_dir.join("studio-rust.sqlite3");
        Self {
            data_dir,
            database_path,
            listen: "127.0.0.1:0".parse().expect("valid ephemeral listen addr"),
            runtime_base,
            runtime_key: String::new(),
            default_model: "mock-model".to_string(),
            control_token: "test-control-token".to_string(),
            allowed_origins: vec![
                "http://localhost:1420".to_string(),
                "tauri://localhost".to_string(),
            ],
            project_root,
            worker_enabled: false,
            lease_seconds: 30,
            runtime_kind: "llama.cpp".to_string(),
            model_roots: Vec::new(),
        }
    }
}

fn read_optional_secret(path: &Path) -> ApiResult<String> {
    match std::fs::read_to_string(path) {
        Ok(value) => Ok(value.trim().to_string()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(err) => Err(ApiError::internal(format!(
            "Cannot read secret file '{}': {err}",
            path.display()
        ))),
    }
}

fn load_or_create_token(data_dir: &Path) -> ApiResult<String> {
    if let Ok(token) = std::env::var("MNA_CORE_TOKEN") {
        let token = token.trim().to_string();
        if token.len() >= 16 {
            return Ok(token);
        }
    }
    std::fs::create_dir_all(data_dir).map_err(|e| {
        ApiError::internal(format!(
            "Cannot create data directory '{}': {e}",
            data_dir.display()
        ))
    })?;
    let token_path = data_dir.join("control.token");
    match std::fs::read_to_string(&token_path) {
        Ok(existing) => {
            let existing = existing.trim().to_string();
            if existing.len() >= 16 {
                return Ok(existing);
            }
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => {
            return Err(ApiError::internal(format!(
                "Cannot read control token file '{}': {err}",
                token_path.display()
            )));
        }
    }
    // 256 bits of randomness from two v4 UUIDs rendered as hex.
    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    std::fs::write(&token_path, &token).map_err(|e| {
        ApiError::internal(format!(
            "Cannot write control token file '{}': {e}",
            token_path.display()
        ))
    })?;
    restrict_permissions(&token_path);
    Ok(token)
}

#[cfg(unix)]
fn restrict_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) {
    // On Windows the data directory inherits the user's profile ACLs; no portable chmod exists.
}
