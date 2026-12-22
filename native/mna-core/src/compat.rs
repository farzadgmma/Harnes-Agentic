use std::convert::Infallible;
use std::time::Duration;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::now;
use crate::runtime::{ChatMessage, ChatRequest, ChatResponse, ChunkReceiver, StreamChunk};

const MAX_EMBEDDING_INPUTS: usize = 128;
const MAX_EMBEDDING_TEXT_CHARS: usize = 100_000;

pub async fn list_models(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let models =
        state.runtime.list_models().await.map_err(|_| {
            ApiError::runtime("The configured local runtime could not list models.")
        })?;
    let created = now();
    let data: Vec<Value> = models
        .into_iter()
        .map(|id| {
            json!({
                "id": id,
                "object": "model",
                "created": created,
                "owned_by": "mna",
            })
        })
        .collect();
    Ok(Json(json!({"object": "list", "data": data})))
}

#[derive(Debug, Deserialize)]
pub struct EmbeddingsRequest {
    pub model: Option<String>,
    pub input: Value,
}

fn parse_embedding_inputs(input: Value) -> ApiResult<Vec<String>> {
    let inputs = match input {
        Value::String(text) => vec![text],
        Value::Array(items) => items
            .into_iter()
            .map(|item| {
                item.as_str().map(str::to_string).ok_or_else(|| {
                    ApiError::validation("input array must contain only text strings", "input")
                })
            })
            .collect::<ApiResult<Vec<_>>>()?,
        _ => {
            return Err(ApiError::validation(
                "input must be a text string or an array of text strings",
                "input",
            ));
        }
    };
    if inputs.is_empty() || inputs.len() > MAX_EMBEDDING_INPUTS {
        return Err(ApiError::validation(
            format!("input must contain 1..{MAX_EMBEDDING_INPUTS} texts"),
            "input",
        ));
    }
    if inputs
        .iter()
        .any(|text| text.chars().count() > MAX_EMBEDDING_TEXT_CHARS)
    {
        return Err(ApiError::validation(
            format!("each input is limited to {MAX_EMBEDDING_TEXT_CHARS} characters"),
            "input",
        ));
    }
    Ok(inputs)
}

pub async fn embeddings(
    State(state): State<AppState>,
    Json(request): Json<EmbeddingsRequest>,
) -> ApiResult<Json<Value>> {
    let input = parse_embedding_inputs(request.input)?;
    let result = state
        .runtime
        .embeddings(request.model, input)
        .await
        .map_err(|_| {
            ApiError::runtime("The configured local runtime could not create embeddings.")
        })?;
    let data: Vec<Value> = result
        .embeddings
        .into_iter()
        .enumerate()
        .map(|(index, embedding)| {
            json!({"object": "embedding", "index": index, "embedding": embedding})
        })
        .collect();
    let mut response = json!({
        "object": "list",
        "data": data,
        "model": result.model,
    });
    if let Some(prompt_tokens) = result.prompt_tokens {
        let mut usage = json!({"prompt_tokens": prompt_tokens.max(0)});
        if let Some(total_tokens) = result.total_tokens {
            usage["total_tokens"] = json!(total_tokens.max(0));
        }
        response["usage"] = usage;
    }
    Ok(Json(response))
}

#[derive(Debug, Deserialize)]
pub struct ChatCompletionsRequest {
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u32>,
    pub max_completion_tokens: Option<u32>,
    pub reasoning_effort: Option<String>,
    pub stream: Option<bool>,
    pub tools: Option<Value>,
    pub tool_choice: Option<Value>,
    pub functions: Option<Value>,
}

