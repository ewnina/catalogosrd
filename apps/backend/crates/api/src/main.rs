//! Binario `api`: carga config, abre pools (perezosos), sirve HTTP y cierra ordenadamente.

use api::config::Config;
use api::state::AppState;
use api::{HttpSettings, router, serve_until, telemetry};
use sqlx::postgres::PgPoolOptions;
use std::error::Error;
use std::str::FromStr;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::from_env()?;
    telemetry::init(&config);

    // Conexión perezosa: la API arranca aunque la BD no esté; `/health/ready` informará 503.
    let connect_options = sqlx::postgres::PgConnectOptions::from_str(config.database_url.expose())
        .map_err(|_| "DATABASE_URL no se pudo interpretar")?;
    let db = PgPoolOptions::new()
        .max_connections(config.db_max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy_with(connect_options);
    let redis = redis::Client::open(config.redis_url.expose())
        .map_err(|_| "REDIS_URL no se pudo interpretar")?;

    let app = router(
        AppState {
            db: db.clone(),
            redis,
            worker_required: config.worker_required,
        },
        HttpSettings {
            request_timeout: config.request_timeout,
            body_limit_bytes: config.body_limit_bytes,
        },
    );

    let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
    tracing::info!(
        service = %application::service_label("api"),
        env = ?config.app_env,
        addr = %config.bind_addr,
        "API escuchando"
    );

    let clean = serve_until(listener, app, shutdown_signal(), config.shutdown_grace).await?;
    if clean {
        tracing::info!("cierre ordenado completado");
    } else {
        tracing::warn!("se superó el plazo de cierre; se fuerza la salida");
    }
    db.close().await;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("señal de cierre recibida");
}
