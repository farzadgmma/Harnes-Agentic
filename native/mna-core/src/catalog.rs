use std::collections::HashSet;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use axum::Json;
use axum::extract::{Path as AxumPath, State};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, SqlitePool};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::{now, sha256_hex};

const MAX_STRING_LEN: u64 = 16 * 1024 * 1024;
const MAX_ARRAY_COUNT: u64 = 100_000_000;
const MAX_SCAN_ENTRIES: usize = 50_000;
const MAX_SCAN_DEPTH: usize = 8;

const TARGET_SUFFIXES: &[&str] = &[
    ".context_length",
    ".block_count",
    ".embedding_length",
    ".attention.head_count",
    ".attention.head_count_kv",
    ".attention.key_length",
    ".attention.value_length",
    ".expert_count",
    ".rope.freq_base",
    ".vocab_size",
    ".pooling_type",
];

#[derive(Debug, Clone)]
pub struct DiscoveredModel {
    pub name: String,
    pub path: PathBuf,
    pub format: String,
    pub size_bytes: i64,
    pub sharded: bool,
}

#[derive(Debug, Clone, FromRow)]
struct CatalogRow {
    id: String,
    name: String,
    path: String,
    root_path: Option<String>,
    format: String,
    size_bytes: i64,
    sharded: i64,
    metadata_json: String,
    source: String,
    status: String,
    display_name: Option<String>,
    context_length: Option<i64>,
    notes: Option<String>,
    created_at: i64,
    updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub display_name: Option<String>,
    pub path: String,
    pub root_path: Option<String>,
    pub format: String,
    pub size_bytes: i64,
    pub sharded: bool,
    pub metadata: Value,
    pub source: String,
    pub status: String,
    pub exists: bool,
    pub context_length: Option<i64>,
    pub notes: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<CatalogRow> for ModelInfo {
    fn from(row: CatalogRow) -> Self {
        Self {
            exists: Path::new(&row.path).exists(),
            id: row.id,
            name: row.name,
            display_name: row.display_name,
            path: row.path,
            root_path: row.root_path,
            format: row.format,
            size_bytes: row.size_bytes,
            sharded: row.sharded != 0,
            metadata: serde_json::from_str(&row.metadata_json).unwrap_or_else(|_| json!({})),
            source: row.source,
            status: row.status,
            context_length: row.context_length,
            notes: row.notes,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const SELECT_MODEL: &str = "SELECT id, name, path, root_path, format, size_bytes, sharded, metadata_json, source, status, display_name, context_length, notes, created_at, updated_at FROM catalog_models";

pub fn model_id_for_path(path: &str) -> String {
    let hash = sha256_hex(path);
    format!("mdl_{}", &hash[..16])
}

// ---------------------------------------------------------------------------
// GGUF metadata reader (small header fields only; tensor payloads are never read)
// ---------------------------------------------------------------------------

fn read_exact_n<R: Read>(reader: &mut R, n: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; n];
    reader
        .read_exact(&mut buf)
        .map_err(|e| format!("truncated GGUF data: {e}"))?;
    Ok(buf)
}

fn read_u32<R: Read>(reader: &mut R) -> Result<u32, String> {
    let b = read_exact_n(reader, 4)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn read_u64<R: Read>(reader: &mut R) -> Result<u64, String> {
    let b = read_exact_n(reader, 8)?;
    Ok(u64::from_le_bytes([
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
    ]))
}

fn read_gguf_string<R: Read>(reader: &mut R) -> Result<String, String> {
    let len = read_u64(reader)?;
    if len > MAX_STRING_LEN {
        return Err("unreasonable GGUF metadata string length".to_string());
    }
    let bytes = read_exact_n(reader, len as usize)?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

fn skip_bytes<R: Read + Seek>(reader: &mut R, n: u64) -> Result<(), String> {
    if n == 0 {
        return Ok(());
    }
    reader
        .seek(SeekFrom::Current(n as i64))
        .map_err(|e| format!("cannot skip GGUF data: {e}"))?;
    Ok(())
}

fn fixed_type_size(ty: u32) -> Option<u64> {
    match ty {
        0 | 1 | 7 => Some(1),
        2 | 3 => Some(2),
        4..=6 => Some(4),
        10..=12 => Some(8),
        _ => None,
    }
}

fn read_scalar<R: Read>(reader: &mut R, ty: u32) -> Result<Value, String> {
    Ok(match ty {
        0 => json!(read_exact_n(reader, 1)?[0]),
        1 => json!(read_exact_n(reader, 1)?[0] as i8),
        2 => {
            let b = read_exact_n(reader, 2)?;
            json!(u16::from_le_bytes([b[0], b[1]]))
        }
        3 => {
            let b = read_exact_n(reader, 2)?;
            json!(i16::from_le_bytes([b[0], b[1]]))
        }
        4 => json!(read_u32(reader)?),
        5 => json!(read_u32(reader)? as i32),
        6 => {
            let b = read_exact_n(reader, 4)?;
            json!(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        }
        7 => json!(read_exact_n(reader, 1)?[0] != 0),
        10 => json!(read_u64(reader)?),
        11 => json!(read_u64(reader)? as i64),
        12 => {
            let b = read_exact_n(reader, 8)?;
            json!(f64::from_le_bytes([
                b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]
            ]))
        }
        other => return Err(format!("unsupported GGUF metadata type {other}")),
    })
}

fn read_value<R: Read + Seek>(
    reader: &mut R,
    ty: u32,
    capture: bool,
) -> Result<Option<Value>, String> {
    match ty {
        8 => {
            let text = read_gguf_string(reader)?;
            Ok(if capture {
                Some(Value::String(text))
            } else {
                None
            })
        }
        9 => {
            let elem_ty = read_u32(reader)?;
            let count = read_u64(reader)?;
            if count > MAX_ARRAY_COUNT {
                return Err("unreasonable GGUF array length".to_string());
            }
            if elem_ty == 8 {
                let mut captured = Vec::new();
                for index in 0..count {
                    let len = read_u64(reader)?;
                    if len > MAX_STRING_LEN {
                        return Err("unreasonable GGUF string array element".to_string());
                    }
                    if capture && index < 64 {
                        let bytes = read_exact_n(reader, len as usize)?;
                        captured.push(Value::String(String::from_utf8_lossy(&bytes).to_string()));
                    } else {
                        skip_bytes(reader, len)?;
                    }
                }
                Ok(if capture {
                    Some(Value::Array(captured))
                } else {
                    None
                })
            } else {
                let size = fixed_type_size(elem_ty)
                    .ok_or_else(|| format!("unsupported GGUF array type {elem_ty}"))?;
                let total = size
                    .checked_mul(count)
                    .ok_or_else(|| "GGUF array size overflow".to_string())?;
                skip_bytes(reader, total)?;
                Ok(None)
            }
        }
        other => {
            let value = read_scalar(reader, other)?;
            Ok(if capture { Some(value) } else { None })
        }
    }
}

fn is_wanted_key(key: &str) -> bool {
    matches!(
        key,
        "general.architecture"
            | "general.name"
            | "general.basename"
            | "general.size_label"
            | "general.file_type"
            | "general.quantization_version"
            | "tokenizer.chat_template"
    ) || TARGET_SUFFIXES.iter().any(|suffix| key.ends_with(suffix))
}

/// Reads small GGUF metadata header fields. Tensor payloads are never loaded.
pub fn read_gguf_metadata(path: &Path) -> Result<Value, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("cannot open model file: {e}"))?;
    let mut reader = BufReader::new(file);
    let magic = read_exact_n(&mut reader, 4)?;
    if magic != b"GGUF" {
        return Err("not a GGUF file (bad magic)".to_string());
    }
    let version = read_u32(&mut reader)?;
    let _tensor_count = read_u64(&mut reader)?;
    let kv_count = read_u64(&mut reader)?;
    if version != 2 && version != 3 {
        return Err(format!("unsupported GGUF version {version}"));
    }
    if kv_count > 1_000_000 {
        return Err("unreasonable GGUF metadata entry count".to_string());
    }
    let mut metadata = serde_json::Map::new();
    for _ in 0..kv_count {
        let key = read_gguf_string(&mut reader)?;
        let ty = read_u32(&mut reader)?;
        let wanted = is_wanted_key(&key);
        if let Some(value) = read_value(&mut reader, ty, wanted)?
            && wanted
        {
            metadata.insert(key, value);
        }
    }
    if let Some(architecture) = metadata
        .get("general.architecture")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
    {
        metadata.insert(
            "architecture".to_string(),
            Value::String(architecture.clone()),
        );
        for suffix in TARGET_SUFFIXES {
            let full = format!("{architecture}{suffix}");
            if let Some(value) = metadata.get(&full).cloned() {
                metadata.insert(suffix.trim_start_matches('.').to_string(), value);
            }
        }
    }
    Ok(Value::Object(metadata))
}

// ---------------------------------------------------------------------------
// Discovery and persistence
// ---------------------------------------------------------------------------

pub fn discover_models(root: &Path) -> Result<Vec<DiscoveredModel>, String> {
    if !root.is_dir() {
        return Err(format!(
            "model root '{}' is not a directory",
            root.display()
        ));
    }
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];
    let mut found = Vec::new();
    let mut visited = 0usize;
    let mut seen_shards: HashSet<String> = HashSet::new();
    while let Some((dir, depth)) = stack.pop() {
        if depth > MAX_SCAN_DEPTH {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            visited += 1;
            if visited > MAX_SCAN_ENTRIES {
                break;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            let path = entry.path();
            if file_type.is_dir() {
                stack.push((path, depth + 1));
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.to_lowercase().ends_with(".gguf") {
                continue;
            }
            if let Some(index) = name.find("-00001-of-") {
                let key = name[..index].to_string();
                if !seen_shards.insert(key.clone()) {
                    continue;
                }
                let mut total = 0i64;
                if let Ok(siblings) = std::fs::read_dir(&dir) {
                    for sibling in siblings.flatten() {
                        let sibling_name = sibling.file_name().to_string_lossy().to_string();
                        if sibling_name.starts_with(&format!("{key}-"))
                            && sibling_name.contains("-of-")
                            && sibling_name.to_lowercase().ends_with(".gguf")
                            && let Ok(meta) = sibling.metadata()
                        {
                            total += meta.len() as i64;
                        }
                    }
                }
                found.push(DiscoveredModel {
                    name: key,
                    path,
                    format: "GGUF (sharded)".to_string(),
                    size_bytes: total,
                    sharded: true,
                });
            } else if name.contains("-000") {
                // Non-first shard; counted via the first shard.
                continue;
            } else {
                let size = entry.metadata().map(|m| m.len() as i64).unwrap_or(0);
                let stem = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| name.clone());
                found.push(DiscoveredModel {
                    name: stem,
                    path,
                    format: "GGUF".to_string(),
                    size_bytes: size,
                    sharded: false,
                });
            }
        }
    }
    found.sort_by_key(|model| model.name.to_lowercase());
    Ok(found)
}

fn sharded_total(path: &Path) -> i64 {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    if let Some(index) = name.find("-00001-of-") {
        let key = &name[..index];
        let dir = path.parent().unwrap_or_else(|| Path::new("."));
        let mut total = 0i64;
        if let Ok(siblings) = std::fs::read_dir(dir) {
            for sibling in siblings.flatten() {
                let sibling_name = sibling.file_name().to_string_lossy().to_string();
                if sibling_name.starts_with(&format!("{key}-"))
                    && sibling_name.contains("-of-")
                    && sibling_name.to_lowercase().ends_with(".gguf")
                    && let Ok(meta) = sibling.metadata()
                {
                    total += meta.len() as i64;
                }
            }
        }
        return total;
    }
    std::fs::metadata(path).map(|m| m.len() as i64).unwrap_or(0)
}

async fn get_model_row(pool: &SqlitePool, id: &str) -> ApiResult<CatalogRow> {
    let sql = format!("{SELECT_MODEL} WHERE id = ?1");
    sqlx::query_as::<_, CatalogRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            ApiError::not_found("model_not_found", "Model does not exist in the catalog.")
        })
}

pub async fn upsert_model(
    pool: &SqlitePool,
    discovered: &DiscoveredModel,
    source: &str,
    root_path: Option<&str>,
    display_name: Option<&str>,
) -> ApiResult<ModelInfo> {
    let canonical = discovered
        .path
        .canonicalize()
        .map_err(|e| ApiError::validation(format!("model path cannot be resolved: {e}"), "path"))?;
    let path_str = canonical.to_string_lossy().to_string();
    let id = model_id_for_path(&path_str);
    let metadata = read_gguf_metadata(&canonical).unwrap_or_else(|_| json!({}));
    let timestamp = now();
    sqlx::query(
        "INSERT INTO catalog_models (id, name, path, root_path, format, size_bytes, sharded, metadata_json, source, status, display_name, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'available', ?10, ?11, ?11) \
         ON CONFLICT(path) DO UPDATE SET name = excluded.name, root_path = COALESCE(excluded.root_path, catalog_models.root_path), \
         format = excluded.format, size_bytes = excluded.size_bytes, sharded = excluded.sharded, metadata_json = excluded.metadata_json, \
         source = excluded.source, status = 'available', display_name = COALESCE(excluded.display_name, catalog_models.display_name), updated_at = excluded.updated_at",
    )
    .bind(&id)
    .bind(&discovered.name)
    .bind(&path_str)
    .bind(root_path)
    .bind(&discovered.format)
    .bind(discovered.size_bytes)
    .bind(if discovered.sharded { 1i64 } else { 0 })
    .bind(metadata.to_string())
    .bind(source)
    .bind(display_name)
    .bind(timestamp)
    .execute(pool)
    .await?;
    let sql = format!("{SELECT_MODEL} WHERE path = ?1");
    let row: CatalogRow = sqlx::query_as(&sql).bind(&path_str).fetch_one(pool).await?;
    Ok(row.into())
}

/// Registers a local model file, sharded first shard, or a directory of models.
/// Never copies or modifies model files.
pub async fn import_model_path(
    pool: &SqlitePool,
    path: &Path,
    source: &str,
    display_name: Option<&str>,
) -> ApiResult<Vec<ModelInfo>> {
    let canonical = path.canonicalize().map_err(|e| {
        ApiError::validation(
            format!("path '{}' cannot be resolved: {e}", path.display()),
            "path",
        )
    })?;
    if canonical.is_dir() {
        let found = discover_models(&canonical).map_err(|e| ApiError::validation(e, "path"))?;
        if found.is_empty() {
            return Err(ApiError::validation(
                format!("no GGUF models found in '{}'", canonical.display()),
                "path",
            ));
        }
        let root_str = canonical.to_string_lossy().to_string();
        let mut models = Vec::with_capacity(found.len());
        for item in &found {
            models.push(upsert_model(pool, item, source, Some(&root_str), None).await?);
        }
        return Ok(models);
    }
    if !canonical.is_file() {
        return Err(ApiError::validation(
            "path is neither a file nor a directory",
            "path",
        ));
    }
    let file_name = canonical
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    if !file_name.to_lowercase().ends_with(".gguf") {
        return Err(ApiError::validation(
            "only .gguf model files can be imported",
            "path",
        ));
    }
    if file_name.contains("-000") && !file_name.contains("-00001-of-") {
        return Err(ApiError::validation(
            "import the first shard (-00001-of-...) of a sharded model",
            "path",
        ));
    }
    let discovered = if let Some(index) = file_name.find("-00001-of-") {
        DiscoveredModel {
            name: file_name[..index].to_string(),
            path: canonical.clone(),
            format: "GGUF (sharded)".to_string(),
            size_bytes: sharded_total(&canonical),
            sharded: true,
        }
    } else {
        let stem = canonical
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| file_name.clone());
        DiscoveredModel {
            name: stem,
            path: canonical.clone(),
            format: "GGUF".to_string(),
            size_bytes: std::fs::metadata(&canonical)
                .map(|m| m.len() as i64)
                .unwrap_or(0),
            sharded: false,
        }
    };
    Ok(vec![
        upsert_model(pool, &discovered, source, None, display_name).await?,
    ])
}

