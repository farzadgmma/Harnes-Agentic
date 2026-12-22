use std::time::Duration;

use futures_util::StreamExt;
use futures_util::future::BoxFuture;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn new(role: &str, content: impl Into<String>) -> Self {
        Self {
            role: role.to_string(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub temperature: f64,
    pub effort: Option<String>,
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatResponse {
    pub content: String,
    pub model: String,
    pub prompt_tokens: Option<i64>,
    pub completion_tokens: Option<i64>,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EmbeddingResponse {
    pub embeddings: Vec<Vec<f32>>,
    pub model: String,
    pub prompt_tokens: Option<i64>,
    pub total_tokens: Option<i64>,
}

#[derive(Debug, Clone)]
pub enum StreamChunk {
    Delta(String),
    Done {
        prompt_tokens: Option<i64>,
        completion_tokens: Option<i64>,
        finish_reason: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct RuntimeError {
    pub message: String,
}

impl RuntimeError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for RuntimeError {}

pub type RuntimeResult<T> = Result<T, RuntimeError>;
pub type ChunkReceiver = mpsc::Receiver<RuntimeResult<StreamChunk>>;

/// Contract implemented by inference runtimes. Implementations never spawn or terminate
/// inference processes; they only talk to an already-running HTTP API.
pub trait RuntimeAdapter: Send + Sync {
    fn base_url(&self) -> &str;
    fn default_model(&self) -> &str;
    fn list_models(&self) -> BoxFuture<'_, RuntimeResult<Vec<String>>>;
    fn embeddings(
        &self,
        model: Option<String>,
        input: Vec<String>,
    ) -> BoxFuture<'_, RuntimeResult<EmbeddingResponse>>;
    fn chat(&self, request: ChatRequest) -> BoxFuture<'_, RuntimeResult<ChatResponse>>;
    fn chat_stream(&self, request: ChatRequest) -> BoxFuture<'_, RuntimeResult<ChunkReceiver>>;
}

pub struct LlamaCppAdapter {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
    default_model: String,
}

impl LlamaCppAdapter {
    pub fn new(base_url: String, api_key: String, default_model: String) -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(300))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            default_model,
        }
    }

    fn apply_auth(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if self.api_key.is_empty() {
            builder
        } else {
            builder.bearer_auth(&self.api_key)
        }
    }

    fn build_body(&self, request: &ChatRequest, stream: bool) -> Value {
        let model = request
            .model
            .clone()
            .filter(|m| !m.trim().is_empty())
            .unwrap_or_else(|| self.default_model.clone());
        let mut body = json!({
            "model": model,
            "messages": request.messages,
            "temperature": request.temperature,
            "stream": stream,
        });
        if let Some(max_tokens) = request.max_tokens {
            body["max_tokens"] = json!(max_tokens);
        }
        if stream {
            body["stream_options"] = json!({"include_usage": true});
        }
        match request.effort.as_deref() {
            Some("off") => {
                body["chat_template_kwargs"] = json!({"enable_thinking": false});
            }
            Some(effort @ ("low" | "high" | "xhigh")) => {
                body["chat_template_kwargs"] =
                    json!({"enable_thinking": true, "reasoning_effort": effort});
            }
            _ => {}
        }
        body
    }

    async fn error_from_response(response: reqwest::Response) -> RuntimeError {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        let preview: String = text.chars().take(500).collect();
        RuntimeError::new(format!("runtime returned HTTP {status}: {preview}"))
    }
}

impl RuntimeAdapter for LlamaCppAdapter {
    fn base_url(&self) -> &str {
        &self.base_url
    }

    fn default_model(&self) -> &str {
        &self.default_model
    }

    fn list_models(&self) -> BoxFuture<'_, RuntimeResult<Vec<String>>> {
        Box::pin(async move {
            let url = format!("{}/models", self.base_url);
            let response = self
                .apply_auth(self.client.get(url))
                .send()
                .await
                .map_err(|e| RuntimeError::new(format!("runtime request failed: {e}")))?;
            if !response.status().is_success() {
                return Err(Self::error_from_response(response).await);
            }
            let body: Value = response
                .json()
                .await
                .map_err(|e| RuntimeError::new(format!("invalid runtime models response: {e}")))?;
            let models = body
                .get("data")
                .and_then(|d| d.as_array())
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.get("id").and_then(|id| id.as_str()))
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            Ok(models)
        })
    }

    fn embeddings(
        &self,
        model: Option<String>,
        input: Vec<String>,
    ) -> BoxFuture<'_, RuntimeResult<EmbeddingResponse>> {
        Box::pin(async move {
            if input.is_empty() || input.len() > 128 {
                return Err(RuntimeError::new("embedding input count must be 1..128"));
            }
            let model = model
                .filter(|model| !model.trim().is_empty())
                .unwrap_or_else(|| self.default_model.clone());
            let url = format!("{}/embeddings", self.base_url);
            let response = self
                .apply_auth(
                    self.client
                        .post(url)
                        .json(&json!({"model": model, "input": input})),
                )
                .send()
                .await
                .map_err(|e| RuntimeError::new(format!("runtime embedding request failed: {e}")))?;
            if !response.status().is_success() {
                return Err(Self::error_from_response(response).await);
            }
            let body: Value = response.json().await.map_err(|e| {
                RuntimeError::new(format!("invalid runtime embeddings response: {e}"))
            })?;
            let rows = body.get("data").and_then(Value::as_array).ok_or_else(|| {
                RuntimeError::new("runtime embeddings response has no data array")
            })?;
            if rows.len() != input.len() {
                return Err(RuntimeError::new(
                    "runtime embeddings response count does not match the input count",
                ));
            }
            let mut indexed: Vec<Option<Vec<f32>>> = vec![None; input.len()];
            for (position, row) in rows.iter().enumerate() {
                let index = row
                    .get("index")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize)
                    .unwrap_or(position);
                if index >= indexed.len() || indexed[index].is_some() {
                    return Err(RuntimeError::new(
                        "runtime embeddings response contains an invalid index",
                    ));
                }
                let vector = row
                    .get("embedding")
                    .and_then(Value::as_array)
                    .ok_or_else(|| RuntimeError::new("runtime embedding has no vector"))?
                    .iter()
                    .map(|value| {
                        value
                            .as_f64()
                            .filter(|number| number.is_finite())
                            .map(|number| number as f32)
                            .ok_or_else(|| {
                                RuntimeError::new("runtime embedding contains a non-number")
                            })
                    })
                    .collect::<RuntimeResult<Vec<f32>>>()?;
                if vector.is_empty() || vector.len() > 65_536 {
                    return Err(RuntimeError::new("runtime embedding dimension is invalid"));
                }
                indexed[index] = Some(vector);
            }
            let embeddings = indexed
                .into_iter()
                .map(|vector| {
                    vector.ok_or_else(|| RuntimeError::new("runtime embedding index is missing"))
                })
                .collect::<RuntimeResult<Vec<_>>>()?;
            let usage = body.get("usage");
            Ok(EmbeddingResponse {
                embeddings,
                model: body
                    .get("model")
                    .and_then(Value::as_str)
                    .unwrap_or(&model)
                    .to_string(),
                prompt_tokens: usage
                    .and_then(|value| value.get("prompt_tokens"))
                    .and_then(Value::as_i64),
                total_tokens: usage
                    .and_then(|value| value.get("total_tokens"))
                    .and_then(Value::as_i64),
            })
        })
    }

    fn chat(&self, request: ChatRequest) -> BoxFuture<'_, RuntimeResult<ChatResponse>> {
        Box::pin(async move {
            let url = format!("{}/chat/completions", self.base_url);
            let body = self.build_body(&request, false);
            let response = self
                .apply_auth(self.client.post(url).json(&body))
                .send()
                .await
                .map_err(|e| RuntimeError::new(format!("runtime request failed: {e}")))?;
            if !response.status().is_success() {
                return Err(Self::error_from_response(response).await);
            }
            let value: Value = response
                .json()
                .await
                .map_err(|e| RuntimeError::new(format!("invalid runtime chat response: {e}")))?;
            let choice = value
                .get("choices")
                .and_then(|c| c.as_array())
                .and_then(|c| c.first())
                .ok_or_else(|| RuntimeError::new("runtime response has no choices"))?;
            let content = choice
                .get("message")
                .and_then(|m| m.get("content"))
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .to_string();
            let finish_reason = choice
                .get("finish_reason")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let model = value
                .get("model")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    request
                        .model
                        .clone()
                        .unwrap_or_else(|| self.default_model.clone())
                });
            let prompt_tokens = value
                .pointer("/usage/prompt_tokens")
                .and_then(|v| v.as_i64());
            let completion_tokens = value
                .pointer("/usage/completion_tokens")
                .and_then(|v| v.as_i64());
            Ok(ChatResponse {
                content,
                model,
                prompt_tokens,
                completion_tokens,
                finish_reason,
            })
        })
    }

    fn chat_stream(&self, request: ChatRequest) -> BoxFuture<'_, RuntimeResult<ChunkReceiver>> {
        Box::pin(async move {
            let url = format!("{}/chat/completions", self.base_url);
            let body = self.build_body(&request, true);
            let response = self
                .apply_auth(self.client.post(url).json(&body))
                .send()
                .await
                .map_err(|e| RuntimeError::new(format!("runtime request failed: {e}")))?;
            if !response.status().is_success() {
                return Err(Self::error_from_response(response).await);
            }
            let (tx, rx) = mpsc::channel::<RuntimeResult<StreamChunk>>(128);
            tokio::spawn(async move {
                let mut byte_stream = response.bytes_stream();
                let mut buffer = String::new();
                let mut prompt_tokens: Option<i64> = None;
                let mut completion_tokens: Option<i64> = None;
                let mut finish_reason: Option<String> = None;
                let mut sent_done = false;
                while let Some(chunk) = byte_stream.next().await {
                    let bytes = match chunk {
                        Ok(bytes) => bytes,
                        Err(err) => {
                            let _ = tx
                                .send(Err(RuntimeError::new(format!(
                                    "runtime stream failed: {err}"
                                ))))
                                .await;
                            return;
                        }
                    };
                    buffer.push_str(&String::from_utf8_lossy(&bytes));
                    while let Some(newline) = buffer.find('\n') {
                        let line = buffer[..newline].trim_end_matches('\r').to_string();
                        buffer.drain(..=newline);
                        let trimmed = line.trim();
                        if trimmed.is_empty() || trimmed.starts_with(':') {
                            continue;
                        }
                        let Some(data) = trimmed.strip_prefix("data:") else {
                            continue;
                        };
                        let data = data.trim();
                        if data == "[DONE]" {
                            let _ = tx
                                .send(Ok(StreamChunk::Done {
                                    prompt_tokens,
                                    completion_tokens,
                                    finish_reason: finish_reason.clone(),
                                }))
                                .await;
                            sent_done = true;
                            break;
                        }
                        let Ok(value) = serde_json::from_str::<Value>(data) else {
                            continue;
                        };
                        if let Some(usage) = value.get("usage").filter(|u| !u.is_null()) {
                            if let Some(v) = usage.get("prompt_tokens").and_then(|v| v.as_i64()) {
                                prompt_tokens = Some(v);
                            }
                            if let Some(v) = usage.get("completion_tokens").and_then(|v| v.as_i64())
                            {
                                completion_tokens = Some(v);
                            }
                        }
                        if let Some(choice) = value
                            .get("choices")
                            .and_then(|c| c.as_array())
                            .and_then(|c| c.first())
                        {
                            if let Some(reason) =
                                choice.get("finish_reason").and_then(|v| v.as_str())
                            {
                                finish_reason = Some(reason.to_string());
                            }
                            if let Some(delta) = choice
                                .pointer("/delta/content")
                                .and_then(|v| v.as_str())
                                .filter(|s| !s.is_empty())
                                && tx
                                    .send(Ok(StreamChunk::Delta(delta.to_string())))
                                    .await
                                    .is_err()
                            {
                                return;
                            }
                        }
                    }
                    if sent_done {
                        return;
                    }
                }
                if !sent_done {
                    let _ = tx
                        .send(Ok(StreamChunk::Done {
                            prompt_tokens,
                            completion_tokens,
                            finish_reason,
                        }))
                        .await;
                }
            });
            Ok(rx)
        })
    }
}
