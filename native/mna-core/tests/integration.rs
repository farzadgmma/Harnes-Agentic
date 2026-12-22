use std::collections::VecDeque;
use std::convert::Infallible;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event as SseEvent, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use futures_util::StreamExt;
use mna_core::events::now;
use mna_core::runtime::LlamaCppAdapter;
use mna_core::{AppState, build_router, config::Config, db, tools, worker};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_stream::wrappers::ReceiverStream;

#[derive(Clone)]
enum MockReply {
    Chat {
        content: String,
    },
    Stream {
        chunks: Vec<String>,
        prompt_tokens: i64,
        completion_tokens: i64,
    },
}

#[derive(Clone)]
struct MockState {
    script: Arc<Mutex<VecDeque<MockReply>>>,
    calls: Arc<Mutex<Vec<Value>>>,
}

fn tool_reply(tool: &str, arguments: Value) -> MockReply {
    MockReply::Chat {
        content: json!({"tool": tool, "arguments": arguments}).to_string(),
    }
}

fn final_reply(text: &str) -> MockReply {
    MockReply::Chat {
        content: json!({"final": text}).to_string(),
    }
}

async fn mock_chat(State(mock): State<MockState>, Json(body): Json<Value>) -> Response {
    mock.calls.lock().unwrap().push(body.clone());
    let reply = mock
        .script
        .lock()
        .unwrap()
        .pop_front()
        .unwrap_or(MockReply::Chat {
            content: "mock default".into(),
        });
    let stream = body
        .get("stream")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if stream {
        let (chunks, prompt_tokens, completion_tokens) = match reply {
            MockReply::Stream {
                chunks,
                prompt_tokens,
                completion_tokens,
            } => (chunks, prompt_tokens, completion_tokens),
            MockReply::Chat { content } => (vec![content], 10, 5),
        };
        let (tx, rx) = mpsc::channel::<Result<SseEvent, std::convert::Infallible>>(32);
        tokio::spawn(async move {
            for chunk in chunks {
                let data = json!({"choices":[{"delta":{"content": chunk},"finish_reason": null}]});
                let _ = tx
                    .send(Ok(SseEvent::default().data(data.to_string())))
                    .await;
            }
            let data = json!({"choices":[{"delta":{},"finish_reason":"stop"}],"usage":{"prompt_tokens": prompt_tokens,"completion_tokens": completion_tokens}});
            let _ = tx
                .send(Ok(SseEvent::default().data(data.to_string())))
                .await;
            let _ = tx.send(Ok(SseEvent::default().data("[DONE]"))).await;
        });
        Sse::new(ReceiverStream::new(rx)).into_response()
    } else {
        let content = match reply {
            MockReply::Chat { content } => content,
            MockReply::Stream { chunks, .. } => chunks.join(""),
        };
        Json(json!({
            "model": "mock-model",
            "choices": [{"message": {"role": "assistant", "content": content}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        }))
        .into_response()
    }
}

async fn mock_embeddings(Json(body): Json<Value>) -> Json<Value> {
    let input_count = body["input"].as_array().map_or(1, Vec::len);
    let data = (0..input_count)
        .map(|index| {
            json!({
                "object": "embedding",
                "index": index,
                "embedding": [0.125, 0.25, 0.5],
            })
        })
        .collect::<Vec<_>>();
    Json(json!({
        "object": "list",
        "data": data,
        "model": "mock-model",
        "usage": {"prompt_tokens": 3, "total_tokens": 3},
    }))
}

async fn start_mock(script: Vec<MockReply>) -> (String, MockState, JoinHandle<()>) {
    let mock = MockState {
        script: Arc::new(Mutex::new(script.into())),
        calls: Arc::new(Mutex::new(Vec::new())),
    };
    let router = Router::new()
        .route("/health", get(|| async { Json(json!({"status": "ok"})) }))
        .route(
            "/v1/models",
            get(|| async { Json(json!({"data": [{"id": "mock-model"}]})) }),
        )
        .route("/v1/embeddings", post(mock_embeddings))
        .route("/v1/chat/completions", post(mock_chat))
        .with_state(mock.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    (format!("http://{addr}/v1"), mock, handle)
}

#[derive(Clone)]
struct DownloadMock {
    bytes: Arc<Vec<u8>>,
    range_starts: Arc<Mutex<Vec<u64>>>,
    chunk_delay: Duration,
    misreport_range_start: bool,
    reject_range_with_wrong_total: bool,
}

async fn download_mock_file(State(mock): State<DownloadMock>, headers: HeaderMap) -> Response {
    let total = mock.bytes.len() as u64;
    let requested_start = headers
        .get("range")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("bytes="))
        .and_then(|value| value.split_once('-'))
        .and_then(|(start, _)| start.parse::<u64>().ok());

    let (status, start, content_range) = match requested_start {
        Some(start) => {
            mock.range_starts.lock().unwrap().push(start);
            if mock.reject_range_with_wrong_total {
                (
                    StatusCode::RANGE_NOT_SATISFIABLE,
                    0,
                    Some(format!("bytes */{}", total + 1)),
                )
            } else if start >= total {
                (
                    StatusCode::RANGE_NOT_SATISFIABLE,
                    0,
                    Some(format!("bytes */{total}")),
                )
            } else {
                let reported_start = if mock.misreport_range_start { 0 } else { start };
                (
                    StatusCode::PARTIAL_CONTENT,
                    start,
                    Some(format!("bytes {reported_start}-{}/{total}", total - 1)),
                )
            }
        }
        None => (StatusCode::OK, 0, None),
    };

    if status == StatusCode::RANGE_NOT_SATISFIABLE {
        let mut response = Response::builder().status(status);
        if let Some(value) = content_range {
            response = response.header("content-range", value);
        }
        return response.body(Body::empty()).unwrap();
    }

    let payload = mock.bytes[start as usize..].to_vec();
    let chunks: Vec<Result<Vec<u8>, Infallible>> = payload
        .chunks(16 * 1024)
        .map(|chunk| Ok(chunk.to_vec()))
        .collect();
    let delay = mock.chunk_delay;
    let stream = futures_util::stream::iter(chunks).then(move |chunk| async move {
        if !delay.is_zero() {
            tokio::time::sleep(delay).await;
        }
        chunk
    });
    let mut response = Response::builder()
        .status(status)
        .header("content-length", payload.len().to_string());
    if let Some(value) = content_range {
        response = response.header("content-range", value);
    }
    response.body(Body::from_stream(stream)).unwrap()
}

async fn start_download_mock(
    bytes: Vec<u8>,
    chunk_delay: Duration,
) -> (String, DownloadMock, JoinHandle<()>) {
    start_download_mock_with_range_behavior(bytes, chunk_delay, false, false).await
}

async fn start_download_mock_with_range_behavior(
    bytes: Vec<u8>,
    chunk_delay: Duration,
    misreport_range_start: bool,
    reject_range_with_wrong_total: bool,
) -> (String, DownloadMock, JoinHandle<()>) {
    let mock = DownloadMock {
        bytes: Arc::new(bytes),
        range_starts: Arc::new(Mutex::new(Vec::new())),
        chunk_delay,
        misreport_range_start,
        reject_range_with_wrong_total,
    };
    let router = Router::new()
        .route("/model.gguf", get(download_mock_file))
        .with_state(mock.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    (format!("http://{addr}/model.gguf"), mock, handle)
}

struct TestApp {
    base: String,
    token: String,
    client: reqwest::Client,
    state: AppState,
    dir: PathBuf,
    server: JoinHandle<()>,
    mock_server: JoinHandle<()>,
    mock: MockState,
}

impl Drop for TestApp {
    fn drop(&mut self) {
        self.server.abort();
        self.mock_server.abort();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn start_app(script: Vec<MockReply>, worker_enabled: bool) -> TestApp {
    let dir = std::env::temp_dir().join(format!("mna-core-it-{}", uuid::Uuid::new_v4()));
    let project = dir.join("project");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(project.join("sample.txt"), "hello world\nsecond line\n").unwrap();
    let project = project.canonicalize().unwrap();
    let (runtime_base, mock, mock_server) = start_mock(script).await;
    let mut config = Config::for_tests(dir.join("data"), runtime_base, project);
    config.worker_enabled = worker_enabled;
    let pool = db::connect(&config.database_path).await.unwrap();
    let runtime = Arc::new(LlamaCppAdapter::new(
        config.runtime_base.clone(),
        String::new(),
        "mock-model".into(),
    ));
    let state = AppState::new(pool, config, runtime);
    if worker_enabled {
        worker::spawn_worker(state.clone());
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = build_router(state.clone());
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    TestApp {
        base: format!("http://{addr}"),
        token: state.config.control_token.clone(),
        client: reqwest::Client::new(),
        state,
        dir,
        server,
        mock_server,
        mock,
    }
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    async fn get(&self, path: &str) -> reqwest::Response {
        self.client
            .get(self.url(path))
            .bearer_auth(&self.token)
            .send()
            .await
            .unwrap()
    }

    async fn post(&self, path: &str, body: Value) -> reqwest::Response {
        self.client
            .post(self.url(path))
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await
            .unwrap()
    }

    async fn create_session(&self, title: &str) -> String {
        let response = self.post("/api/v1/sessions", json!({"title": title})).await;
        assert_eq!(response.status(), 201);
        let body: Value = response.json().await.unwrap();
        body["id"].as_str().unwrap().to_string()
    }

    async fn wait_job_status(&self, id: &str, wanted: &[&str], timeout: Duration) -> Value {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let job: Value = self
                .get(&format!("/api/v1/jobs/{id}"))
                .await
                .json()
                .await
                .unwrap();
            let status = job["status"].as_str().unwrap_or("").to_string();
            if wanted.contains(&status.as_str()) {
                return job;
            }
            if tokio::time::Instant::now() > deadline {
                panic!("job {id} stayed in status '{status}': {job}");
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    async fn wait_download_status(&self, id: &str, wanted: &[&str], timeout: Duration) -> Value {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let response = self.get(&format!("/api/v1/downloads/{id}")).await;
            let status_code = response.status();
            let download: Value = response.json().await.unwrap();
            assert_eq!(status_code, StatusCode::OK, "download lookup: {download}");
            let status = download["status"].as_str().unwrap_or("").to_string();
            if wanted.contains(&status.as_str()) {
                return download;
            }
            if tokio::time::Instant::now() > deadline {
                panic!("download {id} stayed in status '{status}': {download}");
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

async fn wait_for_nonempty_file(path: &Path, timeout: Duration) -> u64 {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let size = std::fs::metadata(path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        if size > 0 {
            return size;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "file '{}' stayed empty",
            path.display()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn create_and_pause_download(
    app: &TestApp,
    url: &str,
    expected_sha256: &str,
    target_dir: &Path,
    filename: &str,
) -> (String, PathBuf) {
    let created = app
        .post(
            "/api/v1/downloads",
            json!({
                "url": url,
                "filename": filename,
                "expected_sha256": expected_sha256,
                "target_dir": target_dir.to_string_lossy(),
            }),
        )
        .await;
    assert_eq!(created.status(), StatusCode::OK);
    let queued: Value = created.json().await.unwrap();
    let download_id = queued["id"].as_str().unwrap().to_string();
    let dest_path = PathBuf::from(queued["dest_path"].as_str().unwrap());
    let part_path = PathBuf::from(format!("{}.part", dest_path.display()));
    let partial_size = wait_for_nonempty_file(&part_path, Duration::from_secs(5)).await;

    let pause = app
        .post(&format!("/api/v1/downloads/{download_id}/pause"), json!({}))
        .await;
    assert_eq!(pause.status(), StatusCode::OK);
    let paused = app
        .wait_download_status(&download_id, &["paused"], Duration::from_secs(5))
        .await;
    assert!(
        paused["downloaded_bytes"].as_i64().unwrap() >= partial_size as i64,
        "pause must persist at least the bytes already present in the partial file"
    );
    // Let the paused task release its old control before resume registers a new one.
    tokio::time::sleep(Duration::from_millis(25)).await;
    (download_id, dest_path)
}

async fn read_sse_until(response: reqwest::Response, needle: &str, timeout: Duration) -> String {
    let mut buffer = String::new();
    let mut stream = response.bytes_stream();
    let _ = tokio::time::timeout(timeout, async {
        while let Some(chunk) = stream.next().await {
            let Ok(bytes) = chunk else { break };
            buffer.push_str(&String::from_utf8_lossy(&bytes));
            if buffer.contains(needle) {
                break;
            }
        }
    })
    .await;
    buffer
}

#[tokio::test]
async fn health_is_public_but_api_requires_token_and_redacts_diagnostics() {
    let app = start_app(vec![], false).await;

    let health = app.client.get(app.url("/health")).send().await.unwrap();
    assert_eq!(health.status(), 200);
    let body: Value = health.json().await.unwrap();
    assert_eq!(body["status"], "ok");

    let unauth = app
        .client
        .get(app.url("/api/v1/system/health"))
        .send()
        .await
        .unwrap();
    assert_eq!(unauth.status(), 401);
    assert!(
        unauth.headers()["content-type"]
            .to_str()
            .unwrap()
            .contains("application/problem+json")
    );
    let problem: Value = unauth.json().await.unwrap();
    assert_eq!(problem["code"], "unauthorized");
    assert!(problem["trace_id"].is_string());

    let wrong = app
        .client
        .get(app.url("/api/v1/system/health"))
        .bearer_auth("wrong-token")
        .send()
        .await
        .unwrap();
    assert_eq!(wrong.status(), 401);

    let ok = app.get("/api/v1/system/health").await;
    assert_eq!(ok.status(), 200);

    let header_auth = app
        .client
        .get(app.url("/api/v1/system/health"))
        .header("X-MNA-Control-Key", &app.token)
        .send()
        .await
        .unwrap();
    assert_eq!(header_auth.status(), 200);

    let bad_origin = app
        .client
        .post(app.url("/api/v1/sessions"))
        .bearer_auth(&app.token)
        .header("Origin", "http://evil.example")
        .json(&json!({"title": "x"}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_origin.status(), 403);
    let problem: Value = bad_origin.json().await.unwrap();
    assert_eq!(problem["code"], "origin_not_allowed");

    let good_origin = app
        .client
        .post(app.url("/api/v1/sessions"))
        .bearer_auth(&app.token)
        .header("Origin", "http://localhost:1420")
        .json(&json!({"title": "browser"}))
        .send()
        .await
        .unwrap();
    assert_eq!(good_origin.status(), 201);

    let diagnostics = app.get("/api/v1/system/diagnostics").await;
    assert_eq!(diagnostics.status(), 200);
    let text = diagnostics.text().await.unwrap();
    assert!(
        !text.contains(&app.token),
        "diagnostics leaked the control token"
    );
    let body: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(body["redacted"], true);
    assert_eq!(body["control_token_configured"], true);
    assert_eq!(body["runtime_key_configured"], false);
    assert_eq!(body["schema_version"], 3);
}

#[tokio::test]
async fn sessions_events_and_sse_replay() {
    let app = start_app(vec![], false).await;
    let session_id = app.create_session("first").await;

    let events: Value = app
        .get(&format!("/api/v1/sessions/{session_id}/events"))
        .await
        .json()
        .await
        .unwrap();
    let list = events.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["type"], "session.created");
    let first_seq = list[0]["seq"].as_i64().unwrap();

    // Create a job bound to the session to produce another event.
    let response = app
        .post(
            "/api/v1/jobs",
            json!({"name": "event job", "session_id": session_id, "kind": "generic"}),
        )
        .await;
    assert_eq!(response.status(), 201);
    let job: Value = response.json().await.unwrap();
    let job_id = job["id"].as_str().unwrap().to_string();

    // SSE replay from seq 0 should include both events.
    let response = app
        .get(&format!(
            "/api/v1/sessions/{session_id}/events/stream?after_seq=0"
        ))
        .await;
    assert_eq!(response.status(), 200);
    let text = read_sse_until(response, "job.queued", Duration::from_secs(5)).await;
    assert!(
        text.contains("session.created"),
        "missing replayed session.created: {text}"
    );
    assert!(text.contains("job.queued"), "missing job.queued: {text}");
    assert!(text.contains("id: "), "missing SSE id field: {text}");

    // Replay with Last-Event-ID must skip events at or before that sequence.
    let response = app
        .client
        .get(app.url(&format!("/api/v1/sessions/{session_id}/events/stream")))
        .bearer_auth(&app.token)
        .header("Last-Event-ID", first_seq.to_string())
        .send()
        .await
        .unwrap();
    let text = read_sse_until(response, "job.queued", Duration::from_secs(5)).await;
    assert!(
        text.contains("job.queued"),
        "missing live/replayed job.queued: {text}"
    );
    assert!(
        !text.contains("session.created"),
        "replayed an event at/before Last-Event-ID: {text}"
    );

    // Global event stream filtered by job id.
    let response = app
        .get(&format!("/api/v1/events/stream?job_id={job_id}"))
        .await;
    let text = read_sse_until(response, "job.queued", Duration::from_secs(5)).await;
    assert!(text.contains("job.queued"));

    let session: Value = app
        .get(&format!("/api/v1/sessions/{session_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(session["session"]["id"], session_id);
    assert!(session["events"].as_array().unwrap().len() >= 2);
}

#[tokio::test]
async fn job_transitions_are_guarded() {
    let app = start_app(vec![], false).await;
    let response = app.post("/api/v1/jobs", json!({"name": "manual"})).await;
    assert_eq!(response.status(), 201);
    let job: Value = response.json().await.unwrap();
    let id = job["id"].as_str().unwrap().to_string();
    assert_eq!(job["status"], "queued");
    assert_eq!(job["version"], 1);

    let running: Value = app
        .post(
            &format!("/api/v1/jobs/{id}/transition"),
            json!({"to": "running", "expected_version": 1}),
        )
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(running["status"], "running");
    assert_eq!(running["attempts"], 1);
    assert_eq!(running["version"], 2);

    let illegal = app
        .post(
            &format!("/api/v1/jobs/{id}/transition"),
            json!({"to": "queued"}),
        )
        .await;
    assert_eq!(illegal.status(), 409);
    let problem: Value = illegal.json().await.unwrap();
    assert_eq!(problem["code"], "invalid_transition");

    let stale = app
        .post(
            &format!("/api/v1/jobs/{id}/transition"),
            json!({"to": "succeeded", "expected_version": 1}),
        )
        .await;
    assert_eq!(stale.status(), 409);
    let problem: Value = stale.json().await.unwrap();
    assert_eq!(problem["code"], "version_conflict");

    let done = app
        .post(
            &format!("/api/v1/jobs/{id}/transition"),
            json!({"to": "succeeded", "expected_version": 2}),
        )
        .await;
    assert_eq!(done.status(), 200);
    let cancel = app
        .post(&format!("/api/v1/jobs/{id}/cancel"), json!({}))
        .await;
    assert_eq!(cancel.status(), 409);
    let problem: Value = cancel.json().await.unwrap();
    assert_eq!(problem["code"], "job_terminal");
}

#[tokio::test]
async fn policy_dry_run_and_approval_bound_tool_execution() {
    let app = start_app(vec![], false).await;

    let eval: Value = app
        .post(
            "/api/v1/policy/evaluate",
            json!({"tool": "fs_read", "arguments": {"path": "sample.txt"}}),
        )
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(eval["decision"], "allow");
    assert_eq!(eval["rule_id"], "allow.read_only_tools");

    let eval: Value = app
        .post(
            "/api/v1/policy/evaluate",
            json!({"tool": "fs_write", "arguments": {"path": "out.txt", "content": "x"}}),
        )
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(eval["decision"], "ask");

    let eval: Value = app
        .post(
            "/api/v1/policy/evaluate",
            json!({"tool": "shell_run", "arguments": {"command": "Stop-Process -Id 8656"}}),
        )
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(eval["decision"], "deny");
    assert_eq!(eval["hard_deny"], true);

    let eval: Value = app
        .post(
            "/api/v1/policy/evaluate",
            json!({"tool": "fs_read", "arguments": {"path": "../escape.txt"}}),
        )
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(eval["decision"], "deny");
    assert_eq!(eval["hard_deny"], true);

    let session_id = app.create_session("tool test").await;
    let write_args = json!({"path": "out.txt", "content": "hello-mna"});
    let response = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "fs_write", "arguments": write_args, "session_id": session_id}),
        )
        .await;
    assert_eq!(response.status(), 409);
    let problem: Value = response.json().await.unwrap();
    assert_eq!(problem["code"], "approval_required");
    let approval = &problem["details"]["approval"];
    let approval_id = approval["id"].as_str().unwrap().to_string();
    let approval_hash = approval["arguments_hash"].as_str().unwrap().to_string();
    assert!(
        !app.dir.join("project/out.txt").exists(),
        "file written before approval"
    );

    let wrong_hash = app
        .post(
            &format!("/api/v1/approvals/{approval_id}/decision"),
            json!({"decision": "approved", "arguments_hash": "not-the-hash"}),
        )
        .await;
    assert_eq!(wrong_hash.status(), 409);
    let problem: Value = wrong_hash.json().await.unwrap();
    assert_eq!(problem["code"], "approval_arguments_mismatch");

    let approved = app
        .post(
            &format!("/api/v1/approvals/{approval_id}/decision"),
            json!({"decision": "approved", "arguments_hash": approval_hash, "actor": "tester"}),
        )
        .await;
    assert_eq!(approved.status(), 200);
    let body: Value = approved.json().await.unwrap();
    assert_eq!(body["status"], "approved");
    assert_eq!(body["decision_actor"], "tester");

    let replay = app
        .post(
            &format!("/api/v1/approvals/{approval_id}/decision"),
            json!({"decision": "approved", "arguments_hash": approval_hash}),
        )
        .await;
    assert_eq!(replay.status(), 409);
    let problem: Value = replay.json().await.unwrap();
    assert_eq!(problem["code"], "approval_already_decided");

    let tampered = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "fs_write", "arguments": {"path": "out.txt", "content": "tampered"}, "session_id": session_id, "approval_id": approval_id}),
        )
        .await;
    assert_eq!(tampered.status(), 409);
    let problem: Value = tampered.json().await.unwrap();
    assert_eq!(problem["code"], "approval_arguments_mismatch");

    let executed = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "fs_write", "arguments": write_args, "session_id": session_id, "approval_id": approval_id}),
        )
        .await;
    assert_eq!(executed.status(), 200);
    let body: Value = executed.json().await.unwrap();
    assert_eq!(body["ok"], true);
    assert_eq!(body["receipt"]["status"], "succeeded");
    assert_eq!(body["receipt"]["approval_id"], approval_id);
    assert_eq!(
        std::fs::read_to_string(app.dir.join("project/out.txt")).unwrap(),
        "hello-mna"
    );

    // Single-use approval: a second execution with the same approval must be refused.
    let reuse = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "fs_write", "arguments": write_args, "session_id": session_id, "approval_id": approval_id}),
        )
        .await;
    assert_eq!(reuse.status(), 409);
    let problem: Value = reuse.json().await.unwrap();
    assert_eq!(problem["code"], "approval_already_used");

    let receipts: Value = app
        .get(&format!("/api/v1/receipts?session_id={session_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(receipts.as_array().unwrap().len(), 1);
    assert_eq!(receipts[0]["tool_name"], "fs_write");

    // Hard-denied shell command never runs and leaves a denied receipt.
    let denied = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "shell_run", "arguments": {"command": "Stop-Process -Id 8656"}, "session_id": session_id}),
        )
        .await;
    assert_eq!(denied.status(), 403);
    let problem: Value = denied.json().await.unwrap();
    assert_eq!(problem["code"], "denied_by_policy");
    assert_eq!(problem["details"]["receipt"]["status"], "denied");
}

#[tokio::test]
async fn shell_tool_runs_only_after_approval_and_returns_bounded_output() {
    let app = start_app(vec![], false).await;
    let session_id = app.create_session("shell test").await;
    let command = if cfg!(windows) {
        "Write-Output mna-shell-ok"
    } else {
        "printf mna-shell-ok"
    };
    let args = json!({"command": command});
    let response = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "shell_run", "arguments": args, "session_id": session_id}),
        )
        .await;
    assert_eq!(response.status(), 409);
    let problem: Value = response.json().await.unwrap();
    let approval = &problem["details"]["approval"];
    let approval_id = approval["id"].as_str().unwrap().to_string();
    let hash = approval["arguments_hash"].as_str().unwrap().to_string();
    let approved = app
        .post(
            &format!("/api/v1/approvals/{approval_id}/decision"),
            json!({"decision": "approved", "arguments_hash": hash}),
        )
        .await;
    assert_eq!(approved.status(), 200);

    let executed = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "shell_run", "arguments": args, "session_id": session_id, "approval_id": approval_id}),
        )
        .await;
    assert_eq!(executed.status(), 200);
    let body: Value = executed.json().await.unwrap();
    assert_eq!(body["ok"], true);
    assert_eq!(body["outcome"]["exit_code"], 0);
    let stdout = body["outcome"]["content"]["stdout"].as_str().unwrap();
    assert!(stdout.contains("mna-shell-ok"), "stdout was: {stdout}");
    assert_eq!(body["receipt"]["exit_code"], 0);
}

