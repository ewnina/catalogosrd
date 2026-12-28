//! El contrato versionado debe coincidir con el generado desde el código (AT-02: diff del cliente).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::Value;

const COMMITTED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../packages/api-client/openapi.json"
);

fn generated() -> Value {
    serde_json::from_str(&api::openapi::json().unwrap()).unwrap()
}

#[test]
fn committed_openapi_matches_generated() {
    let committed: Value = serde_json::from_str(
        &std::fs::read_to_string(COMMITTED)
            .expect("falta packages/api-client/openapi.json; ejecuta scripts/gen-api-client.sh"),
    )
    .unwrap();
    assert_eq!(
        committed,
        generated(),
        "openapi.json desactualizado: ejecuta scripts/gen-api-client.sh y versiona el resultado"
    );
}

#[test]
fn contract_documents_health_and_problem_schema() {
    let doc = generated();
    assert!(doc["paths"]["/health/live"]["get"].is_object());
    assert!(doc["paths"]["/health/ready"]["get"]["responses"]["503"].is_object());
    assert!(doc["components"]["schemas"]["Problem"]["properties"]["request_id"].is_object());
    assert_eq!(doc["info"]["title"], "Catalog Platform API");
}

#[test]
fn contract_declares_no_unexpected_paths() {
    // Hasta P02 solo existen las rutas de salud.
    let doc = generated();
    let mut paths: Vec<&String> = doc["paths"].as_object().unwrap().keys().collect();
    paths.sort();
    assert_eq!(paths, ["/health/live", "/health/ready"]);
}