impl ChatCompletionsRequest {
    fn into_runtime_request(self) -> ApiResult<ChatRequest> {
        if self.messages.is_empty() || self.messages.len() > 128 {
            return Err(ApiError::validation(
                "messages must contain 1..128 entries",
                "messages",
            ));
        }
        if self.messages.iter().any(|message| {
            !matches!(
                message.role.as_str(),
                "system" | "user" | "assistant" | "tool"
            )
        }) {
            return Err(ApiError::validation(
                "message role must be system, user, assistant or tool",
                "messages",
            ));
        }
        if self.tools.is_some() || self.tool_choice.is_some() || self.functions.is_some() {
            return Err(ApiError::new(
                StatusCode::NOT_IMPLEMENTED,
                "unsupported_parameter",
                "Tool/function calling is not yet supported by the compatibility endpoint.",
            ));
        }
        let temperature = self.temperature.unwrap_or(0.7);
        if !temperature.is_finite() || !(0.0..=2.0).contains(&temperature) {
            return Err(ApiError::validation(
                "temperature must be between 0 and 2",
                "temperature",
            ));
        }
        let effort = match self.reasoning_effort.as_deref().map(str::trim) {
            None | Some("") => None,
            Some("low") => Some("low".to_string()),
            Some("medium") | Some("default") => Some("default".to_string()),
            Some("high") => Some("high".to_string()),
            Some("xhigh") => Some("xhigh".to_string()),
            Some("none") | Some("off") => Some("off".to_string()),
            Some(_) => {
                return Err(ApiError::validation(
                    "reasoning_effort must be low, medium, high or none",
                    "reasoning_effort",
                ));
            }
        };
        Ok(ChatRequest {
            model: self.model.filter(|model| !model.trim().is_empty()),
            messages: self.messages,
            temperature,
            effort,
            max_tokens: self.max_completion_tokens.or(self.max_tokens),
        })
    }
}

pub async fn chat_completions(
    State(state): State<AppState>,
    Json(request): Json<ChatCompletionsRequest>,
) -> ApiResult<Response> {
    let stream = request.stream.unwrap_or(false);
    let runtime_request = request.into_runtime_request()?;
    if stream {
        let model = runtime_request
            .model
            .clone()
            .unwrap_or_else(|| state.runtime.default_model().to_string());
        let receiver = state
            .runtime
            .chat_stream(runtime_request)
            .await
            .map_err(|_| {
                ApiError::runtime("The configured local runtime could not stream a response.")
            })?;
        let body = chat_stream(receiver, model, now());
        Ok(Sse::new(body)
            .keep_alive(
                KeepAlive::new()
                    .interval(Duration::from_secs(15))
                    .text("keep-alive"),
            )
            .into_response())
    } else {
        let response = state.runtime.chat(runtime_request).await.map_err(|_| {
            ApiError::runtime("The configured local runtime could not complete the request.")
        })?;
        let prompt_tokens = response.prompt_tokens.unwrap_or_default().max(0);
        let completion_tokens = response.completion_tokens.unwrap_or_default().max(0);
        Ok(Json(json!({
            "id": format!("chatcmpl-{}", uuid::Uuid::new_v4().simple()),
            "object": "chat.completion",
            "created": now(),
            "model": response.model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": response.content},
                "finish_reason": response.finish_reason.unwrap_or_else(|| "stop".to_string()),
            }],
            "usage": {
                "prompt_tokens": prompt_tokens,
                "completion_tokens": completion_tokens,
                "total_tokens": prompt_tokens.saturating_add(completion_tokens),
            },
        }))
        .into_response())
    }
}

#[derive(Debug, Deserialize)]
pub struct CompletionsRequest {
    pub model: Option<String>,
    pub prompt: Value,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u32>,
    #[serde(default)]
    pub stream: bool,
}

pub async fn completions(
    State(state): State<AppState>,
    Json(request): Json<CompletionsRequest>,
) -> ApiResult<Response> {
    if request.stream {
        return Err(ApiError::new(
            StatusCode::NOT_IMPLEMENTED,
            "unsupported_parameter",
            "Streaming text completions are not yet supported.",
        ));
    }
    let prompt = request
        .prompt
        .as_str()
        .ok_or_else(|| ApiError::validation("prompt must be a text string", "prompt"))?;
    if prompt.is_empty() || prompt.chars().count() > MAX_EMBEDDING_TEXT_CHARS {
        return Err(ApiError::validation(
            "prompt must be non-empty and at most 100000 characters",
            "prompt",
        ));
    }
    let response = complete_chat(
        &state,
        request.model,
        vec![ChatMessage::new("user", prompt)],
        request.temperature,
        request.max_tokens,
    )
    .await?;
    let usage = openai_usage(&response);
    Ok(Json(json!({
        "id": format!("cmpl-{}", uuid::Uuid::new_v4().simple()),
        "object": "text_completion",
        "created": now(),
        "model": response.model,
        "choices": [{
            "text": response.content,
            "index": 0,
            "logprobs": null,
            "finish_reason": response.finish_reason.unwrap_or_else(|| "stop".to_string()),
        }],
        "usage": usage,
    }))
    .into_response())
}

