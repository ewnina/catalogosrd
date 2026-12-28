//! Errores HTTP como RFC 9457 (`application/problem+json`). Sin detalles internos ni credenciales.

use axum::Json;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Base provisional de los `type`; el dominio real depende de D01.
const PROBLEM_BASE: &str = "https://example.invalid/problems";

/// Cuerpo de error RFC 9457 (`application/problem+json`).
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Problem {
    /// URI que identifica el tipo de problema.
    #[serde(rename = "type")]
    #[schema(rename = "type")]
    pub kind: String,
    pub title: &'static str,
    pub status: u16,
    /// Código estable para el cliente, p. ej. `NOT_FOUND`.
    pub code: &'static str,
    /// Identificador del request (también en la cabecera `x-request-id`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct ApiError {
    status: StatusCode,
    slug: &'static str,
    code: &'static str,
    title: &'static str,
}

impl ApiError {
    pub const NOT_FOUND: Self = Self::new(
        StatusCode::NOT_FOUND,
        "not-found",
        "NOT_FOUND",
        "Recurso no encontrado",
    );
    pub const METHOD_NOT_ALLOWED: Self = Self::new(
        StatusCode::METHOD_NOT_ALLOWED,
        "method-not-allowed",
        "METHOD_NOT_ALLOWED",
        "Método no permitido",
    );
    pub const PAYLOAD_TOO_LARGE: Self = Self::new(
        StatusCode::PAYLOAD_TOO_LARGE,
        "payload-too-large",
        "PAYLOAD_TOO_LARGE",
        "Cuerpo demasiado grande",
    );
    pub const REQUEST_TIMEOUT: Self = Self::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "request-timeout",
        "REQUEST_TIMEOUT",
        "La solicitud excedió el tiempo permitido",
    );

    const fn new(
        status: StatusCode,
        slug: &'static str,
        code: &'static str,
        title: &'static str,
    ) -> Self {
        Self {
            status,
            slug,
            code,
            title,
        }
    }

    pub fn status(&self) -> StatusCode {
        self.status
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Problem {
            kind: format!("{PROBLEM_BASE}/{}", self.slug),
            title: self.title,
            status: self.status.as_u16(),
            code: self.code,
            request_id: crate::request_id::current(),
        };
        let mut response = (self.status, Json(body)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        response
    }
}
