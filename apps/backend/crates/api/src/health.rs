//! `/health/live` (sin dependencias) y `/health/ready` (BD obligatoria; Redis degrada).
//! Las respuestas no revelan detalles de error: solo "ok" o "fail" por dependencia.
//! Son endpoints de red interna: el BFF no los expone al navegador.

use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use std::time::Duration;
use tokio::time::timeout;
use utoipa::ToSchema;

const CHECK_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Serialize, ToSchema)]
pub struct LiveResponse {
    /// Siempre `ok` si el proceso responde.
    pub status: &'static str,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReadyChecks {
    /// `ok` o `fail`. Falla también si el rol de conexión es superusuario o BYPASSRLS.
    pub database: &'static str,
    /// `ok` o `fail`. Un fallo degrada el servicio pero no lo marca como no listo.
    pub redis: &'static str,
    /// `ok` (hay al menos un worker con latido reciente), `none` (ninguno) o `unknown` (no se pudo consultar).
    /// Solo afecta al estado general si `WORKER_HEARTBEAT_REQUIRED=true`, y entonces degrada (nunca `not_ready`).
    pub worker: &'static str,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReadyResponse {
    /// `ready`, `degraded` (Redis caído o, si es obligatorio, sin worker vivo) o `not_ready` (BD no disponible).
    pub status: &'static str,
    pub checks: ReadyChecks,
}

/// Liveness: el proceso está vivo. No consulta dependencias.
#[utoipa::path(
    get,
    path = "/health/live",
    tag = "health",
    responses((status = 200, description = "Proceso vivo", body = LiveResponse))
)]
pub async fn live() -> Json<LiveResponse> {
    Json(LiveResponse { status: "ok" })
}

/// Readiness: la BD debe responder con un rol sin privilegios; Redis degrada.
#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    responses(
        (status = 200, description = "Listo o degradado", body = ReadyResponse),
        (status = 503, description = "No listo: BD no disponible o rol privilegiado", body = ReadyResponse)
    )
)]
pub async fn ready(State(state): State<AppState>) -> Response {
    let (db_ok, redis_ok) = tokio::join!(check_db(&state), check_redis(&state));
    // Sin BD no hay latidos que leer: se evita una consulta que fallaría y se informa `unknown`.
    let worker = if db_ok {
        check_workers(&state).await
    } else {
        WorkerState::Unknown
    };

    let (code, status) = decide(db_ok, redis_ok, worker, state.worker_required);
    let label = |ok: bool| if ok { "ok" } else { "fail" };
    (
        code,
        Json(ReadyResponse {
            status,
            checks: ReadyChecks {
                database: label(db_ok),
                redis: label(redis_ok),
                worker: worker.label(),
            },
        }),
    )
        .into_response()
}

/// Ventana en la que un latido cuenta como vivo: 4 latidos del intervalo por defecto (15 s), 2 del máximo (30 s).
const WORKER_WINDOW_SECS: f64 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerState {
    Alive,
    None,
    Unknown,
}

impl WorkerState {
    fn label(self) -> &'static str {
        match self {
            Self::Alive => "ok",
            Self::None => "none",
            Self::Unknown => "unknown",
        }
    }
}

/// Estado general: la BD manda (503); Redis y, si es obligatorio, los workers solo degradan.
pub fn decide(
    db_ok: bool,
    redis_ok: bool,
    worker: WorkerState,
    worker_required: bool,
) -> (StatusCode, &'static str) {
    if !db_ok {
        return (StatusCode::SERVICE_UNAVAILABLE, "not_ready");
    }
    let worker_bad = worker_required && worker != WorkerState::Alive;
    if !redis_ok || worker_bad {
        (StatusCode::OK, "degraded")
    } else {
        (StatusCode::OK, "ready")
    }
}

async fn check_workers(state: &AppState) -> WorkerState {
    let query = infrastructure::heartbeat::alive_count(&state.db, WORKER_WINDOW_SECS);
    match timeout(CHECK_TIMEOUT, query).await {
        Ok(Ok(n)) if n > 0 => WorkerState::Alive,
        Ok(Ok(_)) => WorkerState::None,
        _ => WorkerState::Unknown,
    }
}

/// La BD está lista si responde Y el rol de conexión no es superusuario ni BYPASSRLS.
async fn check_db(state: &AppState) -> bool {
    let query = sqlx::query_scalar::<_, bool>(
        "SELECT NOT (rolsuper OR rolbypassrls) FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&state.db);
    matches!(timeout(CHECK_TIMEOUT, query).await, Ok(Ok(true)))
}

async fn check_redis(state: &AppState) -> bool {
    let ping = async {
        let mut conn = state.redis.get_multiplexed_async_connection().await.ok()?;
        let pong: String = redis::cmd("PING").query_async(&mut conn).await.ok()?;
        (pong == "PONG").then_some(())
    };
    matches!(timeout(CHECK_TIMEOUT, ping).await, Ok(Some(())))
}

#[cfg(test)]
mod tests {
    use super::{WorkerState::*, decide};
    use axum::http::StatusCode;
    const OK: StatusCode = StatusCode::OK;
    const SERVICE_UNAVAILABLE: StatusCode = StatusCode::SERVICE_UNAVAILABLE;

    #[test]
    fn database_decides_not_ready() {
        assert_eq!(
            decide(false, true, Alive, false),
            (SERVICE_UNAVAILABLE, "not_ready")
        );
        assert_eq!(
            decide(false, true, Alive, true),
            (SERVICE_UNAVAILABLE, "not_ready")
        );
    }

    #[test]
    fn workers_are_informational_unless_required() {
        assert_eq!(decide(true, true, None, false), (OK, "ready"));
        assert_eq!(decide(true, true, Unknown, false), (OK, "ready"));
        assert_eq!(decide(true, true, Alive, true), (OK, "ready"));
    }

    #[test]
    fn required_workers_degrade_but_never_block() {
        assert_eq!(decide(true, true, None, true), (OK, "degraded"));
        assert_eq!(decide(true, true, Unknown, true), (OK, "degraded"));
    }

    #[test]
    fn redis_still_degrades() {
        assert_eq!(decide(true, false, Alive, false), (OK, "degraded"));
    }
}