#[derive(Debug, Deserialize)]
pub struct AnthropicMessage {
    pub role: String,
    pub content: Value,
}

#[derive(Debug, Deserialize)]
pub struct AnthropicMessagesRequest {
    pub model: Option<String>,
    pub system: Option<Value>,
    pub messages: Vec<AnthropicMessage>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f64>,
    #[serde(default)]
    pub stream: bool,
}

pub async fn messages(
    State(state): State<AppState>,
    Json(request): Json<AnthropicMessagesRequest>,
) -> ApiResult<Response> {
    if request.stream {
        return Err(ApiError::new(
            StatusCode::NOT_IMPLEMENTED,
            "unsupported_parameter",
            "Streaming Anthropic Messages is not yet supported.",
        ));
    }
    let mut messages = Vec::with_capacity(request.messages.len() + 1);
    if let Some(system) = request.system {
        let prompt = system
            .as_str()
            .ok_or_else(|| ApiError::validation("system must be a text string", "system"))?;
        if !prompt.trim().is_empty() {
            messages.push(ChatMessage::new("system", prompt));
        }
    }
    if request.messages.is_empty() || request.messages.len() > 128 {
        return Err(ApiError::validation(
            "messages must contain 1..128 entries",
            "messages",
        ));
    }
    for message in request.messages {
        if !matches!(message.role.as_str(), "user" | "assistant") {
            return Err(ApiError::validation(
                "Anthropic message role must be user or assistant",
                "messages",
            ));
        }
        let content = message.content.as_str().ok_or_else(|| {
            ApiError::validation(
                "only text content blocks are currently supported",
                "messages",
            )
        })?;
        messages.push(ChatMessage::new(&message.role, content));
    }
    let response = complete_chat(
        &state,
        request.model,
        messages,
        request.temperature,
        request.max_tokens,
    )
    .await?;
    let stop_reason = if response.finish_reason.as_deref() == Some("length") {
        "max_tokens"
    } else {
        "end_turn"
    };
    Ok(Json(json!({
        "id": format!("msg_{}", uuid::Uuid::new_v4().simple()),
        "type": "message",
        "role": "assistant",
        "model": response.model,
        "content": [{"type": "text", "text": response.content}],
        "stop_reason": stop_reason,
        "stop_sequence": null,
        "usage": {
            "input_tokens": response.prompt_tokens.unwrap_or_default().max(0),
            "output_tokens": response.completion_tokens.unwrap_or_default().max(0),
        },
    }))
    .into_response())
}

#[derive(Debug, Deserialize)]
pub struct ResponsesRequest {
    pub model: Option<String>,
    pub input: Value,
    pub instructions: Option<String>,
    pub temperature: Option<f64>,
    pub max_output_tokens: Option<u32>,
    #[serde(default)]
    pub stream: bool,
}

pub async fn responses(
    State(state): State<AppState>,
    Json(request): Json<ResponsesRequest>,
) -> ApiResult<Response> {
    if request.stream {
        return Err(ApiError::new(
            StatusCode::NOT_IMPLEMENTED,
            "unsupported_parameter",
            "Streaming Responses API requests are not yet supported.",
        ));
    }
    let input = request
        .input
        .as_str()
        .ok_or_else(|| ApiError::validation("input must be a text string", "input"))?;
    if input.is_empty() || input.chars().count() > MAX_EMBEDDING_TEXT_CHARS {
        return Err(ApiError::validation(
            "input must be non-empty and at most 100000 characters",
            "input",
        ));
    }
    let mut messages = Vec::with_capacity(2);
    if let Some(instructions) = request.instructions.as_deref()
        && !instructions.trim().is_empty()
    {
        messages.push(ChatMessage::new("system", instructions));
    }
    messages.push(ChatMessage::new("user", input));
    let response = complete_chat(
        &state,
        request.model,
        messages,
        request.temperature,
        request.max_output_tokens,
    )
    .await?;
    let usage = openai_usage(&response);
    Ok(Json(json!({
        "id": format!("resp_{}", uuid::Uuid::new_v4().simple()),
        "object": "response",
        "created_at": now(),
        "status": "completed",
        "model": response.model,
        "output": [{
            "id": format!("msg_{}", uuid::Uuid::new_v4().simple()),
            "type": "message",
            "status": "completed",
            "role": "assistant",
            "content": [{"type": "output_text", "text": response.content, "annotations": []}],
        }],
        "output_text": response.content,
        "usage": {
            "input_tokens": usage["prompt_tokens"],
            "output_tokens": usage["completion_tokens"],
            "total_tokens": usage["total_tokens"],
        },
    }))
    .into_response())
}