#[tokio::test]
async fn agent_job_pauses_for_approval_and_resumes_once() {
    let script = vec![
        tool_reply(
            "fs_write",
            json!({"path": "agent.txt", "content": "written-by-agent"}),
        ),
        final_reply("done writing"),
    ];
    let app = start_app(script, true).await;
    let session_id = app.create_session("agent write").await;
    let response = app
        .post(
            "/api/v1/jobs",
            json!({
                "name": "agent write",
                "session_id": session_id,
                "kind": "agent",
                "input": {"goal": "write the file", "max_steps": 5}
            }),
        )
        .await;
    assert_eq!(response.status(), 201);
    let job: Value = response.json().await.unwrap();
    let job_id = job["id"].as_str().unwrap().to_string();

    let paused = app
        .wait_job_status(&job_id, &["paused"], Duration::from_secs(10))
        .await;
    assert_eq!(paused["status"], "paused");
    assert!(!app.dir.join("project/agent.txt").exists());

    let approvals: Value = app
        .get(&format!("/api/v1/approvals?job_id={job_id}&status=pending"))
        .await
        .json()
        .await
        .unwrap();
    let pending = approvals.as_array().unwrap();
    assert_eq!(pending.len(), 1);
    let approval_id = pending[0]["id"].as_str().unwrap().to_string();
    let hash = pending[0]["arguments_hash"].as_str().unwrap().to_string();
    assert_eq!(pending[0]["tool_name"], "fs_write");

    let approved = app
        .post(
            &format!("/api/v1/approvals/{approval_id}/decision"),
            json!({"decision": "approved", "arguments_hash": hash}),
        )
        .await;
    assert_eq!(approved.status(), 200);
    let body: Value = approved.json().await.unwrap();
    assert_eq!(body["job_resumed"], true);

    let done = app
        .wait_job_status(&job_id, &["succeeded"], Duration::from_secs(10))
        .await;
    let result: Value = serde_json::from_str(done["result_json"].as_str().unwrap()).unwrap();
    assert_eq!(result["answer"], "done writing");
    assert_eq!(
        std::fs::read_to_string(app.dir.join("project/agent.txt")).unwrap(),
        "written-by-agent"
    );
    let receipts: Value = app
        .get(&format!("/api/v1/receipts?job_id={job_id}"))
        .await
        .json()
        .await
        .unwrap();
    let receipts = receipts.as_array().unwrap();
    assert_eq!(receipts.len(), 1, "tool must execute exactly once");
    assert_eq!(receipts[0]["approval_id"], approval_id);
    assert_eq!(
        app.mock.calls.lock().unwrap().len(),
        2,
        "one model call per step"
    );

    let events: Value = app
        .get(&format!("/api/v1/jobs/{job_id}/events"))
        .await
        .json()
        .await
        .unwrap();
    let types: Vec<String> = events
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["type"].as_str().map(|s| s.to_string()))
        .collect();
    for expected in [
        "job.queued",
        "job.started",
        "tool.requested",
        "approval.required",
        "job.paused",
        "approval.decided",
        "job.resumed",
        "tool.executed",
        "job.succeeded",
    ] {
        assert!(
            types.iter().any(|t| t == expected),
            "missing event {expected} in {types:?}"
        );
    }
}

