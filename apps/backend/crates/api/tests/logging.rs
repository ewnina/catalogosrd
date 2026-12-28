//! Redacción de logs. Vive en su propio binario de pruebas: el caché de callsites de `tracing`
//! descarta eventos si otro test los registró antes sin suscriptor.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use api::state::AppState;
use api::{HttpSettings, router};
use axum::body::Body;
use axum::http::{Request, header};
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tower::ServiceExt;
use tracing_subscriber::fmt::MakeWriter;

const SETTINGS: HttpSettings = HttpSettings {
    request_timeout: Duration::from_secs(5),
    body_limit_bytes: 1024,
};

fn dead_state() -> AppState {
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

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

struct CaptureWriter(Arc<Mutex<Vec<u8>>>);

impl io::Write for CaptureWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Capture {
    type Writer = CaptureWriter;
    fn make_writer(&'a self) -> Self::Writer {
        CaptureWriter(self.0.clone())
    }
}

#[tokio::test]
async fn logs_never_contain_query_strings_or_headers() {
    let capture = Capture::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(capture.clone())
        .with_max_level(tracing::Level::INFO)
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let req = Request::builder()
        .uri("/health/live?token=SECRETQUERY123")
        .header(header::AUTHORIZATION, "Bearer SECRETHEADER456")
        .header(header::COOKIE, "session=SECRETCOOKIE789")
        .body(Body::empty())
        .unwrap();
    let _ = router(dead_state(), SETTINGS).oneshot(req).await.unwrap();

    let logs = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(
        logs.contains("/health/live"),
        "debe registrar la ruta: {logs}"
    );
    assert!(
        logs.contains("request_id"),
        "debe registrar el request id: {logs}"
    );
    for secret in ["SECRETQUERY123", "SECRETHEADER456", "SECRETCOOKIE789"] {
        assert!(!logs.contains(secret), "el log filtró {secret}");
    }
}
