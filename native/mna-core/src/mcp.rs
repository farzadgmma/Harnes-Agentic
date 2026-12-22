use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use axum::Json;
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex as AsyncMutex;

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::now;

const RPC_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_RPC_LINE_BYTES: usize = 1_000_000;
const MAX_ARGS: usize = 128;
const MAX_ENV: usize = 64;

#[derive(Debug, Clone, FromRow)]
struct McpServerRow {
    name: String,
    transport: String,
    command: Option<String>,
    args_json: String,
    env_json: String,
    cwd: Option<String>,
    url: Option<String>,
    headers_json: String,
    enabled: i64,
    created_at: i64,
    updated_at: i64,
}

const SELECT_SERVER: &str = "SELECT name, transport, command, args_json, env_json, cwd, url, headers_json, enabled, created_at, updated_at FROM mcp_servers";

#[derive(Debug, Clone, Serialize)]
pub struct McpToolInfo {
    pub server: String,
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct McpServerInfo {
    pub name: String,
    pub transport: String,
    pub command: Option<String>,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub cwd: Option<String>,
    pub url: Option<String>,
    pub headers: HashMap<String, String>,
    pub enabled: bool,
    pub connected: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

struct StdioConnection {
    child: AsyncMutex<Child>,
    stdin: AsyncMutex<ChildStdin>,
    stdout: AsyncMutex<BufReader<ChildStdout>>,
    next_id: AtomicU64,
    tools: RwLock<Vec<McpToolInfo>>,
}

impl StdioConnection {
    async fn request(&self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let encoded =
            serde_json::to_vec(&request).map_err(|_| "cannot encode MCP request".to_string())?;
        let mut stdin = self.stdin.lock().await;
        let mut stdout = self.stdout.lock().await;
        let read_response = async {
            stdin
                .write_all(&encoded)
                .await
                .map_err(|_| "cannot write to MCP server".to_string())?;
            stdin
                .write_all(b"\n")
                .await
                .map_err(|_| "cannot finish MCP request".to_string())?;
            stdin
                .flush()
                .await
                .map_err(|_| "cannot flush MCP request".to_string())?;

            loop {
                let mut line = String::new();
                let count = stdout
                    .read_line(&mut line)
                    .await
                    .map_err(|_| "cannot read from MCP server".to_string())?;
                if count == 0 {
                    return Err("MCP server closed its output".to_string());
                }
                if count > MAX_RPC_LINE_BYTES {
                    return Err("MCP response exceeded the line-size limit".to_string());
                }
                let response: Value = serde_json::from_str(&line)
                    .map_err(|_| "MCP server returned invalid JSON-RPC".to_string())?;
                if response.get("id").and_then(Value::as_u64) != Some(id) {
                    continue;
                }
                if response.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
                    return Err("MCP server returned an invalid JSON-RPC version".to_string());
                }
                if let Some(error) = response.get("error") {
                    let message = error
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("MCP server returned an error");
                    return Err(message.chars().take(500).collect());
                }
                return response
                    .get("result")
                    .cloned()
                    .ok_or_else(|| "MCP response omitted result".to_string());
            }
        };
        tokio::time::timeout(RPC_TIMEOUT, read_response)
            .await
            .map_err(|_| format!("MCP request '{method}' timed out"))?
    }

    async fn notify(&self, method: &str, params: Value) -> Result<(), String> {
        let notification = json!({"jsonrpc": "2.0", "method": method, "params": params});
        let encoded = serde_json::to_vec(&notification)
            .map_err(|_| "cannot encode MCP notification".to_string())?;
        let mut stdin = self.stdin.lock().await;
        stdin
            .write_all(&encoded)
            .await
            .map_err(|_| "cannot write MCP notification".to_string())?;
        stdin
            .write_all(b"\n")
            .await
            .map_err(|_| "cannot finish MCP notification".to_string())?;
        stdin
            .flush()
            .await
            .map_err(|_| "cannot flush MCP notification".to_string())
    }

    fn tools(&self) -> Vec<McpToolInfo> {
        self.tools
            .read()
            .unwrap_or_else(|err| err.into_inner())
            .clone()
    }

    async fn call_tool(&self, name: &str, arguments: Value) -> Result<Value, String> {
        let result = self
            .request("tools/call", json!({"name": name, "arguments": arguments}))
            .await?;
        if result.get("isError").and_then(Value::as_bool) == Some(true) {
            return Err("MCP tool reported an error".to_string());
        }
        Ok(result)
    }

    async fn shutdown(&self) {
        let _ = self.request("shutdown", json!({})).await;
        let _ = self.notify("exit", json!({})).await;
        let mut child = self.child.lock().await;
        if !matches!(child.try_wait(), Ok(Some(_))) {
            let _ = child.start_kill();
        }
        let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
    }
}

/// Owns only stdio MCP processes explicitly connected by the local user.
pub struct McpManager {
    connections: Mutex<HashMap<String, Arc<StdioConnection>>>,
    connect_gate: AsyncMutex<()>,
}

impl McpManager {
    pub fn new() -> Self {
        Self {
            connections: Mutex::new(HashMap::new()),
            connect_gate: AsyncMutex::new(()),
        }
    }

