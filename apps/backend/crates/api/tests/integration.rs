//! Pruebas de integración con PostgreSQL y Redis REALES y desechables (AT-01).
//! Marcadas `#[ignore]`: se ejecutan con `scripts/it.sh`, que levanta servicios aislados y exporta:
//! TEST_DATABASE_URL (app_runtime), TEST_PRIVILEGED_DATABASE_URL (superusuario de init, solo para
//! comprobar que la API lo rechaza) y TEST_REDIS_URL. Fallan si faltan: nunca se omiten en silencio.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use api::state::AppState;
use api::{HttpSettings, router};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use std::time::Duration;
use tower::ServiceExt;

const SETTINGS: HttpSettings = HttpSettings {
    request_timeout: Duration::from_secs(5),
    body_limit_bytes: 1024,
};

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("falta {name}; ejecuta scripts/it.sh"))
}

fn state(db_url: &str, redis_url: &str) -> AppState {
    let db = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(3))
        .connect_lazy(db_url)
        .unwrap();
    AppState {
        db,
        redis: redis::Client::open(redis_url).unwrap(),
        worker_required: false,
    }
}

async fn ready(state: AppState) -> (StatusCode, Value) {
    let req = Request::builder()
        .uri("/health/ready")
        .body(Body::empty())
        .unwrap();
    let res = router(state, SETTINGS).oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn ready_when_database_and_redis_are_up() {
    let (status, body) = ready(state(&var("TEST_DATABASE_URL"), &var("TEST_REDIS_URL"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ready");
    assert_eq!(body["checks"]["database"], "ok");
    assert_eq!(body["checks"]["redis"], "ok");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn redis_down_degrades_but_stays_ready() {
    let (status, body) = ready(state(&var("TEST_DATABASE_URL"), "redis://127.0.0.1:1")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "degraded");
    assert_eq!(body["checks"]["redis"], "fail");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn redis_with_wrong_password_degrades() {
    let bad = var("TEST_REDIS_URL").replace("://:", "://:clave-incorrecta-");
    let (status, body) = ready(state(&var("TEST_DATABASE_URL"), &bad)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["checks"]["redis"], "fail");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn superuser_connection_is_never_ready() {
    // Gate de P01: la API no puede operar con un rol superusuario/BYPASSRLS.
    let (status, body) = ready(state(
        &var("TEST_PRIVILEGED_DATABASE_URL"),
        &var("TEST_REDIS_URL"),
    ))
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["database"], "fail");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn database_down_is_not_ready() {
    let (status, body) = ready(state(
        "postgres://app_runtime:x@127.0.0.1:1/none",
        &var("TEST_REDIS_URL"),
    ))
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["status"], "not_ready");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn ready_reports_a_live_worker_and_required_workers_do_not_degrade_when_alive() {
    let worker = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&var("TEST_WORKER_DATABASE_URL"))
        .await
        .unwrap();
    let id = format!(
        "it-api-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..10]
    );
    infrastructure::heartbeat::beat(&worker, &id, "t")
        .await
        .unwrap();

    let (status, body) = ready(state(&var("TEST_DATABASE_URL"), &var("TEST_REDIS_URL"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["checks"]["worker"], "ok");

    let mut required = state(&var("TEST_DATABASE_URL"), &var("TEST_REDIS_URL"));
    required.worker_required = true;
    let (status, body) = ready(required).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ready");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn without_database_the_worker_check_is_unknown_and_never_flips_status() {
    let mut s = state(
        "postgres://app_runtime:x@127.0.0.1:1/none",
        &var("TEST_REDIS_URL"),
    );
    s.worker_required = true;
    let (status, body) = ready(s).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["worker"], "unknown");
}
