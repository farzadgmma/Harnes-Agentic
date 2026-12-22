use std::sync::Arc;

use mna_core::config::Config;
use mna_core::runtime::LlamaCppAdapter;
use mna_core::{AppState, build_router, db, downloads, presets, worker};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("mna_core=info,tower_http=info")),
        )
        .init();

    let config = match Config::from_env() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("mna-core configuration error: {}", err.detail);
            std::process::exit(2);
        }
    };
    let pool = match db::connect(&config.database_path).await {
        Ok(pool) => pool,
        Err(err) => {
            eprintln!(
                "mna-core database error at '{}': {err}",
                config.database_path.display()
            );
            std::process::exit(3);
        }
    };
    match downloads::recover_interrupted(&pool).await {
        Ok(recovered) if recovered > 0 => {
            tracing::info!(recovered, "marked interrupted model downloads as paused");
        }
        Ok(_) => {}
        Err(err) => {
            eprintln!("mna-core download recovery error: {err}");
            std::process::exit(3);
        }
    }
    if let Err(err) = presets::seed_builtins(&pool).await {
        eprintln!("mna-core preset initialization error: {}", err.detail);
        std::process::exit(3);
    }
    let runtime = Arc::new(LlamaCppAdapter::new(
        config.runtime_base.clone(),
        config.runtime_key.clone(),
        config.default_model.clone(),
    ));
    let listen = config.listen;
    let data_dir = config.data_dir.clone();
    let worker_enabled = config.worker_enabled;
    let state = AppState::new(pool, config, runtime);
    if worker_enabled {
        worker::spawn_worker(state.clone());
    }
    let listener = match tokio::net::TcpListener::bind(listen).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("mna-core cannot bind {listen}: {err}");
            std::process::exit(4);
        }
    };
    tracing::info!(%listen, data_dir = %data_dir.display(), worker_enabled, "mna-core listening (local control token required)");
    if let Err(err) = axum::serve(listener, build_router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        eprintln!("mna-core server error: {err}");
        std::process::exit(5);
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("mna-core shutting down");
}