    pub fn is_connected(&self, name: &str) -> bool {
        self.connections
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .contains_key(name)
    }

    pub fn list_tools(&self) -> Vec<McpToolInfo> {
        self.connections
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .values()
            .flat_map(|connection| connection.tools())
            .collect()
    }

    async fn connect_stdio(
        &self,
        row: &McpServerRow,
        project_root: &Path,
        data_dir: &Path,
    ) -> Result<Vec<McpToolInfo>, String> {
        let _gate = self.connect_gate.lock().await;
        if let Some(existing) = self
            .connections
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .get(&row.name)
            .cloned()
        {
            return Ok(existing.tools());
        }
        if row.transport != "stdio" {
            return Err("only local stdio MCP servers are currently supported".to_string());
        }
        if row.enabled == 0 {
            return Err("MCP server is disabled".to_string());
        }
        let command = row
            .command
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| "MCP stdio command is missing".to_string())?;
        let args: Vec<String> = serde_json::from_str(&row.args_json)
            .map_err(|_| "MCP stdio arguments are invalid".to_string())?;
        let environment: HashMap<String, String> = serde_json::from_str(&row.env_json)
            .map_err(|_| "MCP stdio environment is invalid".to_string())?;
        let cwd = row
            .cwd
            .as_deref()
            .map(PathBuf::from)
            .unwrap_or_else(|| project_root.to_path_buf());
        let expanded_command = expand_local_variables(command, project_root, data_dir);
        let mut process = Command::new(expanded_command);
        process
            .args(
                args.iter()
                    .map(|value| expand_local_variables(value, project_root, data_dir)),
            )
            .current_dir(cwd)
            .envs(
                environment.iter().map(|(key, value)| {
                    (key, expand_local_variables(value, project_root, data_dir))
                }),
            )
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let mut child = process
            .spawn()
            .map_err(|_| "could not start configured MCP server".to_string())?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "MCP process stdin is unavailable".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "MCP process stdout is unavailable".to_string())?;
        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(discard_stderr(stderr));
        }
        let connection = Arc::new(StdioConnection {
            child: AsyncMutex::new(child),
            stdin: AsyncMutex::new(stdin),
            stdout: AsyncMutex::new(BufReader::new(stdout)),
            next_id: AtomicU64::new(1),
            tools: RwLock::new(Vec::new()),
        });
        let initialization = async {
            let response = connection
                .request(
                    "initialize",
                    json!({
                        "protocolVersion": "2024-11-05",
                        "capabilities": {},
                        "clientInfo": {"name": "MNA Studio", "version": env!("CARGO_PKG_VERSION")}
                    }),
                )
                .await?;
            if response
                .get("protocolVersion")
                .and_then(Value::as_str)
                .is_none()
            {
                return Err("MCP initialize response omitted protocolVersion".to_string());
            }
            connection
                .notify("notifications/initialized", json!({}))
                .await?;
            let result = connection.request("tools/list", json!({})).await?;
            parse_tools(&row.name, result.get("tools"))
        };
        let tools = match tokio::time::timeout(Duration::from_secs(25), initialization).await {
            Ok(Ok(tools)) => tools,
            Ok(Err(err)) => {
                connection.shutdown().await;
                return Err(err);
            }
            Err(_) => {
                connection.shutdown().await;
                return Err("MCP initialization timed out".to_string());
            }
        };
        *connection
            .tools
            .write()
            .unwrap_or_else(|err| err.into_inner()) = tools.clone();
        self.connections
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .insert(row.name.clone(), connection);
        Ok(tools)
    }

    async fn disconnect(&self, name: &str) -> bool {
        let connection = self
            .connections
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .remove(name);
        if let Some(connection) = connection {
            connection.shutdown().await;
            true
        } else {
            false
        }
    }

    pub async fn call_tool(
        &self,
        server: &str,
        tool: &str,
        arguments: Value,
    ) -> Result<Value, String> {
        let connection = self
            .connections
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .get(server)
            .cloned()
            .ok_or_else(|| format!("MCP server '{server}' is not connected"))?;
        let known_tool = connection.tools().iter().any(|item| item.name == tool);
        if !known_tool {
            return Err(format!(
                "MCP server '{server}' does not expose tool '{tool}'"
            ));
        }
        connection.call_tool(tool, arguments).await
    }
}