// ---------------------------------------------------------------------------
// HTTP handlers
// ---------------------------------------------------------------------------

pub async fn list_models(State(state): State<AppState>) -> ApiResult<Json<Vec<ModelInfo>>> {
    let sql = format!("{SELECT_MODEL} ORDER BY name COLLATE NOCASE, id");
    let rows: Vec<CatalogRow> = sqlx::query_as(&sql).fetch_all(&state.pool).await?;
    Ok(Json(rows.into_iter().map(ModelInfo::from).collect()))
}

#[derive(Debug, Deserialize)]
pub struct ScanRequest {
    #[serde(default)]
    pub root: Option<String>,
}

pub async fn scan_models(
    State(state): State<AppState>,
    Json(request): Json<ScanRequest>,
) -> ApiResult<Json<Value>> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(root) = request
        .root
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        roots.push(PathBuf::from(root));
    } else if !state.config.model_roots.is_empty() {
        roots.extend(state.config.model_roots.iter().cloned());
    } else {
        for candidate in [
            state.config.data_dir.join("models"),
            state.config.project_root.join("models"),
        ] {
            if candidate.is_dir() {
                roots.push(candidate);
            }
        }
    }
    if roots.is_empty() {
        return Err(ApiError::validation(
            "No model roots configured. Pass {\"root\": \"<dir>\"} or set MNA_MODEL_ROOTS.",
            "root",
        ));
    }
    let mut root_strings = Vec::new();
    let mut all_models = Vec::new();
    for root in roots {
        let canonical = root.canonicalize().map_err(|e| {
            ApiError::validation(
                format!("model root '{}' cannot be resolved: {e}", root.display()),
                "root",
            )
        })?;
        if !canonical.is_dir() {
            return Err(ApiError::validation(
                format!("model root '{}' is not a directory", canonical.display()),
                "root",
            ));
        }
        let root_str = canonical.to_string_lossy().to_string();
        let found = discover_models(&canonical).map_err(|e| ApiError::validation(e, "root"))?;
        let mut scanned_paths: HashSet<String> = HashSet::new();
        for item in &found {
            let model = upsert_model(&state.pool, item, "local", Some(&root_str), None).await?;
            scanned_paths.insert(model.path.clone());
            all_models.push(model);
        }
        // Mark previously catalogued models under this root that vanished as missing.
        let sql = format!("{SELECT_MODEL} WHERE root_path = ?1 AND status = 'available'");
        let existing: Vec<CatalogRow> = sqlx::query_as(&sql)
            .bind(&root_str)
            .fetch_all(&state.pool)
            .await?;
        for row in existing {
            if !scanned_paths.contains(&row.path) {
                sqlx::query(
                    "UPDATE catalog_models SET status = 'missing', updated_at = ?1 WHERE id = ?2",
                )
                .bind(now())
                .bind(&row.id)
                .execute(&state.pool)
                .await?;
            }
        }
        root_strings.push(root_str);
    }
    Ok(Json(json!({
        "roots": root_strings,
        "discovered": all_models.len(),
        "models": all_models,
    })))
}

