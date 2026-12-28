//! Contrato OpenAPI de la API. Fuente de verdad: los tipos y anotaciones de Rust.
//! El archivo versionado `packages/api-client/openapi.json` se regenera con `scripts/gen-api-client.sh`
//! y una prueba falla si se desincroniza.

use crate::error::Problem;
use crate::health::{LiveResponse, ReadyChecks, ReadyResponse};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Catalog Platform API",
        description = "Contrato base de P01. Los endpoints de negocio llegan desde P02."
    ),
    paths(crate::health::live, crate::health::ready),
    components(schemas(Problem, LiveResponse, ReadyResponse, ReadyChecks)),
    tags((name = "health", description = "Salud del servicio (solo red interna)"))
)]
pub struct ApiDoc;

/// Documento OpenAPI como JSON con formato estable.
pub fn json() -> Result<String, serde_json::Error> {
    ApiDoc::openapi().to_pretty_json()
}