#[tokio::test]
async fn agent_long_multistep_runs_over_12_tool_interactions() {
    let mut script = Vec::new();
    for _ in 0..13 {
        script.push(tool_reply("fs_list", json!({"path": "."})));
    }
    script.push(final_reply("completed 13 tool steps"));
    let app = start_app(script, true).await;
    let session_id = app.create_session("long agent").await;
    let response = app
        .post(
            "/api/v1/jobs",
            json!({
                "name": "long agent",
                "session_id": session_id,
                "kind": "agent",
                "input": {"goal": "inspect repeatedly", "max_steps": 20}
            }),
        )
        .await;
    assert_eq!(response.status(), 201);
    let job_id = response.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    let done = app
        .wait_job_status(&job_id, &["succeeded"], Duration::from_secs(30))
        .await;
    let result: Value = serde_json::from_str(done["result_json"].as_str().unwrap()).unwrap();
    assert_eq!(result["answer"], "completed 13 tool steps");
    assert_eq!(result["steps"], 14);
    let receipts: Value = app
        .get(&format!("/api/v1/receipts?job_id={job_id}"))
        .await
        .json()
        .await
        .unwrap();
    let receipts = receipts.as_array().unwrap();
    assert_eq!(receipts.len(), 13);
    assert!(receipts.iter().all(|r| r["status"] == "succeeded"));
    assert_eq!(app.mock.calls.lock().unwrap().len(), 14);
}