#[derive(Debug, Deserialize)]
pub struct ImportRequest {
    pub path: String,
    #[serde(default)]
    pub name: Option<String>,
}

pub async fn import_models(
    State(state): State<AppState>,
    Json(request): Json<ImportRequest>,
) -> ApiResult<Json<Value>> {
    if request.path.trim().is_empty() {
        return Err(ApiError::validation("path must not be empty", "path"));
    }
    let display_name = request
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let models = import_model_path(
        &state.pool,
        Path::new(request.path.trim()),
        "import",
        display_name,
    )
    .await?;
    Ok(Json(json!({"count": models.len(), "models": models})))
}

pub async fn get_model(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<ModelInfo>> {
    let row = get_model_row(&state.pool, &id).await?;
    Ok(Json(row.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateModelRequest {
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub context_length: Option<i64>,
    #[serde(default)]
    pub notes: Option<String>,
}

pub async fn update_model(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(request): Json<UpdateModelRequest>,
) -> ApiResult<Json<ModelInfo>> {
    let row = get_model_row(&state.pool, &id).await?;
    let display_name = match request.display_name {
        Some(value) if value.trim().is_empty() => None,
        Some(value) => Some(value.trim().to_string()),
        None => row.display_name.clone(),
    };
    let notes = match request.notes {
        Some(value) if value.trim().is_empty() => None,
        Some(value) => Some(value.trim().to_string()),
        None => row.notes.clone(),
    };
    let context_length = match request.context_length {
        Some(value) if !(1..=10_000_000).contains(&value) => {
            return Err(ApiError::validation(
                "context_length must be between 1 and 10000000",
                "context_length",
            ));
        }
        Some(value) => Some(value),
        None => row.context_length,
    };
    sqlx::query(
        "UPDATE catalog_models SET display_name = ?1, context_length = ?2, notes = ?3, updated_at = ?4 WHERE id = ?5",
    )
    .bind(&display_name)
    .bind(context_length)
    .bind(&notes)
    .bind(now())
    .bind(&id)
    .execute(&state.pool)
    .await?;
    let updated = get_model_row(&state.pool, &id).await?;
    Ok(Json(updated.into()))
}

pub async fn delete_model(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<Value>> {
    let result = sqlx::query("DELETE FROM catalog_models WHERE id = ?1")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::not_found(
            "model_not_found",
            "Model does not exist in the catalog.",
        ));
    }
    Ok(Json(json!({
        "deleted": true,
        "id": id,
        "note": "Removed from the catalog only; the model file on disk was not deleted."
    })))
}

#[derive(Debug, Deserialize)]
pub struct EstimateRequest {
    #[serde(default)]
    pub model_id: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub context_size: Option<i64>,
    #[serde(default)]
    pub parallel: Option<i64>,
    #[serde(default)]
    pub gpu_layers: Option<Value>,
    #[serde(default)]
    pub cache_type_k: Option<String>,
    #[serde(default)]
    pub cache_type_v: Option<String>,
    #[serde(default)]
    pub offload_kv_cache: Option<bool>,
    #[serde(default)]
    pub fit_target_mib: Option<i64>,
    #[serde(default)]
    pub cpu_moe: Option<bool>,
}

fn kv_bytes_per_element(cache_type: &str) -> f64 {
    match cache_type.to_lowercase().as_str() {
        "f16" | "bf16" => 2.0,
        "q8_0" => 1.0,
        "q5_0" | "q5_1" => 0.625,
        "q4_0" | "q4_1" => 0.5,
        _ => 2.0,
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn meta_i64(metadata: &Value, key: &str) -> Option<i64> {
    metadata.get(key).and_then(|v| {
        v.as_i64()
            .or_else(|| v.as_u64().map(|u| u as i64))
            .or_else(|| v.as_f64().map(|f| f as i64))
    })
}

pub async fn estimate_model(
    State(state): State<AppState>,
    Json(request): Json<EstimateRequest>,
) -> ApiResult<Json<Value>> {
    let mut override_context: Option<i64> = None;
    let raw_path = if let Some(model_id) = request.model_id.as_deref().filter(|s| !s.is_empty()) {
        let row = get_model_row(&state.pool, model_id).await?;
        override_context = row.context_length;
        PathBuf::from(row.path)
    } else if let Some(path) = request
        .path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        PathBuf::from(path)
    } else {
        return Err(ApiError::validation(
            "Provide model_id or path to estimate a model.",
            "model_id",
        ));
    };
    let mut model = raw_path
        .canonicalize()
        .map_err(|e| ApiError::validation(format!("model path cannot be resolved: {e}"), "path"))?;
    if model.is_dir() {
        let rows = discover_models(&model).map_err(|e| ApiError::validation(e, "path"))?;
        let first = rows.into_iter().next().ok_or_else(|| {
            ApiError::validation(
                format!("no GGUF model found in '{}'", model.display()),
                "path",
            )
        })?;
        model = first.path;
    }
    if !model.is_file() || !model.to_string_lossy().to_lowercase().ends_with(".gguf") {
        return Err(ApiError::validation("Choose a GGUF model file.", "path"));
    }
    let size_bytes = sharded_total(&model);
    let metadata = read_gguf_metadata(&model).unwrap_or_else(|_| json!({}));
    let layers = meta_i64(&metadata, "block_count").unwrap_or(0).max(0);
    let context = request
        .context_size
        .or(override_context)
        .or_else(|| meta_i64(&metadata, "context_length"))
        .unwrap_or(32768)
        .clamp(256, 2_000_000);
    let parallel = request.parallel.unwrap_or(1).clamp(1, 64);
    let requested_gpu_layers = request.gpu_layers.clone().unwrap_or_else(|| json!(0));
    let requested_is_auto = requested_gpu_layers
        .as_str()
        .map(|s| matches!(s.to_lowercase().as_str(), "all" | "auto"))
        .unwrap_or(false);
    let mut gpu_layers = if requested_is_auto {
        layers
    } else {
        requested_gpu_layers
            .as_i64()
            .or_else(|| requested_gpu_layers.as_str().and_then(|s| s.parse().ok()))
            .unwrap_or(0)
    };
    gpu_layers = if layers > 0 {
        gpu_layers.clamp(0, layers)
    } else {
        gpu_layers.max(0)
    };
    let mut gpu_ratio = if layers > 0 {
        gpu_layers as f64 / layers as f64
    } else {
        0.0
    };
    let total_gib = size_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let mut gpu_weights = total_gib * gpu_ratio;
    let mut host_weights = (total_gib - gpu_weights).max(0.0);

    let kv_heads = meta_i64(&metadata, "attention.head_count_kv")
        .or_else(|| meta_i64(&metadata, "attention.head_count"))
        .unwrap_or(0);
    let embedding = meta_i64(&metadata, "embedding_length").unwrap_or(0);
    let heads = meta_i64(&metadata, "attention.head_count").unwrap_or(0);
    let head_dim = meta_i64(&metadata, "attention.key_length").unwrap_or_else(|| {
        if embedding > 0 && heads > 0 {
            embedding / heads
        } else {
            0
        }
    });
    let value_dim = meta_i64(&metadata, "attention.value_length").unwrap_or(head_dim);
    let cache_k = request.cache_type_k.as_deref().unwrap_or("f16");
    let cache_v = request.cache_type_v.as_deref().unwrap_or("f16");
    let offload_kv = request.offload_kv_cache.unwrap_or(true);
    let fit_margin_gib = request.fit_target_mib.unwrap_or(1024).max(0) as f64 / 1024.0;
    let cpu_moe = request.cpu_moe.unwrap_or(false);

    let kv_cache_gib = if layers > 0 && kv_heads > 0 && head_dim > 0 && value_dim > 0 {
        let kbytes = kv_bytes_per_element(cache_k);
        let vbytes = kv_bytes_per_element(cache_v);
        Some(
            (context as f64
                * parallel as f64
                * layers as f64
                * kv_heads as f64
                * (head_dim as f64 * kbytes + value_dim as f64 * vbytes))
                / (1024.0 * 1024.0 * 1024.0),
        )
    } else {
        None
    };
    let kv_gpu_gib = if offload_kv {
        kv_cache_gib.unwrap_or(0.0)
    } else {
        0.0
    };
    let kv_total = kv_cache_gib.unwrap_or(0.0);
    let layer_avg_gib = if layers > 0 {
        Some(total_gib / layers as f64)
    } else {
        None
    };
    let (gpu_budget_gib, max_layers_estimate) = if requested_is_auto && !cpu_moe {
        if let (Some(layer_avg), Some(_kv)) = (layer_avg_gib, kv_cache_gib) {
            // No live VRAM probe here: estimate from file size only, reserving the fit margin.
            let budget = (total_gib - fit_margin_gib - kv_gpu_gib).max(0.0);
            let max_layers = if layer_avg > 0.0 {
                ((budget / layer_avg).floor() as i64).clamp(0, layers)
            } else {
                0
            };
            (Some(budget), Some(max_layers))
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };
    if requested_is_auto && let Some(max_layers) = max_layers_estimate {
        gpu_layers = max_layers;
        gpu_ratio = if layers > 0 {
            gpu_layers as f64 / layers as f64
        } else {
            0.0
        };
        gpu_weights = total_gib * gpu_ratio;
        host_weights = (total_gib - gpu_weights).max(0.0);
    }
    let gpu_total_gib = gpu_weights + kv_gpu_gib;
    let host_total_gib = host_weights + (kv_total - kv_gpu_gib).max(0.0);
    let confidence = if layers > 0 {
        "heuristic"
    } else {
        "file-size-only"
    };
    let mut warnings = vec![
        "Estimate only: actual tensor placement, layer sizes, allocator overhead and GPU backend reservations vary by model and driver.".to_string(),
        "Host RAM is managed by the operating system; llama.cpp does not expose a strict RAM quota per model.".to_string(),
    ];
    if layers == 0 || kv_heads == 0 || head_dim == 0 {
        warnings.push(
            "GGUF architecture metadata was incomplete, so KV-cache size could not be estimated."
                .to_string(),
        );
    }
    if cpu_moe {
        warnings.push(
            "Layer-average GPU layer estimate is disabled for CPU MoE because expert tensors make file-size averages misleading.".to_string(),
        );
    }
    Ok(Json(json!({
        "model_path": model.to_string_lossy(),
        "model_size_bytes": size_bytes,
        "model_size_gib": round2(total_gib),
        "metadata": {
            "architecture": metadata.get("architecture"),
            "name": metadata.get("general.name"),
            "layers": if layers > 0 { Some(layers) } else { None },
            "embedding_length": if embedding > 0 { Some(embedding) } else { None },
            "attention_heads": if heads > 0 { Some(heads) } else { None },
            "kv_heads": if kv_heads > 0 { Some(kv_heads) } else { None },
            "head_dimension": if head_dim > 0 { Some(head_dim) } else { None },
            "expert_count": metadata.get("expert_count"),
        },
        "settings": {
            "context_size": context,
            "parallel": parallel,
            "gpu_layers_requested": requested_gpu_layers,
            "gpu_layers_estimated": if requested_is_auto { Some(gpu_layers) } else { None },
            "gpu_layer_ratio": (gpu_ratio * 1000.0).round() / 1000.0,
            "offload_kv_cache": offload_kv,
            "cache_type_k": cache_k,
            "cache_type_v": cache_v,
        },
        "estimate": {
            "gpu_weights_gib": round2(gpu_weights),
            "gpu_kv_cache_gib": round2(kv_gpu_gib),
            "gpu_total_gib": round2(gpu_total_gib),
            "host_weights_gib": round2(host_weights),
            "kv_cache_total_gib": kv_cache_gib.map(round2),
            "host_total_gib": round2(host_total_gib),
            "gpu_fit_margin_gib": round2(fit_margin_gib),
        },
        "placement": {
            "estimated_weight_budget_gib": gpu_budget_gib.map(round2),
            "estimated_max_layers": max_layers_estimate,
        },
        "confidence": confidence,
        "warnings": warnings,
    })))
}