impl Default for McpManager {
    fn default() -> Self {
        Self::new()
    }
}

async fn discard_stderr(mut stderr: ChildStderr) {
    let mut buffer = [0u8; 4096];
    loop {
        match stderr.read(&mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
    }
}

fn expand_local_variables(value: &str, project_root: &Path, data_dir: &Path) -> String {
    value
        .replace("${MNA_ROOT}", &project_root.to_string_lossy())
        .replace("${MNA_DATA_DIR}", &data_dir.to_string_lossy())
}

fn parse_tools(server: &str, value: Option<&Value>) -> Result<Vec<McpToolInfo>, String> {
    let items = value
        .and_then(Value::as_array)
        .ok_or_else(|| "MCP tools/list response omitted tools array".to_string())?;
    if items.len() > 512 {
        return Err("MCP server exposed more than 512 tools".to_string());
    }
    let mut tools = Vec::with_capacity(items.len());
    for item in items {
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| valid_tool_name(name))
            .ok_or_else(|| "MCP server returned an invalid tool name".to_string())?;
        let input_schema = item
            .get("inputSchema")
            .filter(|schema| schema.is_object())
            .cloned()
            .unwrap_or_else(|| json!({"type":"object"}));
        let description = item
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("")
            .chars()
            .take(1000)
            .collect();
        tools.push(McpToolInfo {
            server: server.to_string(),
            name: name.to_string(),
            description,
            input_schema,
        });
    }
    Ok(tools)
}

fn valid_server_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

fn valid_tool_name(name: &str) -> bool {
    !name.trim().is_empty() && name.len() <= 128 && !name.chars().any(char::is_control)
}

fn secret_key(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["key", "token", "secret", "password", "authorization"]
        .iter()
        .any(|word| name.contains(word))
}

fn redacted_env(raw: &str) -> HashMap<String, String> {
    let values: HashMap<String, String> = serde_json::from_str(raw).unwrap_or_default();
    values
        .into_iter()
        .map(|(key, value)| {
            let output = if secret_key(&key) {
                "[REDACTED]".to_string()
            } else {
                value
            };
            (key, output)
        })
        .collect()
}

fn redacted_headers(raw: &str) -> HashMap<String, String> {
    let values: HashMap<String, String> = serde_json::from_str(raw).unwrap_or_default();
    values
        .into_iter()
        .map(|(key, value)| {
            let output = if secret_key(&key) {
                "[REDACTED]".to_string()
            } else {
                value
            };
            (key, output)
        })
        .collect()
}

