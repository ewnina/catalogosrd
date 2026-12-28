//! API HTTP de la plataforma (Axum). Esqueleto de P01-03: sin rutas de negocio todavía.

pub mod config;
pub mod error;
pub mod health;
pub mod openapi;
pub mod request_id;
pub mod state;
pub mod telemetry;

use axum::Router;
use axum::extract::{DefaultBodyLimit, Request};
use axum::http::{HeaderValue, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use error::ApiError;
use state::AppState;
use std::future::Future;
use std::time::Duration;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::Level;

/// Parámetros HTTP que dependen de la configuración.
#[derive(Debug, Clone, Copy)]
pub struct HttpSettings {
    pub request_timeout: Duration,
    pub body_limit_bytes: usize,
}

/// Router completo con middleware. Orden (de fuera hacia dentro):
/// request-id → trace → cabeceras de seguridad → límite de cuerpo → timeout → rutas.
pub fn router(state: AppState, settings: HttpSettings) -> Router {
    let v1 = Router::new().fallback(not_found);

    let routes = Router::new()
        .route("/health/live", get(health::live))
        .route("/health/ready", get(health::ready))
        .nest("/api/v1", v1)
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .with_state(state);

    with_middleware(routes, settings)
}

/// Aplica las capas comunes a cualquier router (también usado por las pruebas).
pub fn with_middleware(routes: Router, settings: HttpSettings) -> Router {
    let timeout = settings.request_timeout;
    let limit = settings.body_limit_bytes;
    routes
        .layer(middleware::from_fn(move |req, next| {
            enforce_timeout(timeout, req, next)
        }))
        .layer(DefaultBodyLimit::max(limit))
        .layer(middleware::from_fn(move |req, next| {
            enforce_content_length(limit, req, next)
        }))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|req: &Request| {
                    // Solo la ruta: la query puede contener tokens.
                    tracing::info_span!(
                        "http",
                        method = %req.method(),
                        path = %req.uri().path(),
                        request_id = request_id::current().unwrap_or_default(),
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(middleware::from_fn(request_id::assign))
}

async fn not_found() -> impl IntoResponse {
    ApiError::NOT_FOUND
}

async fn method_not_allowed() -> impl IntoResponse {
    ApiError::METHOD_NOT_ALLOWED
}

async fn enforce_timeout(limit: Duration, req: Request, next: Next) -> Response {
    match tokio::time::timeout(limit, next.run(req)).await {
        Ok(response) => response,
        Err(_) => ApiError::REQUEST_TIMEOUT.into_response(),
    }
}

/// Rechaza de inmediato cuerpos cuyo `Content-Length` declarado excede el límite.
/// (`DefaultBodyLimit` cubre los cuerpos en streaming al leerlos.)
async fn enforce_content_length(limit: usize, req: Request, next: Next) -> Response {
    let declared = req
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    if declared.is_some_and(|n| n > limit) {
        return ApiError::PAYLOAD_TOO_LARGE.into_response();
    }
    next.run(req).await
}

/// Sirve hasta que `shutdown` se complete; luego deja `grace` para terminar requests en curso.
/// Devuelve `true` si todo terminó dentro del plazo, `false` si se forzó el cierre.
pub async fn serve_until(
    listener: tokio::net::TcpListener,
    app: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
    grace: Duration,
) -> std::io::Result<bool> {
    let (started_tx, started_rx) = tokio::sync::oneshot::channel::<()>();
    let server = axum::serve(listener, app).with_graceful_shutdown(async move {
        shutdown.await;
        let _ = started_tx.send(());
    });

    tokio::select! {
        result = server => result.map(|()| true),
        () = async {
            let _ = started_rx.await;
            tokio::time::sleep(grace).await;
        } => Ok(false),
    }
}