#[tokio::test]
async fn agent_step_budget_is_enforced() {
    let mut script = Vec::new();
    for _ in 0..5 {
        script.push(tool_reply("fs_list", json!({"path": "."})));
    }
    let app = start_app(script, true).await;
    let session_id = app.create_session("budget").await;
    let response = app
        .post(
            "/api/v1/jobs",
            json!({
                "name": "budget",
                "session_id": session_id,
                "kind": "agent",
                "input": {"goal": "loop forever", "max_steps": 2}
            }),
        )
        .await;
    assert_eq!(response.status(), 201);
    let job_id = response.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let failed = app
        .wait_job_status(&job_id, &["failed"], Duration::from_secs(15))
        .await;
    assert_eq!(failed["error"], "step_budget_exceeded");
    assert_eq!(app.mock.calls.lock().unwrap().len(), 2);
    let receipts: Value = app
        .get(&format!("/api/v1/receipts?job_id={job_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(receipts.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn worker_recovers_expired_lease_without_duplicate_side_effects() {
    let app = start_app(vec![final_reply("resumed after crash")], false).await;
    let session_id = app.create_session("recovery").await;
    let response = app
        .post(
            "/api/v1/jobs",
            json!({
                "name": "recover",
                "session_id": session_id,
                "kind": "agent",
                "input": {"goal": "write crash.txt", "max_steps": 5}
            }),
        )
        .await;
    assert_eq!(response.status(), 201);
    let job_id = response.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    let args = json!({"path": "crash.txt", "content": "new-content"});
    let approval_resp = app
        .post(
            "/api/v1/approvals",
            json!({
                "session_id": session_id,
                "job_id": job_id,
                "server_name": "mna",
                "tool_name": "fs_write",
                "arguments": args,
                "ttl_seconds": 300
            }),
        )
        .await;
    assert_eq!(approval_resp.status(), 201);
    let approval: Value = approval_resp.json().await.unwrap();
    let approval_id = approval["id"].as_str().unwrap().to_string();
    let hash = approval["arguments_hash"].as_str().unwrap().to_string();
    let approved = app
        .post(
            &format!("/api/v1/approvals/{approval_id}/decision"),
            json!({"decision": "approved", "arguments_hash": hash}),
        )
        .await;
    assert_eq!(approved.status(), 200);

    // Simulate a crash after the tool executed and its receipt was written, but before the checkpoint advanced.
    std::fs::write(app.dir.join("project/crash.txt"), "already-written").unwrap();
    let checkpoint = json!({
        "goal": "write crash.txt",
        "messages": [
            {"role": "system", "content": "sys"},
            {"role": "user", "content": "write crash.txt"}
        ],
        "step": 0,
        "max_steps": 5,
        "tools": tools::tool_names(),
        "awaiting_approval_id": approval_id,
        "pending_tool": {"id": "call1", "tool": "fs_write", "arguments": args}
    });
    let expired = now() - 30;
    sqlx::query(
        "UPDATE jobs SET status = 'running', lease_owner = 'dead-worker', lease_expires_at = ?1, heartbeat_at = ?1, attempts = 1, max_attempts = 3, checkpoint_json = ?2 WHERE id = ?3",
    )
    .bind(expired)
    .bind(checkpoint.to_string())
    .bind(&job_id)
    .execute(&app.state.pool)
    .await
    .unwrap();
    let receipt_result = json!({"ok": true, "content": {"path": "crash.txt", "bytes_written": 15}, "summary": "Wrote 15 bytes"});
    sqlx::query(
        "INSERT INTO tool_receipts (id, session_id, job_id, approval_id, step_key, server_name, tool_name, arguments_json, arguments_hash, status, result_json, error, exit_code, started_at, finished_at) \
         VALUES (?1, ?2, ?3, ?4, '0:call1', 'mna', 'fs_write', ?5, ?6, 'succeeded', ?7, NULL, 0, ?8, ?8)",
    )
    .bind(uuid::Uuid::new_v4().to_string())
    .bind(&session_id)
    .bind(&job_id)
    .bind(&approval_id)
    .bind(args.to_string())
    .bind(&hash)
    .bind(receipt_result.to_string())
    .bind(now())
    .execute(&app.state.pool)
    .await
    .unwrap();

    let handle = worker::spawn_worker(app.state.clone());
    let done = app
        .wait_job_status(&job_id, &["succeeded"], Duration::from_secs(10))
        .await;
    handle.abort();
    assert_eq!(done["attempts"], 2);
    let result: Value = serde_json::from_str(done["result_json"].as_str().unwrap()).unwrap();
    assert_eq!(result["answer"], "resumed after crash");
    // The approved write must NOT run a second time: the pre-existing receipt is reused.
    assert_eq!(
        std::fs::read_to_string(app.dir.join("project/crash.txt")).unwrap(),
        "already-written"
    );
    let receipts: Value = app
        .get(&format!("/api/v1/receipts?job_id={job_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(receipts.as_array().unwrap().len(), 1);
    assert_eq!(app.mock.calls.lock().unwrap().len(), 1);
    let events: Value = app
        .get(&format!("/api/v1/jobs/{job_id}/events"))
        .await
        .json()
        .await
        .unwrap();
    let types: Vec<String> = events
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["type"].as_str().map(|s| s.to_string()))
        .collect();
    assert!(
        types.iter().any(|t| t == "job.recovered"),
        "missing job.recovered in {types:?}"
    );
}

#[tokio::test]
async fn streaming_chat_emits_deltas_and_persists_messages() {
    let script = vec![MockReply::Stream {
        chunks: vec!["Hello ".into(), "stream".into()],
        prompt_tokens: 7,
        completion_tokens: 2,
    }];
    let app = start_app(script, false).await;
    let session_id = app.create_session("stream").await;
    let response = tokio::time::timeout(
        Duration::from_secs(10),
        app.post(
            &format!("/api/v1/sessions/{session_id}/chat/stream"),
            json!({"message": "hi there", "effort": "off"}),
        ),
    )
    .await
    .unwrap();
    assert_eq!(response.status(), 200);
    let text = tokio::time::timeout(Duration::from_secs(10), response.text())
        .await
        .unwrap()
        .unwrap();
    assert!(
        text.contains("event: delta"),
        "missing delta events: {text}"
    );
    assert!(
        text.contains("\"delta\":\"Hello \""),
        "missing first delta: {text}"
    );
    assert!(
        text.contains("\"delta\":\"stream\""),
        "missing second delta: {text}"
    );
    assert!(text.contains("event: done"), "missing done event: {text}");
    assert!(
        text.contains("\"message\":\"Hello stream\""),
        "missing final message: {text}"
    );

    {
        let calls = app.mock.calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0]["stream"], true);
        assert_eq!(calls[0]["chat_template_kwargs"]["enable_thinking"], false);
    }

    let events: Value = app
        .get(&format!("/api/v1/sessions/{session_id}/events"))
        .await
        .json()
        .await
        .unwrap();
    let list = events.as_array().unwrap();
    let assistant = list
        .iter()
        .find(|e| e["type"] == "message.assistant")
        .expect("assistant message persisted");
    assert_eq!(assistant["payload"]["content"], "Hello stream");
    let completed = list
        .iter()
        .find(|e| e["type"] == "turn.completed")
        .expect("turn.completed persisted");
    assert_eq!(completed["payload"]["prompt_tokens"], 7);
    assert_eq!(completed["payload"]["completion_tokens"], 2);
}

#[tokio::test]
async fn non_stream_chat_contract_and_runtime_status() {
    let script = vec![MockReply::Chat {
        content: "MNA-RUST-CORE-OK".into(),
    }];
    let app = start_app(script, false).await;
    let session_id = app.create_session("chat").await;
    let response = app
        .post(
            &format!("/api/v1/sessions/{session_id}/chat"),
            json!({"message": "ping", "effort": "off"}),
        )
        .await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["session_id"], session_id);
    assert_eq!(body["message"], "MNA-RUST-CORE-OK");
    assert_eq!(body["model"], "mock-model");
    assert_eq!(body["prompt_tokens"], 10);
    assert_eq!(body["completion_tokens"], 5);
    {
        let calls = app.mock.calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0]["stream"], false);
        assert_eq!(calls[0]["chat_template_kwargs"]["enable_thinking"], false);
    }
    let events: Value = app
        .get(&format!("/api/v1/sessions/{session_id}/events"))
        .await
        .json()
        .await
        .unwrap();
    let types: Vec<String> = events
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["type"].as_str().map(|s| s.to_string()))
        .collect();
    for expected in [
        "session.created",
        "message.user",
        "message.assistant",
        "turn.completed",
    ] {
        assert!(
            types.iter().any(|t| t == expected),
            "missing {expected} in {types:?}"
        );
    }
    let status: Value = app
        .get("/api/v1/runtime/status")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(status["reachable"], true);
    assert_eq!(status["health_http_status"], 200);
    assert_eq!(status["configured_model"], "mock-model");
    assert!(
        status["models"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m == "mock-model")
    );
}

