#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    io::{Read, Write},
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::Mutex,
    time::Duration,
};
use tauri::{Manager, RunEvent};

struct CoreProcess(Mutex<Option<Child>>);

fn project_root() -> Result<PathBuf, String> {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|error| format!("Cannot resolve MNA Studio root: {error}"))
}

fn data_dir(root: &std::path::Path) -> PathBuf {
    std::env::var_os("MNA_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("data"))
}

/// Returns the per-install Rust Core control token from `<data_dir>/control.token`.
/// Exposed to the bundled webview only; never logged.
#[tauri::command]
fn control_token() -> Result<String, String> {
    let root = project_root()?;
    let token_path = data_dir(&root).join("control.token");
    std::fs::read_to_string(&token_path)
        .map(|value| value.trim().to_string())
        .map_err(|error| format!("Cannot read control token: {error}"))
}

fn core_is_healthy() -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(
        &"127.0.0.1:1240".parse().expect("valid loopback address"),
        Duration::from_millis(400),
    ) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    if stream.write_all(b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").is_err() {
        return false;
    }
    let mut response = Vec::new();
    let mut chunk = [0_u8; 2048];
    for _ in 0..4 {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(size) => response.extend_from_slice(&chunk[..size]),
        }
        if response.windows(b"mna-core".len()).any(|window| window == b"mna-core") {
            return true;
        }
    }
    false
}

fn core_executable(root: &std::path::Path) -> Option<PathBuf> {
    if let Some(configured) = std::env::var_os("MNA_CORE_EXE").map(PathBuf::from) {
        if configured.is_file() {
            return Some(configured);
        }
    }
    [
        root.join("native/target/debug/mna-core.exe"),
        root.join("native/target/release/mna-core.exe"),
        root.join("native/target/debug/mna-core"),
        root.join("native/target/release/mna-core"),
    ]
    .into_iter()
    .find(|path| path.is_file())
}

fn main() {
    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![control_token])
        .setup(|app| {
            app.manage(CoreProcess(Mutex::new(None)));
            if core_is_healthy() {
                return Ok(());
            }

            let root = project_root().map_err(std::io::Error::other)?;
            let data_dir = data_dir(&root);
            std::fs::create_dir_all(&data_dir)?;
            let Some(executable) = core_executable(&root) else {
                eprintln!("MNA Core executable not found. Build native/mna-core before launching this desktop shell.");
                return Ok(());
            };

            let child = Command::new(executable)
                .current_dir(&root)
                .env("MNA_DATA_DIR", &data_dir)
                .env("MNA_RUNTIME_BASE_URL", "http://127.0.0.1:1235/v1")
                .env("MNA_RUNTIME_KEY_FILE", data_dir.join("runtime.key"))
                .env("MNA_CORE_LISTEN", "127.0.0.1:1240")
                .env("RUST_LOG", "mna_core=info,tower_http=info")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;

            if let Ok(mut slot) = app.state::<CoreProcess>().0.lock() {
                *slot = Some(child);
            }
            for _ in 0..40 {
                if core_is_healthy() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build MNA Studio desktop shell");

    app.run(|handle, event| {
        if matches!(event, RunEvent::Exit) {
            if let Ok(mut slot) = handle.state::<CoreProcess>().0.lock() {
                if let Some(mut child) = slot.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
        }
    });
}