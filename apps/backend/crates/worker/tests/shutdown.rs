//! Cierre ordenado del bucle del worker con PostgreSQL REAL (`scripts/it.sh`): un evento en curso
//! termina; tras la señal no se reclama trabajo nuevo. Un solo test: usa el tipo compartido `test.noop`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use infrastructure::outbox::{NewEvent, RetryPolicy, RunnerConfig, enqueue};
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tokio::sync::watch;
use uuid::Uuid;
use worker::test_job::{EVENT_TYPE, TestJobs};

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("falta {name}; ejecuta scripts/it.sh"))
}

async fn state(pool: &sqlx::PgPool, key: &str) -> String {
    sqlx::query_scalar("SELECT state FROM outbox_events WHERE idempotency_key = $1")
        .bind(key)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn shutdown_finishes_the_inflight_event_and_claims_nothing_new() {
    let worker_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&var("TEST_WORKER_DATABASE_URL"))
        .await
        .unwrap();
    let runtime_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&var("TEST_DATABASE_URL"))
        .await
        .unwrap();
    // Evita arrastrar eventos de ejecuciones anteriores del mismo tipo compartido.
    sqlx::query("UPDATE outbox_events SET state = 'DEAD', lease_token = NULL, lease_until = NULL WHERE event_type = $1 AND state IN ('PENDING','RETRY','LEASED')")
        .bind(EVENT_TYPE)
        .execute(&worker_pool)
        .await
        .unwrap();

    let run_id = Uuid::new_v4();
    let (slow, next) = (format!("slow:{run_id}"), format!("next:{run_id}"));
    let mut ev = NewEvent::new(EVENT_TYPE, &slow);
    ev.payload = serde_json::json!({"mode": "sleep", "ms": 1500});
    enqueue(&runtime_pool, &ev).await.unwrap();

    let handler = TestJobs::default();
    let cfg = RunnerConfig {
        worker_id: "shutdown-test".into(),
        lease: Duration::from_secs(30),
        handler_timeout: Duration::from_secs(10),
        retry: RetryPolicy::default(),
    };
    let (tx, rx) = watch::channel(false);
    let task = tokio::spawn({
        let (pool, handler) = (worker_pool.clone(), handler.clone());
        async move { worker::run(&pool, &handler, &cfg, Duration::from_millis(100), rx).await }
    });

    // Espera a que el evento esté en curso (LEASED), encola otro y pide el cierre.
    for _ in 0..50 {
        if state(&worker_pool, &slow).await == "LEASED" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(
        state(&worker_pool, &slow).await,
        "LEASED",
        "el evento lento debía estar en curso"
    );
    enqueue(&runtime_pool, &NewEvent::new(EVENT_TYPE, &next))
        .await
        .unwrap();
    tx.send(true).unwrap();

    tokio::time::timeout(Duration::from_secs(10), task)
        .await
        .expect("el bucle debe terminar")
        .unwrap();
    assert_eq!(
        state(&worker_pool, &slow).await,
        "DONE",
        "el evento en curso se completó antes de salir"
    );
    assert_eq!(
        state(&worker_pool, &next).await,
        "PENDING",
        "tras la señal no se reclama trabajo nuevo"
    );
    assert_eq!(
        handler.executions.load(std::sync::atomic::Ordering::SeqCst),
        1
    );
}
