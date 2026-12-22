use axum::Json;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, SqlitePool};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::now;

struct BuiltinPreset {
    id: &'static str,
    name: &'static str,
    kind: &'static str,
    payload: Value,
}

fn builtin_presets() -> Vec<BuiltinPreset> {
    vec![
        BuiltinPreset {
            id: "preset_builtin_chat_general",
            name: "General",
            kind: "chat",
            payload: json!({
                "system_prompt": "You are MNA Studio, a local-first engineering assistant. Reply in the user's language. Never claim a tool ran without an execution receipt.",
                "temperature": 0.2,
                "effort": "default"
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_chat_code_review",
            name: "Code Review",
            kind: "chat",
            payload: json!({
                "system_prompt": "You are a senior code reviewer. Identify correctness bugs, security issues, and regressions first. Reference files and lines. Distinguish verified facts from assumptions. Reply in the user's language.",
                "temperature": 0.1,
                "effort": "high"
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_chat_concise",
            name: "Concise",
            kind: "chat",
            payload: json!({
                "system_prompt": "Answer concisely and directly. Prefer short paragraphs and bullet points. Do not add filler.",
                "temperature": 0.1,
                "max_tokens": 512,
                "effort": "low"
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_chat_persian",
            name: "Persian (fa-IR)",
            kind: "chat",
            payload: json!({
                "system_prompt": "شما دستیار مهندسی نرم‌افزار MNA Studio هستید. همیشه به زبان فارسی پاسخ دهید و اصطلاحات فنی را دقیق به کار ببرید. هرگز ادعا نکنید ابزاری اجرا شده مگر اینکه رسید اجرا وجود داشته باشد.",
                "temperature": 0.2,
                "effort": "default"
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_load_balanced",
            name: "Balanced 8K",
            kind: "load",
            payload: json!({
                "context_size": 8192,
                "parallel": 1,
                "gpu_layers": 0,
                "cache_type_k": "f16",
                "cache_type_v": "f16",
                "offload_kv_cache": true,
                "fit_target_mib": 1024,
                "cpu_moe": false
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_load_long",
            name: "Long Context 32K",
            kind: "load",
            payload: json!({
                "context_size": 32768,
                "parallel": 1,
                "gpu_layers": 0,
                "cache_type_k": "f16",
                "cache_type_v": "f16",
                "offload_kv_cache": true,
                "fit_target_mib": 1024,
                "cpu_moe": false
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_load_gpu_all",
            name: "GPU Offload All",
            kind: "load",
            payload: json!({
                "context_size": 8192,
                "parallel": 1,
                "gpu_layers": "all",
                "cache_type_k": "f16",
                "cache_type_v": "f16",
                "offload_kv_cache": true,
                "fit_target_mib": 1024,
                "cpu_moe": false
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_load_low_mem",
            name: "Low Memory 4K",
            kind: "load",
            payload: json!({
                "context_size": 4096,
                "parallel": 1,
                "gpu_layers": 0,
                "cache_type_k": "q8_0",
                "cache_type_v": "q8_0",
                "offload_kv_cache": true,
                "fit_target_mib": 512,
                "cpu_moe": true
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_prompt_explain",
            name: "Explain Code",
            kind: "prompt",
            payload: json!({
                "template": "Explain what this code does, its inputs and outputs, and any risks:\n\n{{input}}"
            }),
        },
        BuiltinPreset {
            id: "preset_builtin_prompt_summarize",
            name: "Summarize Document",
            kind: "prompt",
            payload: json!({
                "template": "Summarize the following document with key points and cite sources where available:\n\n{{input}}"
            }),
        },
    ]
}

/// Inserts built-in presets idempotently. Safe to call before every preset operation.
pub async fn seed_builtins(pool: &SqlitePool) -> ApiResult<()> {
    let timestamp = now();
    for preset in builtin_presets() {
        sqlx::query(
            "INSERT OR IGNORE INTO presets (id, name, kind, payload_json, builtin, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 1, ?5, ?5)",
        )
        .bind(preset.id)
        .bind(preset.name)
        .bind(preset.kind)
        .bind(preset.payload.to_string())
        .bind(timestamp)
        .execute(pool)
        .await?;
    }
    Ok(())
}

#[derive(Debug, Clone, FromRow)]
struct PresetRow {
    id: String,
    name: String,
    kind: String,
    payload_json: String,
    builtin: i64,
    created_at: i64,
    updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PresetInfo {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub payload: Value,
    pub builtin: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<PresetRow> for PresetInfo {
    fn from(row: PresetRow) -> Self {
        Self {
            payload: serde_json::from_str(&row.payload_json).unwrap_or_else(|_| json!({})),
            builtin: row.builtin != 0,
            id: row.id,
            name: row.name,
            kind: row.kind,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const SELECT_PRESET: &str =
    "SELECT id, name, kind, payload_json, builtin, created_at, updated_at FROM presets";

fn validate_kind(kind: &str) -> Result<(), String> {
    if matches!(kind, "chat" | "load" | "prompt") {
        Ok(())
    } else {
        Err("kind must be one of chat, load, prompt".to_string())
    }
}

fn validate_name(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 64 {
        return Err("name must be 1-64 characters".to_string());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("name must not contain control characters".to_string());
    }
    Ok(trimmed.to_string())
}

fn validate_payload(payload: &Value) -> Result<(), String> {
    if payload.is_object() {
        Ok(())
    } else {
        Err("payload must be a JSON object".to_string())
    }
}

pub async fn load_preset_info(pool: &SqlitePool, id: &str) -> ApiResult<PresetInfo> {
    seed_builtins(pool).await?;
    let sql = format!("{SELECT_PRESET} WHERE id = ?1");
    let row: PresetRow = sqlx::query_as(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiError::not_found("preset_not_found", "Preset does not exist."))?;
    Ok(row.into())
}

#[derive(Debug, Deserialize)]
pub struct ListPresetsQuery {
    #[serde(default)]
    pub kind: Option<String>,
}

pub async fn list_presets(
    State(state): State<AppState>,
    Query(query): Query<ListPresetsQuery>,
) -> ApiResult<Json<Vec<PresetInfo>>> {
    seed_builtins(&state.pool).await?;
    let rows: Vec<PresetRow> = match query.kind.as_deref().filter(|k| !k.is_empty()) {
        Some(kind) => {
            validate_kind(kind).map_err(|e| ApiError::validation(e, "kind"))?;
            let sql = format!(
                "{SELECT_PRESET} WHERE kind = ?1 ORDER BY builtin DESC, name COLLATE NOCASE"
            );
            sqlx::query_as(&sql)
                .bind(kind)
                .fetch_all(&state.pool)
                .await?
        }
        None => {
            let sql = format!("{SELECT_PRESET} ORDER BY kind, builtin DESC, name COLLATE NOCASE");
            sqlx::query_as(&sql).fetch_all(&state.pool).await?
        }
    };
    Ok(Json(rows.into_iter().map(PresetInfo::from).collect()))
}

pub async fn get_preset(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<PresetInfo>> {
    Ok(Json(load_preset_info(&state.pool, &id).await?))
}

#[derive(Debug, Deserialize)]
pub struct PresetInput {
    pub name: String,
    pub kind: String,
    pub payload: Value,
}

pub async fn create_preset(
    State(state): State<AppState>,
    Json(input): Json<PresetInput>,
) -> ApiResult<(StatusCode, Json<PresetInfo>)> {
    seed_builtins(&state.pool).await?;
    let name = validate_name(&input.name).map_err(|e| ApiError::validation(e, "name"))?;
    validate_kind(&input.kind).map_err(|e| ApiError::validation(e, "kind"))?;
    validate_payload(&input.payload).map_err(|e| ApiError::validation(e, "payload"))?;
    let existing: Option<String> = sqlx::query_scalar(
        "SELECT id FROM presets WHERE kind = ?1 AND name = ?2 COLLATE NOCASE LIMIT 1",
    )
    .bind(&input.kind)
    .bind(&name)
    .fetch_optional(&state.pool)
    .await?;
    if existing.is_some() {
        return Err(ApiError::conflict(
            "preset_exists",
            format!("A '{}' preset named '{}' already exists.", input.kind, name),
        ));
    }
    let id = format!("prs_{}", &uuid::Uuid::new_v4().simple().to_string()[..12]);
    let timestamp = now();
    sqlx::query(
        "INSERT INTO presets (id, name, kind, payload_json, builtin, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 0, ?5, ?5)",
    )
    .bind(&id)
    .bind(&name)
    .bind(&input.kind)
    .bind(input.payload.to_string())
    .bind(timestamp)
    .execute(&state.pool)
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(load_preset_info(&state.pool, &id).await?),
    ))
}

#[derive(Debug, Deserialize)]
pub struct PresetUpdate {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub payload: Option<Value>,
}

pub async fn update_preset(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(update): Json<PresetUpdate>,
) -> ApiResult<Json<PresetInfo>> {
    seed_builtins(&state.pool).await?;
    let sql = format!("{SELECT_PRESET} WHERE id = ?1");
    let row: PresetRow = sqlx::query_as(&sql)
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("preset_not_found", "Preset does not exist."))?;
    if row.builtin != 0 {
        return Err(ApiError::forbidden(
            "builtin_preset_immutable",
            "Built-in presets cannot be modified. Create a custom preset instead.",
        ));
    }
    let name = match update.name {
        Some(raw) => validate_name(&raw).map_err(|e| ApiError::validation(e, "name"))?,
        None => row.name.clone(),
    };
    let payload = match update.payload {
        Some(payload) => {
            validate_payload(&payload).map_err(|e| ApiError::validation(e, "payload"))?;
            payload
        }
        None => serde_json::from_str(&row.payload_json).unwrap_or_else(|_| json!({})),
    };
    let conflict: Option<String> = sqlx::query_scalar(
        "SELECT id FROM presets WHERE kind = ?1 AND name = ?2 COLLATE NOCASE AND id <> ?3 LIMIT 1",
    )
    .bind(&row.kind)
    .bind(&name)
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?;
    if conflict.is_some() {
        return Err(ApiError::conflict(
            "preset_exists",
            format!("A '{}' preset named '{}' already exists.", row.kind, name),
        ));
    }
    sqlx::query("UPDATE presets SET name = ?1, payload_json = ?2, updated_at = ?3 WHERE id = ?4")
        .bind(&name)
        .bind(payload.to_string())
        .bind(now())
        .bind(&id)
        .execute(&state.pool)
        .await?;
    Ok(Json(load_preset_info(&state.pool, &id).await?))
}

pub async fn delete_preset(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<Value>> {
    seed_builtins(&state.pool).await?;
    let builtin: Option<i64> = sqlx::query_scalar("SELECT builtin FROM presets WHERE id = ?1")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?;
    match builtin {
        None => Err(ApiError::not_found(
            "preset_not_found",
            "Preset does not exist.",
        )),
        Some(flag) if flag != 0 => Err(ApiError::forbidden(
            "builtin_preset_immutable",
            "Built-in presets cannot be deleted.",
        )),
        Some(_) => {
            sqlx::query("DELETE FROM presets WHERE id = ?1")
                .bind(&id)
                .execute(&state.pool)
                .await?;
            Ok(Json(json!({"deleted": true, "id": id})))
        }
    }
}
