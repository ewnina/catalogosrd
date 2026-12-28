//! `/health/live` (sin dependencias) y `/health/ready` (BD obligatoria; Redis degrada).
//! Las respuestas no revelan detalles de error: solo "ok" o "fail" por dependencia.

use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use std::time::Duration;
use tokio::time::timeout;

const CHECK_TIMEOUT: Duration = Duration::from_secs(2);

pub async fn live() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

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
        Json(json!({
            "status": status,
            "checks": { "database": label(db_ok), "redis": label(redis_ok) },
        })),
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
