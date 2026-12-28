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
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReadyResponse {
    /// `ready`, `degraded` (Redis caído) o `not_ready` (BD no disponible).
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

    let (code, status) = match (db_ok, redis_ok) {
        (false, _) => (StatusCode::SERVICE_UNAVAILABLE, "not_ready"),
        (true, false) => (StatusCode::OK, "degraded"),
        (true, true) => (StatusCode::OK, "ready"),
    };
    let label = |ok: bool| if ok { "ok" } else { "fail" };
    (
        code,
        Json(ReadyResponse {
            status,
            checks: ReadyChecks {
                database: label(db_ok),
                redis: label(redis_ok),
            },
        }),
    )
        .into_response()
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