fn run_git(dir: &std::path::Path, args: &[&str]) {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git must be installed to run the git tool integration test");
    assert!(
        output.status.success(),
        "git {:?} failed: {}{}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[tokio::test]
async fn git_read_tools_report_status_diff_and_log_inside_project_root() {
    let app = start_app(vec![], false).await;
    let project = app.dir.join("project");
    run_git(&project, &["init", "-q"]);
    run_git(&project, &["config", "user.email", "test@example.invalid"]);
    run_git(&project, &["config", "user.name", "MNA Test"]);
    run_git(&project, &["config", "commit.gpgsign", "false"]);
    run_git(&project, &["add", "sample.txt"]);
    run_git(&project, &["commit", "-q", "-m", "initial commit"]);
    std::fs::write(project.join("sample.txt"), "hello world\nchanged line\n").unwrap();

    let session_id = app.create_session("git tools").await;

    let status = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "git_status", "arguments": {}, "session_id": session_id}),
        )
        .await;
    assert_eq!(status.status(), 200);
    let status: Value = status.json().await.unwrap();
    assert_eq!(status["ok"], true);
    let status_out = status["outcome"]["content"]["stdout"].as_str().unwrap();
    assert!(
        status_out.contains("sample.txt"),
        "git status stdout: {status_out}"
    );
    assert!(
        status_out.contains(" M sample.txt") || status_out.contains("M sample.txt"),
        "git status stdout: {status_out}"
    );

    let diff = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "git_diff", "arguments": {"path": "sample.txt"}, "session_id": session_id}),
        )
        .await;
    assert_eq!(diff.status(), 200);
    let diff: Value = diff.json().await.unwrap();
    assert_eq!(diff["ok"], true);
    let diff_out = diff["outcome"]["content"]["stdout"].as_str().unwrap();
    assert!(diff_out.contains("-second line"), "git diff: {diff_out}");
    assert!(diff_out.contains("+changed line"), "git diff: {diff_out}");

    let staged = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "git_diff", "arguments": {"staged": true}, "session_id": session_id}),
        )
        .await;
    assert_eq!(staged.status(), 200);
    let staged: Value = staged.json().await.unwrap();
    assert_eq!(staged["ok"], true);
    assert!(
        staged["outcome"]["content"]["stdout"]
            .as_str()
            .unwrap()
            .trim()
            .is_empty(),
        "staged diff should be empty"
    );

    let log = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "git_log", "arguments": {"limit": 5}, "session_id": session_id}),
        )
        .await;
    assert_eq!(log.status(), 200);
    let log: Value = log.json().await.unwrap();
    assert_eq!(log["ok"], true);
    let log_out = log["outcome"]["content"]["stdout"].as_str().unwrap();
    assert!(
        log_out.contains("initial commit"),
        "git log stdout: {log_out}"
    );

    // Path escapes are refused before git is spawned and leave a denied receipt.
    let escape = app
        .post(
            "/api/v1/tools/execute",
            json!({"tool": "git_diff", "arguments": {"path": "../escape.txt"}, "session_id": session_id}),
        )
        .await;
    assert_eq!(escape.status(), 403);
    let problem: Value = escape.json().await.unwrap();
    assert_eq!(problem["code"], "denied_by_policy");
    assert_eq!(problem["details"]["receipt"]["status"], "denied");

    let receipts: Value = app
        .get(&format!("/api/v1/receipts?session_id={session_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(receipts.as_array().unwrap().len(), 5);
}

fn append_gguf_string(buffer: &mut Vec<u8>, value: &str) {
    buffer.extend_from_slice(&(value.len() as u64).to_le_bytes());
    buffer.extend_from_slice(value.as_bytes());
}

fn write_test_gguf(path: &std::path::Path) {
    let mut bytes = b"GGUF".to_vec();
    bytes.extend_from_slice(&3_u32.to_le_bytes());
    bytes.extend_from_slice(&0_u64.to_le_bytes()); // tensor count
    bytes.extend_from_slice(&3_u64.to_le_bytes()); // metadata count

    append_gguf_string(&mut bytes, "general.architecture");
    bytes.extend_from_slice(&8_u32.to_le_bytes()); // string
    append_gguf_string(&mut bytes, "llama");

    append_gguf_string(&mut bytes, "llama.block_count");
    bytes.extend_from_slice(&4_u32.to_le_bytes()); // uint32
    bytes.extend_from_slice(&2_u32.to_le_bytes());

    append_gguf_string(&mut bytes, "llama.context_length");
    bytes.extend_from_slice(&4_u32.to_le_bytes()); // uint32
    bytes.extend_from_slice(&2048_u32.to_le_bytes());

    std::fs::write(path, bytes).unwrap();
}

#[tokio::test]
async fn given_local_gguf_when_scanned_updated_and_deleted_then_catalog_changes_but_bytes_remain() {
    let app = start_app(vec![], false).await;
    let model_root = app.dir.join("fixture-models");
    std::fs::create_dir_all(&model_root).unwrap();
    let model_path = model_root.join("tiny-test.gguf");
    write_test_gguf(&model_path);

    let scan = app
        .post(
            "/api/v1/models/scan",
            json!({"root": model_root.to_string_lossy()}),
        )
        .await;
    assert_eq!(scan.status(), 200);
    let scan: Value = scan.json().await.unwrap();
    assert_eq!(scan["discovered"], 1);
    let model = &scan["models"][0];
    assert_eq!(model["name"], "tiny-test");
    assert_eq!(model["metadata"]["architecture"], "llama");
    assert_eq!(model["metadata"]["block_count"], 2);
    let model_id = model["id"].as_str().unwrap();

    let estimate = app
        .post(
            "/api/v1/models/estimate",
            json!({"model_id": model_id, "context_size": 2048}),
        )
        .await;
    assert_eq!(estimate.status(), 200);
    let estimate: Value = estimate.json().await.unwrap();
    assert_eq!(estimate["metadata"]["layers"], 2);
    assert_eq!(estimate["settings"]["context_size"], 2048);

    let update = app
        .client
        .patch(app.url(&format!("/api/v1/models/{model_id}")))
        .bearer_auth(&app.token)
        .json(
            &json!({"display_name": "Tiny fixture", "context_length": 4096, "notes": "test model"}),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(update.status(), 200);
    let updated: Value = update.json().await.unwrap();
    assert_eq!(updated["display_name"], "Tiny fixture");
    assert_eq!(updated["context_length"], 4096);
    assert_eq!(updated["notes"], "test model");

    let deleted = app
        .client
        .delete(app.url(&format!("/api/v1/models/{model_id}")))
        .bearer_auth(&app.token)
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), 200);
    assert!(
        model_path.is_file(),
        "catalog deletion must not delete model bytes"
    );
    assert_eq!(
        app.get(&format!("/api/v1/models/{model_id}"))
            .await
            .status(),
        404
    );
}

#[tokio::test]
async fn given_valid_gguf_when_imported_directly_then_catalog_records_it_without_copying() {
    let app = start_app(vec![], false).await;
    let model_path = app.dir.join("direct-import.gguf");
    write_test_gguf(&model_path);
    let original_bytes = std::fs::read(&model_path).unwrap();

    let imported = app
        .post(
            "/api/v1/models/import",
            json!({"path": model_path.to_string_lossy(), "name": "Direct import fixture"}),
        )
        .await;
    assert_eq!(imported.status(), StatusCode::OK);
    let body: Value = imported.json().await.unwrap();
    assert_eq!(body["count"], 1);
    let model = &body["models"][0];
    assert_eq!(model["source"], "import");
    assert_eq!(model["display_name"], "Direct import fixture");
    let model_id = model["id"].as_str().unwrap();
    assert_eq!(std::fs::read(&model_path).unwrap(), original_bytes);

    let imported_again = app
        .post(
            "/api/v1/models/import",
            json!({"path": model_path.to_string_lossy()}),
        )
        .await;
    assert_eq!(imported_again.status(), StatusCode::OK);
    let body: Value = imported_again.json().await.unwrap();
    assert_eq!(body["models"][0]["id"], model_id);
    let catalog: Value = app.get("/api/v1/models").await.json().await.unwrap();
    assert_eq!(catalog.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn given_startup_when_presets_are_listed_then_builtins_are_seeded_once_and_immutable() {
    let app = start_app(vec![], false).await;
    let first = app.get("/api/v1/presets").await;
    assert_eq!(first.status(), 200);
    let first: Value = first.json().await.unwrap();
    let presets = first.as_array().unwrap();
    assert_eq!(presets.len(), 10);
    let builtin = presets
        .iter()
        .find(|preset| preset["id"] == "preset_builtin_chat_general")
        .unwrap();
    assert_eq!(builtin["builtin"], true);

    let second: Value = app.get("/api/v1/presets").await.json().await.unwrap();
    assert_eq!(second.as_array().unwrap().len(), 10);

    let create = app
        .post(
            "/api/v1/presets",
            json!({"name": "Local review", "kind": "chat", "payload": {"temperature": 0.15, "system_prompt": "Review the local change."}}),
        )
        .await;
    assert_eq!(create.status(), 201);
    let custom: Value = create.json().await.unwrap();
    let custom_id = custom["id"].as_str().unwrap();
    assert_eq!(custom["builtin"], false);

    let update = app
        .client
        .patch(app.url(&format!("/api/v1/presets/{custom_id}")))
        .bearer_auth(&app.token)
        .json(
            &json!({"payload": {"temperature": 0.1, "system_prompt": "Review and explain risks."}}),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(update.status(), 200);
    let updated: Value = update.json().await.unwrap();
    assert_eq!(updated["payload"]["temperature"], 0.1);

    let duplicate = app
        .post(
            "/api/v1/presets",
            json!({"name": "GENERAL", "kind": "chat", "payload": {"system_prompt": "duplicate"}}),
        )
        .await;
    assert_eq!(duplicate.status(), 409);
    let problem: Value = duplicate.json().await.unwrap();
    assert_eq!(problem["code"], "preset_exists");

    let builtin_id = builtin["id"].as_str().unwrap();
    let builtin_delete = app
        .client
        .delete(app.url(&format!("/api/v1/presets/{builtin_id}")))
        .bearer_auth(&app.token)
        .send()
        .await
        .unwrap();
    assert_eq!(builtin_delete.status(), 403);

    let custom_delete = app
        .client
        .delete(app.url(&format!("/api/v1/presets/{custom_id}")))
        .bearer_auth(&app.token)
        .send()
        .await
        .unwrap();
    assert_eq!(custom_delete.status(), 200);
}

#[tokio::test]
async fn given_text_when_ingested_and_queried_then_deduplicated_results_keep_provenance() {
    let app = start_app(vec![], false).await;
    let content =
        "Quartz lantern engines use a sealed ceramic rotor for stable low-noise operation.";
    let body = json!({"text": content, "title": "Rotor notes", "collection": "engineering"});

    let ingest = app.post("/api/v1/rag/documents", body.clone()).await;
    assert_eq!(ingest.status(), 201);
    let document: Value = ingest.json().await.unwrap();
    assert_eq!(document["title"], "Rotor notes");
    assert_eq!(document["collection"], "engineering");
    assert!(document["chunk_count"].as_i64().unwrap() > 0);
    let document_id = document["id"].as_str().unwrap();

    let duplicate = app.post("/api/v1/rag/documents", body).await;
    assert_eq!(duplicate.status(), 200);
    let duplicate: Value = duplicate.json().await.unwrap();
    assert_eq!(duplicate["id"], document_id);

    let query = app
        .post(
            "/api/v1/rag/query",
            json!({"query": "quartz ceramic rotor", "collection": "engineering", "limit": 5}),
        )
        .await;
    assert_eq!(query.status(), 200);
    let query: Value = query.json().await.unwrap();
    assert!(query["count"].as_i64().unwrap() > 0);
    let hit = &query["hits"][0];
    assert_eq!(hit["document_id"], document_id);
    assert_eq!(hit["title"], "Rotor notes");
    assert_eq!(hit["collection"], "engineering");
    assert_eq!(hit["chunk_index"], 0);
    assert!(hit["content"].as_str().unwrap().contains("ceramic rotor"));

    let outside_path = app.dir.join("outside-project.txt");
    std::fs::write(&outside_path, "private text outside the workspace").unwrap();
    let outside = app
        .post(
            "/api/v1/rag/documents",
            json!({"path": outside_path.to_string_lossy()}),
        )
        .await;
    assert_eq!(outside.status(), 403);
    let problem: Value = outside.json().await.unwrap();
    assert_eq!(problem["code"], "rag_path_forbidden");

    let invalid = app
        .post(
            "/api/v1/rag/documents",
            json!({"text": content, "path": app.dir.join("project/sample.txt").to_string_lossy()}),
        )
        .await;
    assert_eq!(invalid.status(), 400);

    let delete = app
        .client
        .delete(app.url(&format!("/api/v1/rag/documents/{document_id}")))
        .bearer_auth(&app.token)
        .send()
        .await
        .unwrap();
    assert_eq!(delete.status(), 200);
    let after_delete: Value = app
        .post(
            "/api/v1/rag/query",
            json!({"query": "quartz ceramic rotor", "collection": "engineering"}),
        )
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(after_delete["count"], 0);
}

fn zip_push_u16(buffer: &mut Vec<u8>, value: u16) {
    buffer.extend_from_slice(&value.to_le_bytes());
}

fn zip_push_u32(buffer: &mut Vec<u8>, value: u32) {
    buffer.extend_from_slice(&value.to_le_bytes());
}

fn zip_crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (0_u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

fn stored_docx_fixture() -> Vec<u8> {
    let name = b"word/document.xml";
    let document = b"<?xml version=\"1.0\"?><w:document><w:body><w:p><w:r><w:t>M6 DOCX ceramic stator</w:t></w:r></w:p></w:body></w:document>";
    let checksum = zip_crc32(document);
    let file_size = document.len() as u32;
    let mut archive = Vec::new();

    zip_push_u32(&mut archive, 0x0403_4b50);
    zip_push_u16(&mut archive, 20);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0x0021);
    zip_push_u32(&mut archive, checksum);
    zip_push_u32(&mut archive, file_size);
    zip_push_u32(&mut archive, file_size);
    zip_push_u16(&mut archive, name.len() as u16);
    zip_push_u16(&mut archive, 0);
    archive.extend_from_slice(name);
    archive.extend_from_slice(document);

    let central_offset = archive.len() as u32;
    zip_push_u32(&mut archive, 0x0201_4b50);
    zip_push_u16(&mut archive, 20);
    zip_push_u16(&mut archive, 20);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0x0021);
    zip_push_u32(&mut archive, checksum);
    zip_push_u32(&mut archive, file_size);
    zip_push_u32(&mut archive, file_size);
    zip_push_u16(&mut archive, name.len() as u16);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0);
    zip_push_u32(&mut archive, 0);
    zip_push_u32(&mut archive, 0);
    archive.extend_from_slice(name);
    let central_size = archive.len() as u32 - central_offset;

    zip_push_u32(&mut archive, 0x0605_4b50);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 0);
    zip_push_u16(&mut archive, 1);
    zip_push_u16(&mut archive, 1);
    zip_push_u32(&mut archive, central_size);
    zip_push_u32(&mut archive, central_offset);
    zip_push_u16(&mut archive, 0);
    archive
}

