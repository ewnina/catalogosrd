//! Pruebas HTTP en proceso, sin servicios externos: BD y Redis apuntan a puertos cerrados.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use api::state::AppState;
use api::{HttpSettings, router, serve_until, with_middleware};
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::routing::get;
use http_body_util::BodyExt;
use serde_json::Value;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tower::ServiceExt;

const SETTINGS: HttpSettings = HttpSettings {
    request_timeout: Duration::from_secs(5),
    body_limit_bytes: 1024,
};

fn dead_state() -> AppState {
    // Puerto 1 cerrado: la conexión falla de inmediato.
    let db = sqlx::postgres::PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(500))
        .connect_lazy("postgres://app_runtime:x@127.0.0.1:1/none")
        .unwrap();
    let redis = redis::Client::open("redis://127.0.0.1:1").unwrap();
    AppState {
        db,
        redis,
        worker_required: false,
    }
}

async fn call(app: Router, req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, Value) {
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, json)
}

fn get_req(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn liveness_needs_no_dependencies() {
    let (status, _, body) = call(router(dead_state(), SETTINGS), get_req("/health/live")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn readiness_fails_when_database_is_unreachable() {
    let (status, _, body) = call(router(dead_state(), SETTINGS), get_req("/health/ready")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["status"], "not_ready");
    assert_eq!(body["checks"]["database"], "fail");
    // No se filtran detalles de error ni de conexión.
    let text = body.to_string();
    assert!(!text.contains("127.0.0.1") && !text.contains("refused"));
}

#[tokio::test]
async fn unknown_routes_return_problem_json_with_request_id() {
    for uri in ["/nope", "/api/v1/nope"] {
        let (status, headers, body) = call(router(dead_state(), SETTINGS), get_req(uri)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
        assert_eq!(body["code"], "NOT_FOUND");
        assert_eq!(body["status"], 404);
        assert_eq!(
            body["request_id"],
            headers["x-request-id"].to_str().unwrap()
        );
    }
}

#[tokio::test]
async fn wrong_method_returns_problem_json() {
    let req = Request::builder()
        .method("POST")
        .uri("/health/live")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = call(router(dead_state(), SETTINGS), req).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    assert_eq!(body["code"], "METHOD_NOT_ALLOWED");
}

#[tokio::test]
async fn request_id_is_kept_when_valid_and_replaced_when_not() {
    let valid = "6f1c1f0e-8d0e-4a52-9a4e-3f0f6f6f6f6f";
    let req = Request::builder()
        .uri("/health/live")
        .header("x-request-id", valid)
        .body(Body::empty())
        .unwrap();
    let (_, headers, _) = call(router(dead_state(), SETTINGS), req).await;
    assert_eq!(headers["x-request-id"], valid);

    let req = Request::builder()
        .uri("/health/live")
        .header("x-request-id", "<script>x</script>")
        .body(Body::empty())
        .unwrap();
    let (_, headers, _) = call(router(dead_state(), SETTINGS), req).await;
    let id = headers["x-request-id"].to_str().unwrap();
    assert_ne!(id, "<script>x</script>");
    assert!(uuid_like(id));
}

fn uuid_like(s: &str) -> bool {
    s.len() == 36 && s.chars().filter(|c| *c == '-').count() == 4
}

#[tokio::test]
async fn security_headers_are_set() {
    let (_, headers, _) = call(router(dead_state(), SETTINGS), get_req("/health/live")).await;
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
}

#[tokio::test]
async fn oversized_declared_body_is_rejected() {
    let req = Request::builder()
        .method("POST")
        .uri("/health/live")
        .header(header::CONTENT_LENGTH, "2048")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = call(router(dead_state(), SETTINGS), req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    assert_eq!(body["code"], "PAYLOAD_TOO_LARGE");
}

fn slow_router(delay: Duration, settings: HttpSettings) -> Router {
    let routes = Router::new().route(
        "/slow",
        get(move || async move {
            tokio::time::sleep(delay).await;
            "done"
        }),
    );
    with_middleware(routes, settings)
}

#[tokio::test]
async fn slow_requests_time_out_with_problem_json() {
    let settings = HttpSettings {
        request_timeout: Duration::from_millis(100),
        body_limit_bytes: 1024,
    };
    let (status, _, body) = call(
        slow_router(Duration::from_secs(5), settings),
        get_req("/slow"),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "REQUEST_TIMEOUT");
}

// ---- Cierre ordenado ----

async fn raw_get(addr: std::net::SocketAddr, path: &str) -> String {
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    let request = format!("GET {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut out = String::new();
    stream.read_to_string(&mut out).await.unwrap();
    out
}

#[tokio::test]
async fn graceful_shutdown_lets_in_flight_requests_finish() {
    let app = slow_router(Duration::from_millis(400), SETTINGS);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(serve_until(
        listener,
        app,
        async move {
            let _ = rx.await;
        },
        Duration::from_secs(5),
    ));

    let client = tokio::spawn(async move { raw_get(addr, "/slow").await });
    tokio::time::sleep(Duration::from_millis(100)).await;
    tx.send(()).unwrap();

    let response = client.await.unwrap();
    assert!(
        response.starts_with("HTTP/1.1 200"),
        "respuesta: {response}"
    );
    assert!(response.ends_with("done"));
    let clean = tokio::time::timeout(Duration::from_secs(3), server)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(clean, "el cierre debió ser ordenado");
}

#[tokio::test]
async fn shutdown_is_forced_after_grace_period() {
    let app = slow_router(
        Duration::from_secs(10),
        HttpSettings {
            request_timeout: Duration::from_secs(30),
            body_limit_bytes: 1024,
        },
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(serve_until(
        listener,
        app,
        async move {
            let _ = rx.await;
        },
        Duration::from_millis(300),
    ));

    let _client = tokio::spawn(async move { raw_get(addr, "/slow").await });
    tokio::time::sleep(Duration::from_millis(100)).await;
    tx.send(()).unwrap();

    let clean = tokio::time::timeout(Duration::from_secs(3), server)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(!clean, "debió forzar el cierre al vencer la gracia");
}
