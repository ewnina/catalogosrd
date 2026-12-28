//! Job de prueba `test.noop`: sin efectos externos ni de negocio. Sirve para verificar lease, reintento,
//! deduplicación y cierre ordenado. Solo se registra con `WORKER_ENABLE_TEST_JOBS=true`.
//!
//! `payload.mode`: ausente u `"ok"` => éxito; `"transient"`, `"permanent"`, `"ambiguous"` => fallo
//! clasificado; `"sleep"` con `payload.ms` (máx. 5000) => espera y éxito.

use infrastructure::outbox::{ClaimedEvent, Failure, Handler, HandlerOutcome};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

pub const EVENT_TYPE: &str = "test.noop";

#[derive(Clone, Default)]
pub struct TestJobs {
    /// Cuántas veces se ejecutó realmente el handler (las pruebas lo usan para verificar dedup).
    pub executions: Arc<AtomicUsize>,
}

impl Handler for TestJobs {
    fn consumer(&self) -> &'static str {
        "test-jobs"
    }

    fn event_types(&self) -> &[&'static str] {
        &[EVENT_TYPE]
    }

    async fn handle(&self, event: &ClaimedEvent) -> HandlerOutcome {
        self.executions.fetch_add(1, Ordering::SeqCst);
        match event.payload.get("mode").and_then(|m| m.as_str()) {
            None | Some("ok") => HandlerOutcome::Done,
            Some("transient") => HandlerOutcome::Fail(Failure::transient("test_transient")),
            Some("permanent") => HandlerOutcome::Fail(Failure::permanent("test_permanent")),
            Some("ambiguous") => HandlerOutcome::Fail(Failure::ambiguous("test_ambiguous")),
            Some("sleep") => {
                let ms = event
                    .payload
                    .get("ms")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                    .min(5000);
                tokio::time::sleep(Duration::from_millis(ms)).await;
                HandlerOutcome::Done
            }
            Some(_) => HandlerOutcome::Fail(Failure::permanent("test_unknown_mode")),
        }
    }
}
