use std::process::ExitCode;
use tokio::sync::watch;
use worker::config::WorkerConfig;
use worker::test_job::TestJobs;

#[tokio::main]
async fn main() -> ExitCode {
    match start().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // Los mensajes solo contienen nombres de variables, nunca valores.
            eprintln!("worker: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn start() -> Result<(), String> {
    let cfg = WorkerConfig::from_env().map_err(|e| e.to_string())?;
    init_tracing(&cfg);

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(cfg.db_max_connections)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(cfg.database_url.expose())
        .await
        .map_err(|_| "no se pudo conectar a la base de datos".to_owned())?;
    if !infrastructure::db::role_is_unprivileged(&pool).await {
        return Err(
            "el rol de BD es superusuario o BYPASSRLS; el worker debe usar app_worker".into(),
        );
    }

    let (tx, rx) = watch::channel(false);
    tokio::spawn(async move {
        wait_for_signal().await;
        tracing::info!("señal de cierre recibida");
        let _ = tx.send(true);
    });

    tracing::info!(worker_id = %cfg.worker_id, test_jobs = cfg.enable_test_jobs, "worker iniciado");
    let runner = cfg.runner();
    let beat = tokio::spawn({
        let (pool, rx) = (pool.clone(), rx.clone());
        let (id, every) = (cfg.worker_id.clone(), cfg.heartbeat_interval);
        async move { worker::heartbeat_loop(&pool, &id, env!("CARGO_PKG_VERSION"), every, rx).await }
    });
    if cfg.enable_test_jobs {
        let handler = TestJobs::default();
        let task = tokio::spawn({
            let (pool, rx, poll) = (pool.clone(), rx.clone(), cfg.poll_interval);
            async move { worker::run(&pool, &handler, &runner, poll, rx).await }
        });
        let mut closing = rx.clone();
        let _ = closing.wait_for(|stop| *stop).await;
        // Cierre ordenado: el evento en curso termina dentro del plazo; si no, se aborta y el lease
        // expirará para que otro worker lo reclame.
        let abort = task.abort_handle();
        if tokio::time::timeout(cfg.shutdown_grace, task)
            .await
            .is_err()
        {
            tracing::warn!("plazo de cierre agotado; se aborta la tarea en curso");
            abort.abort();
        }
    } else {
        tracing::info!("sin handlers habilitados; el worker queda en espera");
        let mut closing = rx;
        let _ = closing.wait_for(|stop| *stop).await;
    }
    // El latido termina marcando al worker como detenido; se le da un plazo corto y no bloquea el cierre.
    let _ = tokio::time::timeout(std::time::Duration::from_secs(3), beat).await;
    pool.close().await;
    tracing::info!("worker detenido");
    Ok(())
}

fn init_tracing(cfg: &WorkerConfig) {
    let filter = tracing_subscriber::EnvFilter::try_new(&cfg.log_level)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    if cfg.json_logs {
        builder.json().init();
    } else {
        builder.init();
    }
}

async fn wait_for_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! {
                    _ = term.recv() => {}
                    _ = tokio::signal::ctrl_c() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}