async fn complete_chat(
    state: &AppState,
    model: Option<String>,
    messages: Vec<ChatMessage>,
    temperature: Option<f64>,
    max_tokens: Option<u32>,
) -> ApiResult<ChatResponse> {
    if messages.is_empty() || messages.len() > 128 {
        return Err(ApiError::validation(
            "messages must contain 1..128 entries",
            "messages",
        ));
    }
    let temperature = temperature.unwrap_or(0.7);
    if !temperature.is_finite() || !(0.0..=2.0).contains(&temperature) {
        return Err(ApiError::validation(
            "temperature must be between 0 and 2",
            "temperature",
        ));
    }
    state
        .runtime
        .chat(ChatRequest {
            model,
            messages,
            temperature,
            effort: None,
            max_tokens,
        })
        .await
        .map_err(|_| {
            ApiError::runtime("The configured local runtime could not complete the request.")
        })
}

fn openai_usage(response: &ChatResponse) -> Value {
    let prompt_tokens = response.prompt_tokens.unwrap_or_default().max(0);
    let completion_tokens = response.completion_tokens.unwrap_or_default().max(0);
    json!({
        "prompt_tokens": prompt_tokens,
        "completion_tokens": completion_tokens,
        "total_tokens": prompt_tokens.saturating_add(completion_tokens),
    })
}

enum StreamState {
    Reading,
    SendDone,
    Finished,
}

fn chat_stream(
    receiver: ChunkReceiver,
    model: String,
    created: i64,
) -> impl futures_util::Stream<Item = Result<Event, Infallible>> {
    futures_util::stream::unfold(
        (receiver, StreamState::Reading),
        move |(mut receiver, state)| {
            let model = model.clone();
            async move {
                match state {
                    StreamState::Reading => match receiver.recv().await {
                        Some(Ok(StreamChunk::Delta(content))) => {
                            let data = json!({
                                "id": "chatcmpl-local",
                                "object": "chat.completion.chunk",
                                "created": created,
                                "model": model,
                                "choices": [{"index": 0, "delta": {"content": content}, "finish_reason": null}],
                            });
                            Some((
                                Ok(Event::default().data(data.to_string())),
                                (receiver, StreamState::Reading),
                            ))
                        }
                        Some(Ok(StreamChunk::Done {
                            prompt_tokens,
                            completion_tokens,
                            finish_reason,
                        })) => {
                            let mut data = json!({
                                "id": "chatcmpl-local",
                                "object": "chat.completion.chunk",
                                "created": created,
                                "model": model,
                                "choices": [{"index": 0, "delta": {}, "finish_reason": finish_reason.unwrap_or_else(|| "stop".to_string())}],
                            });
                            if let (Some(prompt_tokens), Some(completion_tokens)) =
                                (prompt_tokens, completion_tokens)
                            {
                                data["usage"] = json!({
                                    "prompt_tokens": prompt_tokens,
                                    "completion_tokens": completion_tokens,
                                    "total_tokens": prompt_tokens.saturating_add(completion_tokens),
                                });
                            }
                            Some((
                                Ok(Event::default().data(data.to_string())),
                                (receiver, StreamState::SendDone),
                            ))
                        }
                        Some(Err(_)) => {
                            let data =
                                json!({"error": {"message": "The local runtime stream failed."}});
                            Some((
                                Ok(Event::default().data(data.to_string())),
                                (receiver, StreamState::SendDone),
                            ))
                        }
                        None => Some((
                            Ok(Event::default().data("[DONE]")),
                            (receiver, StreamState::Finished),
                        )),
                    },
                    StreamState::SendDone => Some((
                        Ok(Event::default().data("[DONE]")),
                        (receiver, StreamState::Finished),
                    )),
                    StreamState::Finished => None,
                }
            }
        },
    )
}
