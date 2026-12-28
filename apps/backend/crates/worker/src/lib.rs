//! Worker del outbox. La lógica de claim/lease/ack vive en `infrastructure::outbox`; aquí están la
//! configuración, el bucle de polling con cierre ordenado y el job de prueba.
//! Redis puede acelerar el polling con una señal en el futuro, pero nunca lo reemplaza.

pub mod config;
pub mod test_job;

use infrastructure::outbox::{Handler, Processed, RunnerConfig, run_once};
use sqlx::PgPool;
use std::time::Duration;
use tokio::sync::watch;

/// Procesa eventos hasta que `shutdown` pase a `true`. Un evento en curso termina antes de salir; no
/// se reclama trabajo nuevo tras la señal. Si el proceso muere a mitad, el lease expira y otro worker
/// reclama el evento (at-least-once).
pub async fn run<H: Handler>(
    pool: &PgPool,
    handler: &H,
    cfg: &RunnerConfig,
    poll: Duration,
    mut shutdown: watch::Receiver<bool>,
) {
    loop {
        if *shutdown.borrow() {
            break;
        }
        match run_once(pool, handler, cfg).await {
            Ok(Some(outcome)) => {
                tracing::info!(?outcome, "evento procesado");
                if matches!(outcome, Processed::LeaseLost) {
                    tracing::warn!("lease perdido; otro worker se hará cargo");
                }
                continue; // hay más trabajo probable: no esperar
            }
            Ok(None) => {}
            Err(error) => tracing::error!(%error, "fallo al procesar el outbox"),
        }
        tokio::select! {
            () = tokio::time::sleep(poll) => {}
            _ = shutdown.changed() => {}
        }
    }
}