#[tokio::test]
async fn given_project_local_pdf_when_ingested_then_rag_query_returns_extracted_text_provenance() {
    let app = start_app(vec![], false).await;
    let pdf_path = app.dir.join("project/rotor-notes.pdf");
    let pdf = b"%PDF-1.4\n1 0 obj\n<< /Length 46 >>\nstream\nBT (M6 PDF specimen copper rotor) Tj ET\nendstream\nendobj\n%%EOF";
    std::fs::write(&pdf_path, pdf).unwrap();

    let ingest = app
        .post(
            "/api/v1/rag/documents",
            json!({"path": pdf_path.to_string_lossy(), "collection": "pdf-fixture"}),
        )
        .await;
    assert_eq!(ingest.status(), StatusCode::CREATED);
    let document: Value = ingest.json().await.unwrap();
    assert_eq!(document["title"], "rotor-notes.pdf");
    assert_eq!(document["mime"], "application/pdf");
    let document_id = document["id"].as_str().unwrap();

    let query = app
        .post(
            "/api/v1/rag/query",
            json!({"query": "copper rotor", "collection": "pdf-fixture"}),
        )
        .await;
    assert_eq!(query.status(), StatusCode::OK);
    let query: Value = query.json().await.unwrap();
    let hit = &query["hits"][0];
    assert_eq!(hit["document_id"], document_id);
    assert_eq!(hit["title"], "rotor-notes.pdf");
    assert!(hit["content"].as_str().unwrap().contains("copper rotor"));
    assert_eq!(
        PathBuf::from(hit["source_path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        pdf_path.canonicalize().unwrap()
    );
}

#[tokio::test]
async fn given_project_local_docx_when_ingested_then_rag_query_returns_xml_text_provenance() {
    let app = start_app(vec![], false).await;
    let docx_path = app.dir.join("project/specification.docx");
    std::fs::write(&docx_path, stored_docx_fixture()).unwrap();

    let ingest = app
        .post(
            "/api/v1/rag/documents",
            json!({"path": docx_path.to_string_lossy(), "collection": "docx-fixture"}),
        )
        .await;
    assert_eq!(ingest.status(), StatusCode::CREATED);
    let document: Value = ingest.json().await.unwrap();
    assert_eq!(document["title"], "specification.docx");
    assert_eq!(
        document["mime"],
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
    );
    let document_id = document["id"].as_str().unwrap();

    let query = app
        .post(
            "/api/v1/rag/query",
            json!({"query": "ceramic stator", "collection": "docx-fixture"}),
        )
        .await;
    assert_eq!(query.status(), StatusCode::OK);
    let query: Value = query.json().await.unwrap();
    let hit = &query["hits"][0];
    assert_eq!(hit["document_id"], document_id);
    assert_eq!(hit["title"], "specification.docx");
    assert!(hit["content"].as_str().unwrap().contains("ceramic stator"));
    assert_eq!(
        PathBuf::from(hit["source_path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        docx_path.canonicalize().unwrap()
    );
}

#[tokio::test]
async fn given_project_local_html_and_markdown_when_ingested_then_queries_preserve_text_sources() {
    let app = start_app(vec![], false).await;
    let html_path = app.dir.join("project/caliper-notes.html");
    let markdown_path = app.dir.join("project/impeller-notes.md");
    std::fs::write(
        &html_path,
        "<html><body><p>M6 titanium prism caliper specimen.</p></body></html>",
    )
    .unwrap();
    std::fs::write(
        &markdown_path,
        "# Impeller notes\n\nM6 graphite impeller specimen.",
    )
    .unwrap();

    for path in [&html_path, &markdown_path] {
        let ingest = app
            .post(
                "/api/v1/rag/documents",
                json!({"path": path.to_string_lossy(), "collection": "text-formats"}),
            )
            .await;
        assert_eq!(ingest.status(), StatusCode::CREATED);
    }

    for (query_text, expected_fragment, expected_path) in [
        ("titanium prism", "titanium prism", &html_path),
        ("graphite impeller", "graphite impeller", &markdown_path),
    ] {
        let response = app
            .post(
                "/api/v1/rag/query",
                json!({"query": query_text, "collection": "text-formats"}),
            )
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        let result: Value = response.json().await.unwrap();
        let hit = &result["hits"][0];
        assert!(hit["content"].as_str().unwrap().contains(expected_fragment));
        assert_eq!(
            PathBuf::from(hit["source_path"].as_str().unwrap())
                .canonicalize()
                .unwrap(),
            expected_path.canonicalize().unwrap()
        );
    }
}

#[tokio::test]
async fn given_chat_preset_and_rag_context_when_turn_runs_then_runtime_receives_context_and_sources_return()
 {
    let app = start_app(
        vec![MockReply::Chat {
            content: "The supplied material is ceramic.".into(),
        }],
        false,
    )
    .await;
    let session_id = app.create_session("preset and retrieval").await;
    let preset = app
        .post(
            "/api/v1/presets",
            json!({
                "name": "Evidence answer",
                "kind": "chat",
                "payload": {
                    "system_prompt": "Follow the evidence answer instructions.",
                    "temperature": 0.1,
                    "max_tokens": 128,
                    "effort": "low"
                }
            }),
        )
        .await;
    assert_eq!(preset.status(), StatusCode::CREATED);
    let preset: Value = preset.json().await.unwrap();
    let preset_id = preset["id"].as_str().unwrap();

    let ingested = app
        .post(
            "/api/v1/rag/documents",
            json!({
                "text": "The rotor in the demonstration model is made from ceramic.",
                "title": "Rotor material sheet",
                "collection": "chat-evidence"
            }),
        )
        .await;
    assert_eq!(ingested.status(), StatusCode::CREATED);
    let document: Value = ingested.json().await.unwrap();

    let response = app
        .post(
            &format!("/api/v1/sessions/{session_id}/chat"),
            json!({
                "message": "What is the rotor made from?",
                "preset_id": preset_id,
                "use_rag": true,
                "rag_collection": "chat-evidence",
                "rag_limit": 3
            }),
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let reply: Value = response.json().await.unwrap();
    assert_eq!(reply["message"], "The supplied material is ceramic.");
    assert_eq!(reply["sources"][0]["document_id"], document["id"]);
    assert_eq!(reply["sources"][0]["title"], "Rotor material sheet");

    let calls = app.mock.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["temperature"], 0.1);
    assert_eq!(calls[0]["max_tokens"], 128);
    let system = calls[0]["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|message| message["role"] == "system")
        .unwrap()["content"]
        .as_str()
        .unwrap();
    assert!(system.contains("Follow the evidence answer instructions."));
    assert!(system.contains("Rotor material sheet"));
    assert!(system.contains("ceramic"));
}

#[tokio::test]
async fn given_rag_enabled_stream_when_chat_starts_then_sources_precede_deltas() {
    let app = start_app(
        vec![MockReply::Stream {
            chunks: vec!["The rotor ".into(), "is ceramic.".into()],
            prompt_tokens: 12,
            completion_tokens: 3,
        }],
        false,
    )
    .await;
    let session_id = app.create_session("stream with sources").await;
    let ingest = app
        .post(
            "/api/v1/rag/documents",
            json!({
                "text": "The verified rotor material is ceramic composite.",
                "title": "Verified rotor record",
                "collection": "stream-evidence"
            }),
        )
        .await;
    assert_eq!(ingest.status(), StatusCode::CREATED);

    let response = app
        .post(
            &format!("/api/v1/sessions/{session_id}/chat/stream"),
            json!({
                "message": "What is the rotor material?",
                "use_rag": true,
                "rag_collection": "stream-evidence"
            }),
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let stream = read_sse_until(response, "[DONE]", Duration::from_secs(5)).await;
    let sources_index = stream
        .find("event: sources")
        .expect("stream should send provenance first");
    let delta_index = stream
        .find("event: delta")
        .expect("stream should include model deltas");
    assert!(
        sources_index < delta_index,
        "source event must precede deltas: {stream}"
    );
    assert!(stream.contains("Verified rotor record"));
}

#[tokio::test]
async fn given_missing_or_empty_expected_sha256_when_creating_download_then_rejected() {
    let app = start_app(vec![], false).await;
    let target_dir = app.dir.join("unverified-models");
    let payloads = [
        json!({
            "url": "https://example.com/model.gguf",
            "filename": "unverified.gguf",
            "target_dir": target_dir.to_string_lossy(),
        }),
        json!({
            "url": "https://example.com/model.gguf",
            "filename": "unverified.gguf",
            "expected_sha256": "   ",
            "target_dir": target_dir.to_string_lossy(),
        }),
    ];
    for payload in payloads {
        let response = app.post("/api/v1/downloads", payload).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body: Value = response.json().await.unwrap();
        assert_eq!(body["code"], "validation_error", "{body}");
        assert_eq!(body["field_errors"]["expected_sha256"], "invalid", "{body}");
    }
    let downloads: Value = app.get("/api/v1/downloads").await.json().await.unwrap();
    assert!(
        downloads.as_array().unwrap().is_empty(),
        "rejected downloads must not be persisted: {downloads}"
    );
    assert!(!target_dir.exists());
}

#[tokio::test]
async fn given_valid_hash_when_model_download_finishes_then_file_is_promoted_and_cataloged() {
    let app = start_app(vec![], false).await;
    let source = app.dir.join("download-source.gguf");
    write_test_gguf(&source);
    let bytes = std::fs::read(&source).unwrap();
    let checksum = hex::encode(Sha256::digest(&bytes));
    let (url, _mock, server) = start_download_mock(bytes.clone(), Duration::ZERO).await;
    let target_dir = app.dir.join("downloaded-models");

    let created = app
        .post(
            "/api/v1/downloads",
            json!({
                "url": url,
                "filename": "verified-model.gguf",
                "expected_sha256": checksum,
                "size_bytes": bytes.len() as i64,
                "target_dir": target_dir.to_string_lossy(),
            }),
        )
        .await;
    assert_eq!(created.status(), StatusCode::OK);
    let queued: Value = created.json().await.unwrap();
    let download_id = queued["id"].as_str().unwrap();
    assert_eq!(queued["status"], "queued");

    let completed = app
        .wait_download_status(
            download_id,
            &["completed", "failed"],
            Duration::from_secs(10),
        )
        .await;
    assert_eq!(completed["status"], "completed", "{completed}");
    assert_eq!(completed["downloaded_bytes"], bytes.len() as i64);
    let dest_path = PathBuf::from(completed["dest_path"].as_str().unwrap());
    assert_eq!(std::fs::read(&dest_path).unwrap(), bytes);
    assert!(!PathBuf::from(format!("{}.part", dest_path.display())).exists());

    let expected_path = dest_path.canonicalize().unwrap();
    let registration_deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let (models, registered) = loop {
        let models: Value = app.get("/api/v1/models").await.json().await.unwrap();
        let registered = models
            .as_array()
            .unwrap()
            .iter()
            .find(|model| {
                model["path"]
                    .as_str()
                    .and_then(|path| PathBuf::from(path).canonicalize().ok())
                    .as_ref()
                    == Some(&expected_path)
            })
            .cloned();
        if let Some(registered) = registered {
            break (models, registered);
        }
        assert!(
            tokio::time::Instant::now() < registration_deadline,
            "verified download should be registered in the catalog: {models}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    assert_eq!(models.as_array().unwrap().len(), 1);
    assert_eq!(registered["source"], "download");
    server.abort();
}

#[tokio::test]
async fn given_disconnected_stdio_server_when_connected_then_mcp_call_uses_approval_and_receipt() {
    let app = start_app(vec![], false).await;
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixture = manifest.join("tests/fixtures/mcp_stdio_echo.py");
    let project_root = app.state.config.project_root.to_string_lossy().to_string();
    let local_python = manifest
        .parent()
        .and_then(std::path::Path::parent)
        .map(|root| {
            if cfg!(windows) {
                root.join(".venv/Scripts/python.exe")
            } else {
                root.join(".venv/bin/python")
            }
        })
        .filter(|path| path.is_file())
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| {
            if cfg!(windows) {
                "python".to_string()
            } else {
                "python3".to_string()
            }
        });

    let created = app
        .post(
            "/api/v1/mcp/servers",
            json!({
                "name": "echo-fixture",
                "transport": "stdio",
                "command": local_python,
                "args": [fixture.to_string_lossy()],
                "env": {},
                "cwd": project_root,
            }),
        )
        .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let server: Value = created.json().await.unwrap();
    assert_eq!(server["connected"], false);

    let connected = app
        .post("/api/v1/mcp/servers/echo-fixture/connect", json!({}))
        .await;
    assert_eq!(connected.status(), StatusCode::OK);
    let connected: Value = connected.json().await.unwrap();
    assert_eq!(connected["connected"], true);
    assert_eq!(connected["tools"][0]["name"], "echo");

    let tools: Value = app.get("/api/v1/mcp/tools").await.json().await.unwrap();
    assert!(
        tools["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tool| { tool["server"] == "echo-fixture" && tool["name"] == "echo" })
    );

    let session_id = app.create_session("MCP approval test").await;
    let call_body = json!({
        "server": "echo-fixture",
        "tool": "echo",
        "arguments": {"text": "approval-bound"},
        "session_id": session_id.clone(),
    });
    let pending = app.post("/api/v1/mcp/tools/call", call_body.clone()).await;
    assert_eq!(pending.status(), StatusCode::CONFLICT);
    let problem: Value = pending.json().await.unwrap();
    assert_eq!(problem["code"], "approval_required");
    let approval = &problem["details"]["approval"];
    assert_eq!(approval["tool_name"], "mcp_call");
    let approval_id = approval["id"].as_str().unwrap();
    let arguments_hash = approval["arguments_hash"].as_str().unwrap();

    let receipts: Value = app
        .get(&format!("/api/v1/receipts?session_id={session_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert!(receipts.as_array().unwrap().is_empty());

    let decision = app
        .post(
            &format!("/api/v1/approvals/{approval_id}/decision"),
            json!({"decision": "approved", "arguments_hash": arguments_hash}),
        )
        .await;
    assert_eq!(decision.status(), StatusCode::OK);

    let mut approved_call = call_body;
    approved_call["approval_id"] = json!(approval_id);
    let executed = app
        .post("/api/v1/mcp/tools/call", approved_call.clone())
        .await;
    assert_eq!(executed.status(), StatusCode::OK);
    let executed: Value = executed.json().await.unwrap();
    assert_eq!(
        executed["outcome"]["content"]["content"][0]["text"],
        "echo:approval-bound"
    );
    assert_eq!(executed["receipt"]["tool_name"], "mcp_call");
    assert!(
        executed["receipt"]["arguments_json"]
            .as_str()
            .unwrap()
            .contains("echo-fixture")
    );

    let replay = app.post("/api/v1/mcp/tools/call", approved_call).await;
    assert_eq!(replay.status(), StatusCode::CONFLICT);
    let replay: Value = replay.json().await.unwrap();
    assert_eq!(replay["code"], "approval_already_used");

    let disconnected = app
        .post("/api/v1/mcp/servers/echo-fixture/disconnect", json!({}))
        .await;
    assert_eq!(disconnected.status(), StatusCode::OK);
    let disconnected: Value = disconnected.json().await.unwrap();
    assert_eq!(disconnected["connected"], false);
}

#[tokio::test]
async fn given_wrong_download_checksum_then_partial_file_is_removed_and_never_cataloged() {
    let app = start_app(vec![], false).await;
    let source = app.dir.join("bad-checksum-source.gguf");
    write_test_gguf(&source);
    let bytes = std::fs::read(&source).unwrap();
    let (url, _mock, server) = start_download_mock(bytes, Duration::ZERO).await;
    let target_dir = app.dir.join("bad-checksum-models");

    let created = app
        .post(
            "/api/v1/downloads",
            json!({
                "url": url,
                "filename": "must-not-promote.gguf",
                "expected_sha256": "0".repeat(64),
                "target_dir": target_dir.to_string_lossy(),
            }),
        )
        .await;
    assert_eq!(created.status(), StatusCode::OK);
    let queued: Value = created.json().await.unwrap();
    let download_id = queued["id"].as_str().unwrap();
    let failed = app
        .wait_download_status(
            download_id,
            &["failed", "completed"],
            Duration::from_secs(10),
        )
        .await;
    assert_eq!(failed["status"], "failed", "{failed}");
    assert!(
        failed["error"]
            .as_str()
            .unwrap()
            .contains("checksum mismatch")
    );

    let dest_path = PathBuf::from(failed["dest_path"].as_str().unwrap());
    assert!(!dest_path.exists());
    assert!(!PathBuf::from(format!("{}.part", dest_path.display())).exists());
    let models: Value = app.get("/api/v1/models").await.json().await.unwrap();
    assert!(models.as_array().unwrap().is_empty());
    server.abort();
}

#[tokio::test]
async fn given_paused_partial_download_when_resumed_then_range_bytes_complete_the_same_file() {
    let app = start_app(vec![], false).await;
    let source = app.dir.join("resume-source.gguf");
    write_test_gguf(&source);
    let mut bytes = std::fs::read(&source).unwrap();
    bytes.resize(512 * 1024, 0x5A);
    let checksum = hex::encode(Sha256::digest(&bytes));
    let (url, mock, server) = start_download_mock(bytes.clone(), Duration::from_millis(25)).await;
    let target_dir = app.dir.join("resumed-models");

    let created = app
        .post(
            "/api/v1/downloads",
            json!({
                "url": url,
                "filename": "resumed-model.gguf",
                "expected_sha256": checksum,
                "size_bytes": bytes.len() as i64,
                "target_dir": target_dir.to_string_lossy(),
            }),
        )
        .await;
    assert_eq!(created.status(), StatusCode::OK);
    let queued: Value = created.json().await.unwrap();
    let download_id = queued["id"].as_str().unwrap();
    let dest_path = PathBuf::from(queued["dest_path"].as_str().unwrap());
    let part_path = PathBuf::from(format!("{}.part", dest_path.display()));

    let partial_size = wait_for_nonempty_file(&part_path, Duration::from_secs(5)).await;

    let pause = app
        .post(&format!("/api/v1/downloads/{download_id}/pause"), json!({}))
        .await;
    assert_eq!(pause.status(), StatusCode::OK);
    let paused = app
        .wait_download_status(download_id, &["paused"], Duration::from_secs(5))
        .await;
    assert!(
        paused["downloaded_bytes"].as_i64().unwrap() >= partial_size as i64,
        "paused record must include bytes already written"
    );
    assert!(paused["downloaded_bytes"].as_i64().unwrap() < bytes.len() as i64);

    let resumed = app
        .post(
            &format!("/api/v1/downloads/{download_id}/resume"),
            json!({}),
        )
        .await;
    assert_eq!(resumed.status(), StatusCode::OK);
    let completed = app
        .wait_download_status(
            download_id,
            &["completed", "failed"],
            Duration::from_secs(10),
        )
        .await;
    assert_eq!(completed["status"], "completed", "{completed}");
    assert_eq!(std::fs::read(&dest_path).unwrap(), bytes);
    assert!(
        mock.range_starts
            .lock()
            .unwrap()
            .iter()
            .any(|start| *start > 0)
    );
    server.abort();
}

#[tokio::test]
async fn given_control_token_in_x_api_key_when_chat_completions_is_called_then_openai_shape_is_returned()
 {
    let app = start_app(
        vec![MockReply::Chat {
            content: "compat response".into(),
        }],
        false,
    )
    .await;
    let request_body = json!({
        "model": "mock-model",
        "messages": [{"role": "user", "content": "Say hello."}],
        "temperature": 0.2,
    });

    let unauthorized = app
        .client
        .post(app.url("/v1/chat/completions"))
        .json(&request_body)
        .send()
        .await
        .unwrap();
    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

    let response = app
        .client
        .post(app.url("/v1/chat/completions"))
        .header("x-api-key", &app.token)
        .json(&request_body)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let completion: Value = response.json().await.unwrap();
    assert_eq!(completion["object"], "chat.completion");
    assert_eq!(completion["model"], "mock-model");
    assert_eq!(completion["choices"][0]["message"]["role"], "assistant");
    assert_eq!(
        completion["choices"][0]["message"]["content"],
        "compat response"
    );

    let models = app
        .client
        .get(app.url("/v1/models"))
        .header("x-api-key", &app.token)
        .send()
        .await
        .unwrap();
    assert_eq!(models.status(), StatusCode::OK);
    let models: Value = models.json().await.unwrap();
    assert_eq!(models["object"], "list");
    assert!(
        models["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|model| { model["id"] == "mock-model" && model["object"] == "model" })
    );
}

#[tokio::test]
async fn given_text_inputs_when_embeddings_are_requested_then_openai_embedding_shape_is_returned() {
    let app = start_app(vec![], false).await;
    let response = app
        .client
        .post(app.url("/v1/embeddings"))
        .header("x-api-key", &app.token)
        .json(&json!({"model": "mock-model", "input": ["local model", "agent runtime"]}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["object"], "list");
    assert_eq!(body["model"], "mock-model");
    assert_eq!(body["data"].as_array().unwrap().len(), 2);
    assert_eq!(body["data"][0]["object"], "embedding");
    assert_eq!(body["data"][0]["index"], 0);
    assert_eq!(body["data"][0]["embedding"], json!([0.125, 0.25, 0.5]));
    assert_eq!(body["data"][1]["index"], 1);
    assert_eq!(body["usage"]["prompt_tokens"], 3);
}

#[tokio::test]
async fn given_live_mock_model_list_when_capabilities_are_read_then_probe_is_cached() {
    let app = start_app(vec![], false).await;
    let first: Value = app
        .get("/api/v1/runtime/capabilities")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(first["runtime_kind"], "llama.cpp");
    assert_eq!(first["reachable"], true);
    assert!(
        first["models"]
            .as_array()
            .unwrap()
            .iter()
            .any(|model| model == "mock-model")
    );
    let probed_at = first["probed_at"].as_i64().unwrap();

    let second: Value = app
        .get("/api/v1/runtime/capabilities")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(second["probed_at"], probed_at);
    assert_eq!(second["cached"], true);
}

#[tokio::test]
async fn given_openai_chat_stream_when_requested_then_sse_chunks_and_done_are_returned() {
    let app = start_app(
        vec![MockReply::Stream {
            chunks: vec!["compat ".into(), "stream".into()],
            prompt_tokens: 11,
            completion_tokens: 2,
        }],
        false,
    )
    .await;
    let response = app
        .client
        .post(app.url("/v1/chat/completions"))
        .header("x-api-key", &app.token)
        .json(&json!({
            "model": "mock-model",
            "messages": [{"role": "user", "content": "stream test"}],
            "stream": true,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = read_sse_until(response, "[DONE]", Duration::from_secs(10)).await;
    assert!(body.contains("chat.completion.chunk"), "{body}");
    assert!(body.contains("compat "), "{body}");
    assert!(body.contains("stream"), "{body}");
    assert!(body.contains("\"finish_reason\":\"stop\""), "{body}");
    assert!(body.contains("[DONE]"), "{body}");
}

#[tokio::test]
async fn given_text_anthropic_and_responses_requests_when_called_then_minimal_shapes_are_returned()
{
    let app = start_app(
        vec![
            MockReply::Chat {
                content: "completion text".into(),
            },
            MockReply::Chat {
                content: "anthropic text".into(),
            },
            MockReply::Chat {
                content: "responses text".into(),
            },
        ],
        false,
    )
    .await;

    let completion = app
        .client
        .post(app.url("/v1/completions"))
        .header("x-api-key", &app.token)
        .json(&json!({"model": "mock-model", "prompt": "Write a short answer.", "max_tokens": 24}))
        .send()
        .await
        .unwrap();
    assert_eq!(completion.status(), StatusCode::OK);
    let completion: Value = completion.json().await.unwrap();
    assert_eq!(completion["object"], "text_completion");
    assert_eq!(completion["choices"][0]["text"], "completion text");

    let message = app
        .client
        .post(app.url("/v1/messages"))
        .header("x-api-key", &app.token)
        .header("anthropic-version", "2023-06-01")
        .json(&json!({"model": "mock-model", "max_tokens": 32, "messages": [{"role": "user", "content": "Explain the local API."}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(message.status(), StatusCode::OK);
    let message: Value = message.json().await.unwrap();
    assert_eq!(message["type"], "message");
    assert_eq!(message["role"], "assistant");
    assert_eq!(message["content"][0]["text"], "anthropic text");

    let response = app
        .client
        .post(app.url("/v1/responses"))
        .header("x-api-key", &app.token)
        .json(&json!({"model": "mock-model", "input": "Summarize the local API."}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let response: Value = response.json().await.unwrap();
    assert_eq!(response["object"], "response");
    assert_eq!(response["status"], "completed");
    assert_eq!(response["output_text"], "responses text");
}

#[tokio::test]
async fn given_wrong_partial_content_range_then_download_is_rejected_without_promotion() {
    let app = start_app(vec![], false).await;
    let source = app.dir.join("wrong-range-source.gguf");
    write_test_gguf(&source);
    let mut bytes = std::fs::read(&source).unwrap();
    bytes.resize(512 * 1024, 0x51);
    let checksum = hex::encode(Sha256::digest(&bytes));
    let (url, mock, server) =
        start_download_mock_with_range_behavior(bytes, Duration::from_millis(10), true, false)
            .await;
    let target_dir = app.dir.join("wrong-range-models");
    let (download_id, dest_path) =
        create_and_pause_download(&app, &url, &checksum, &target_dir, "wrong-range.gguf").await;

    let resumed = app
        .post(
            &format!("/api/v1/downloads/{download_id}/resume"),
            json!({}),
        )
        .await;
    assert_eq!(resumed.status(), StatusCode::OK);
    let failed = app
        .wait_download_status(
            &download_id,
            &["failed", "completed"],
            Duration::from_secs(10),
        )
        .await;
    assert_eq!(failed["status"], "failed", "{failed}");
    assert!(failed["error"].as_str().unwrap().contains("Content-Range"));
    assert!(!dest_path.exists());
    assert!(!PathBuf::from(format!("{}.part", dest_path.display())).exists());
    assert!(
        mock.range_starts
            .lock()
            .unwrap()
            .iter()
            .any(|start| *start > 0)
    );
    server.abort();
}

#[tokio::test]
async fn given_inconsistent_416_total_then_partial_download_is_not_promoted() {
    let app = start_app(vec![], false).await;
    let source = app.dir.join("wrong-total-source.gguf");
    write_test_gguf(&source);
    let mut bytes = std::fs::read(&source).unwrap();
    bytes.resize(512 * 1024, 0x52);
    let checksum = hex::encode(Sha256::digest(&bytes));
    let (url, mock, server) =
        start_download_mock_with_range_behavior(bytes, Duration::from_millis(10), false, true)
            .await;
    let target_dir = app.dir.join("wrong-total-models");
    let (download_id, dest_path) =
        create_and_pause_download(&app, &url, &checksum, &target_dir, "wrong-total.gguf").await;

    let resumed = app
        .post(
            &format!("/api/v1/downloads/{download_id}/resume"),
            json!({}),
        )
        .await;
    assert_eq!(resumed.status(), StatusCode::OK);
    let failed = app
        .wait_download_status(
            &download_id,
            &["failed", "completed"],
            Duration::from_secs(10),
        )
        .await;
    assert_eq!(failed["status"], "failed", "{failed}");
    assert!(failed["error"].as_str().unwrap().contains("Content-Range"));
    assert!(!dest_path.exists());
    assert!(!PathBuf::from(format!("{}.part", dest_path.display())).exists());
    assert!(
        mock.range_starts
            .lock()
            .unwrap()
            .iter()
            .any(|start| *start > 0)
    );
    server.abort();
}