fn redacted_args(raw: &str) -> Vec<String> {
    let values: Vec<String> = serde_json::from_str(raw).unwrap_or_default();
    let secret_flags = ["--api-key", "--token", "--password", "--secret"];
    let mut redact_next = false;
    values
        .into_iter()
        .map(|value| {
            if redact_next {
                redact_next = false;
                return "[REDACTED]".to_string();
            }
            let lower = value.to_ascii_lowercase();
            if secret_flags.contains(&lower.as_str()) {
                redact_next = true;
                value
            } else if secret_flags
                .iter()
                .any(|flag| lower.starts_with(&format!("{flag}=")))
            {
                format!(
                    "{}=[REDACTED]",
                    value.split('=').next().unwrap_or("--secret")
                )
            } else {
                value
            }
        })
        .collect()
}

fn server_info(row: &McpServerRow, connected: bool) -> McpServerInfo {
    McpServerInfo {
        name: row.name.clone(),
        transport: row.transport.clone(),
        command: row.command.clone(),
        args: redacted_args(&row.args_json),
        env: redacted_env(&row.env_json),
        cwd: row.cwd.clone(),
        url: row.url.clone(),
        headers: redacted_headers(&row.headers_json),
        enabled: row.enabled != 0,
        connected,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

async fn load_server(pool: &sqlx::SqlitePool, name: &str) -> ApiResult<McpServerRow> {
    let sql = format!("{SELECT_SERVER} WHERE name = ?1");
    sqlx::query_as::<_, McpServerRow>(&sql)
        .bind(name)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiError::not_found("mcp_server_not_found", "MCP server does not exist."))
}

#[derive(Debug, Deserialize)]
pub struct CreateMcpServerRequest {
    pub name: String,
    #[serde(default = "default_transport")]
    pub transport: String,
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
    pub cwd: Option<String>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_transport() -> String {
    "stdio".to_string()
}

fn default_enabled() -> bool {
    true
}

fn validate_environment(environment: &HashMap<String, String>) -> Result<(), String> {
    if environment.len() > MAX_ENV {
        return Err("MCP environment contains too many entries".to_string());
    }
    for (key, value) in environment {
        let mut chars = key.chars();
        let valid_first = chars
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_');
        if !valid_first
            || !chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
            || value.len() > 8192
            || value.contains('\0')
        {
            return Err("MCP environment contains an invalid key or value".to_string());
        }
    }
    Ok(())
}

pub async fn list_servers(State(state): State<AppState>) -> ApiResult<Json<Vec<McpServerInfo>>> {
    let sql = format!("{SELECT_SERVER} ORDER BY name COLLATE NOCASE");
    let rows: Vec<McpServerRow> = sqlx::query_as(&sql).fetch_all(&state.pool).await?;
    let rows = rows
        .iter()
        .map(|row| server_info(row, state.mcp.is_connected(&row.name)))
        .collect();
    Ok(Json(rows))
}

pub async fn create_server(
    State(state): State<AppState>,
    Json(request): Json<CreateMcpServerRequest>,
) -> ApiResult<(StatusCode, Json<McpServerInfo>)> {
    let name = request.name.trim();
    if !valid_server_name(name) {
        return Err(ApiError::validation(
            "name must be 1..64 ASCII letters, digits, dots, dashes or underscores",
            "name",
        ));
    }
    if request.transport != "stdio" {
        return Err(ApiError::validation(
            "only local stdio MCP servers are currently supported",
            "transport",
        ));
    }
    let command = request
        .command
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ApiError::validation("command is required for stdio MCP", "command"))?;
    if command.len() > 2048 || command.contains('\0') {
        return Err(ApiError::validation(
            "command is invalid or too long",
            "command",
        ));
    }
    if request.args.len() > MAX_ARGS
        || request
            .args
            .iter()
            .any(|value| value.len() > 8192 || value.contains('\0'))
    {
        return Err(ApiError::validation("MCP args exceed size limits", "args"));
    }
    validate_environment(&request.env).map_err(|error| ApiError::validation(error, "env"))?;
    let cwd = match request
        .cwd
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => crate::policy::resolve_under_root(&state.config.project_root, value)
            .map_err(|error| ApiError::validation(error, "cwd"))?,
        None => state.config.project_root.clone(),
    };
    if !cwd.is_dir() {
        return Err(ApiError::validation("cwd must be a directory", "cwd"));
    }
    let existing: Option<String> =
        sqlx::query_scalar("SELECT name FROM mcp_servers WHERE name = ?1")
            .bind(name)
            .fetch_optional(&state.pool)
            .await?;
    if existing.is_some() {
        return Err(ApiError::conflict(
            "mcp_server_exists",
            "MCP server name already exists.",
        ));
    }
    let timestamp = now();
    sqlx::query(
        "INSERT INTO mcp_servers (name, transport, command, args_json, env_json, cwd, headers_json, enabled, created_at, updated_at) VALUES (?1,'stdio',?2,?3,?4,?5,'{}',?6,?7,?7)",
    )
    .bind(name)
    .bind(command)
    .bind(serde_json::to_string(&request.args).map_err(|_| ApiError::internal("cannot encode MCP arguments"))?)
    .bind(serde_json::to_string(&request.env).map_err(|_| ApiError::internal("cannot encode MCP environment"))?)
    .bind(cwd.to_string_lossy().to_string())
    .bind(if request.enabled { 1 } else { 0 })
    .bind(timestamp)
    .execute(&state.pool)
    .await?;
    let row = load_server(&state.pool, name).await?;
    Ok((StatusCode::CREATED, Json(server_info(&row, false))))
}

pub async fn connect_server(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
) -> ApiResult<Json<Value>> {
    let row = load_server(&state.pool, &name).await?;
    let tools = state
        .mcp
        .connect_stdio(&row, &state.config.project_root, &state.config.data_dir)
        .await
        .map_err(ApiError::bad_request)?;
    Ok(Json(json!({
        "server": server_info(&row, true),
        "connected": true,
        "tools": tools,
    })))
}

pub async fn disconnect_server(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
) -> ApiResult<Json<Value>> {
    let row = load_server(&state.pool, &name).await?;
    let disconnected = state.mcp.disconnect(&name).await;
    Ok(Json(json!({
        "server": server_info(&row, false),
        "connected": false,
        "disconnected": disconnected,
    })))
}

pub async fn delete_server(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
) -> ApiResult<Json<Value>> {
    let _ = load_server(&state.pool, &name).await?;
    state.mcp.disconnect(&name).await;
    sqlx::query("DELETE FROM mcp_servers WHERE name = ?1")
        .bind(&name)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({"deleted": true, "name": name})))
}

pub async fn list_tools(State(state): State<AppState>) -> Json<Value> {
    Json(json!({"tools": state.mcp.list_tools()}))
}

#[derive(Debug, Deserialize)]
pub struct CallMcpToolRequest {
    pub server: String,
    pub tool: String,
    #[serde(default)]
    pub arguments: Value,
    pub session_id: Option<String>,
    pub job_id: Option<String>,
    pub approval_id: Option<String>,
}

pub async fn call_tool(
    State(state): State<AppState>,
    Json(request): Json<CallMcpToolRequest>,
) -> ApiResult<Json<Value>> {
    let arguments = json!({
        "server": request.server,
        "tool": request.tool,
        "arguments": request.arguments,
    });
    crate::tools_api::execute_tool_inner(
        &state,
        crate::tools_api::ExecuteToolRequest {
            tool: "mcp_call".to_string(),
            arguments: Some(arguments),
            session_id: request.session_id,
            job_id: request.job_id,
            approval_id: request.approval_id,
        },
    )
    .await
}
