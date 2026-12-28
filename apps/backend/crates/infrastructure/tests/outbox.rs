//! AT-25: resiliencia del outbox con PostgreSQL REAL y desechable (roles reales `app_runtime` y
//! `app_worker`). Marcadas `#[ignore]`: se ejecutan con `scripts/it.sh`, que exporta
//! TEST_DATABASE_URL (app_runtime) y TEST_WORKER_DATABASE_URL (app_worker). Fallan si faltan.
//! Cada prueba usa un `event_type` único, así que pueden correr en paralelo sin tocarse.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use infrastructure::outbox::{
    Ack, ClaimParams, ClaimedEvent, Enqueued, FailOutcome, Failure, Handler, HandlerOutcome,
    NewEvent, Processed, RetryPolicy, RunnerConfig, claim, complete, enqueue, fail_with_jitter,
    heartbeat, replay, run_once,
};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use uuid::Uuid;

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("falta {name}; ejecuta scripts/it.sh"))
}

async fn connect(name: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&var(name))
        .await
        .unwrap()
}

async fn worker() -> PgPool {
    connect("TEST_WORKER_DATABASE_URL").await
}

async fn runtime() -> PgPool {
    connect("TEST_DATABASE_URL").await
}

fn unique_type() -> String {
    format!("it.{}", Uuid::new_v4().simple())
}

async fn enqueue_one(pool: &PgPool, event_type: &str, payload: serde_json::Value) -> Uuid {
    let mut ev = NewEvent::new(event_type, format!("{event_type}:{}", Uuid::new_v4()));
    ev.payload = payload;
    assert_eq!(enqueue(pool, &ev).await.unwrap(), Enqueued::Inserted);
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM outbox_events WHERE idempotency_key = $1")
        .bind(&ev.idempotency_key)
        .fetch_one(&worker().await)
        .await
        .unwrap()
}

fn params<'a>(types: &'a [&'a str], worker_id: &'a str, lease_secs: u64) -> ClaimParams<'a> {
    ClaimParams {
        worker_id,
        event_types: types,
        limit: 1,
        lease: Duration::from_secs(lease_secs),
        max_attempts: 5,
    }
}

async fn state_of(pool: &PgPool, id: Uuid) -> (String, i32, Option<String>) {
    sqlx::query_as::<_, (String, i32, Option<String>)>(
        "SELECT state, attempts, last_error_redacted FROM outbox_events WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Simula el paso del tiempo: el lease o el backoff ya vencieron.
async fn expire(pool: &PgPool, id: Uuid) {
    sqlx::query(
        "UPDATE outbox_events
            SET lease_until = CASE WHEN state = 'LEASED' THEN now() - interval '1 second' ELSE lease_until END,
                available_at = now() - interval '1 second'
          WHERE id = $1",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

/// Handler de prueba con resultado configurable y contador de ejecuciones.
struct Probe {
    types: Vec<&'static str>,
    executions: Arc<AtomicUsize>,
    outcome: fn() -> HandlerOutcome,
    sleep: Duration,
}

impl Probe {
    fn new(event_type: &str, outcome: fn() -> HandlerOutcome) -> Self {
        let leaked: &'static str = Box::leak(event_type.to_owned().into_boxed_str());
        Self {
            types: vec![leaked],
            executions: Arc::new(AtomicUsize::new(0)),
            outcome,
            sleep: Duration::ZERO,
        }
    }
    fn runs(&self) -> usize {
        self.executions.load(Ordering::SeqCst)
    }
}

impl Handler for Probe {
    fn consumer(&self) -> &'static str {
        "probe"
    }
    fn event_types(&self) -> &[&'static str] {
        &self.types
    }
    async fn handle(&self, _event: &ClaimedEvent) -> HandlerOutcome {
        self.executions.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(self.sleep).await;
        (self.outcome)()
    }
}

fn cfg(worker_id: &str, max_attempts: i32) -> RunnerConfig {
    RunnerConfig {
        worker_id: worker_id.into(),
        lease: Duration::from_secs(30),
        handler_timeout: Duration::from_secs(10),
        retry: RetryPolicy {
            max_attempts,
            base: Duration::from_secs(1),
            cap: Duration::from_secs(5),
        },
    }
}

// ------------------------------------------------------------------------------ encolado

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn enqueue_is_idempotent_by_key() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let ev = NewEvent::new(&t, format!("{t}:same"));
    assert_eq!(enqueue(&rt, &ev).await.unwrap(), Enqueued::Inserted);
    assert_eq!(enqueue(&rt, &ev).await.unwrap(), Enqueued::Duplicate);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox_events WHERE event_type = $1")
        .bind(&t)
        .fetch_one(&wk)
        .await
        .unwrap();
    assert_eq!(n, 1, "un duplicado no crea otro evento");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn outbox_event_rolls_back_with_the_domain_transaction() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let mut tx = rt.begin().await.unwrap();
    enqueue(&mut *tx, &NewEvent::new(&t, format!("{t}:tx")))
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox_events WHERE event_type = $1")
        .bind(&t)
        .fetch_one(&wk)
        .await
        .unwrap();
    assert_eq!(n, 0, "si la transacción de dominio falla, no queda evento");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn roles_have_only_the_privileges_they_need() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;

    // app_runtime solo inserta: no lee, no actualiza, no borra el outbox ni ve intentos.
    for sql in [
        "SELECT id FROM outbox_events LIMIT 1",
        "UPDATE outbox_events SET state = 'DONE'",
        "DELETE FROM outbox_events",
        "SELECT * FROM job_attempts LIMIT 1",
        "SELECT * FROM processed_events LIMIT 1",
    ] {
        assert!(
            sqlx::query(sql).execute(&rt).await.is_err(),
            "runtime no debe poder: {sql}"
        );
    }
    // app_worker no borra ni trunca nada y no puede alterar el esquema.
    for sql in [
        "DELETE FROM outbox_events",
        "DELETE FROM job_attempts",
        "DELETE FROM processed_events",
        "TRUNCATE outbox_events CASCADE",
        "ALTER TABLE outbox_events ADD COLUMN x int",
        "DROP TABLE processed_events",
    ] {
        assert!(
            sqlx::query(sql).execute(&wk).await.is_err(),
            "worker no debe poder: {sql}"
        );
    }
    assert_eq!(
        state_of(&wk, id).await.0,
        "PENDING",
        "los intentos prohibidos no cambiaron nada"
    );
}

// ------------------------------------------------------------------------------ claim/lease

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn concurrent_claims_never_return_the_same_event() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let mut expected = HashSet::new();
    for _ in 0..30 {
        expected.insert(enqueue_one(&rt, &t, serde_json::json!({})).await);
    }
    let types: Arc<Vec<String>> = Arc::new(vec![t.clone()]);
    let mut tasks = Vec::new();
    for i in 0..10 {
        let (wk, types) = (wk.clone(), types.clone());
        tasks.push(tokio::spawn(async move {
            let mut got = Vec::new();
            loop {
                let refs: Vec<&str> = types.iter().map(String::as_str).collect();
                let id = format!("w{i}");
                let mut p = params(&refs, &id, 30);
                p.limit = 3;
                let batch = claim(&wk, &p).await.unwrap();
                if batch.is_empty() {
                    break;
                }
                got.extend(batch.into_iter().map(|e| e.id));
            }
            got
        }));
    }
    let mut all = Vec::new();
    for t in tasks {
        all.extend(t.await.unwrap());
    }
    let unique: HashSet<Uuid> = all.iter().copied().collect();
    assert_eq!(
        all.len(),
        unique.len(),
        "ningún evento se entregó a dos workers"
    );
    assert_eq!(unique, expected, "todos se reclamaron exactamente una vez");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn claim_only_takes_requested_types() {
    let (rt, wk) = (runtime().await, worker().await);
    let (mine, other) = (unique_type(), unique_type());
    let a = enqueue_one(&rt, &mine, serde_json::json!({})).await;
    let b = enqueue_one(&rt, &other, serde_json::json!({})).await;
    let types = [mine.as_str()];
    let got = claim(&wk, &params(&types, "w", 30)).await.unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].id, a);
    assert_eq!(
        state_of(&wk, b).await.0,
        "PENDING",
        "tipos no habilitados quedan intactos"
    );
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn crashed_worker_lease_expires_and_another_worker_recovers() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;
    let types = [t.as_str()];

    let a = claim(&wk, &params(&types, "worker-a", 30))
        .await
        .unwrap()
        .remove(0);
    assert_eq!(a.attempt, 1);
    // Mientras el lease está vigente nadie más lo recibe.
    assert!(
        claim(&wk, &params(&types, "worker-b", 30))
            .await
            .unwrap()
            .is_empty()
    );

    // worker-a "se cae" sin confirmar; el lease vence.
    expire(&wk, id).await;
    let b = claim(&wk, &params(&types, "worker-b", 30))
        .await
        .unwrap()
        .remove(0);
    assert_eq!(b.id, id);
    assert_eq!(b.attempt, 2);
    assert_ne!(b.lease_token, a.lease_token);

    let lost: (Option<String>,) =
        sqlx::query_as("SELECT outcome FROM job_attempts WHERE event_id = $1 AND attempt = 1")
            .bind(id)
            .fetch_one(&wk)
            .await
            .unwrap();
    assert_eq!(lost.0.as_deref(), Some("LEASE_LOST"));

    // El worker caído "despierta" tarde: su confirmación se rechaza y no pisa a worker-b.
    assert_eq!(complete(&wk, &a, "probe").await.unwrap(), Ack::LeaseLost);
    assert_eq!(state_of(&wk, id).await.0, "LEASED");
    assert_eq!(complete(&wk, &b, "probe").await.unwrap(), Ack::Done);
    assert_eq!(state_of(&wk, id).await.0, "DONE");
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn expired_lease_with_exhausted_budget_goes_dead_instead_of_looping() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;
    let types = [t.as_str()];
    let mut p = params(&types, "w", 30);
    p.max_attempts = 2;
    for _ in 0..2 {
        assert_eq!(claim(&wk, &p).await.unwrap().len(), 1);
        expire(&wk, id).await; // el worker muere cada vez (un "poison pill" que tumba al worker)
    }
    assert!(claim(&wk, &p).await.unwrap().is_empty());
    let (state, attempts, err) = state_of(&wk, id).await;
    assert_eq!((state.as_str(), attempts), ("DEAD", 2));
    assert_eq!(err.as_deref(), Some("lease_expired_attempts_exhausted"));
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn heartbeat_extends_the_lease_and_rejects_stale_tokens() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;
    let types = [t.as_str()];
    let a = claim(&wk, &params(&types, "a", 1)).await.unwrap().remove(0);
    assert!(heartbeat(&wk, &a, Duration::from_secs(60)).await.unwrap());
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert!(
        claim(&wk, &params(&types, "b", 30))
            .await
            .unwrap()
            .is_empty(),
        "con heartbeat el lease original ya vencido no permite el robo"
    );

    expire(&wk, id).await;
    let b = claim(&wk, &params(&types, "b", 30))
        .await
        .unwrap()
        .remove(0);
    assert!(
        !heartbeat(&wk, &a, Duration::from_secs(60)).await.unwrap(),
        "token viejo"
    );
    assert!(heartbeat(&wk, &b, Duration::from_secs(60)).await.unwrap());
}

// ------------------------------------------------------------------------------ resultados

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn transient_failures_retry_with_backoff_then_go_dead() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;
    let h = Probe::new(&t, || {
        HandlerOutcome::Fail(Failure::transient("provider_timeout"))
    });
    let c = cfg("w", 3);

    assert_eq!(run_once(&wk, &h, &c).await.unwrap(), Some(Processed::Retry));
    assert_eq!(state_of(&wk, id).await.0, "RETRY");
    assert_eq!(
        run_once(&wk, &h, &c).await.unwrap(),
        None,
        "el backoff aún no venció"
    );
    let delay: f64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM available_at - now())::float8 FROM outbox_events WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&wk)
    .await
    .unwrap();
    assert!(delay > 0.0, "available_at quedó en el futuro");

    expire(&wk, id).await;
    assert_eq!(run_once(&wk, &h, &c).await.unwrap(), Some(Processed::Retry));
    expire(&wk, id).await;
    assert_eq!(
        run_once(&wk, &h, &c).await.unwrap(),
        Some(Processed::Dead),
        "tercer intento agota el presupuesto"
    );

    let (state, attempts, err) = state_of(&wk, id).await;
    assert_eq!((state.as_str(), attempts), ("DEAD", 3));
    assert_eq!(err.as_deref(), Some("provider_timeout"));
    expire(&wk, id).await;
    assert_eq!(
        run_once(&wk, &h, &c).await.unwrap(),
        None,
        "un DEAD no se reclama solo"
    );
    assert_eq!(h.runs(), 3);
    let outcomes: Vec<String> =
        sqlx::query_scalar("SELECT outcome FROM job_attempts WHERE event_id = $1 ORDER BY attempt")
            .bind(id)
            .fetch_all(&wk)
            .await
            .unwrap();
    assert_eq!(outcomes, ["TRANSIENT", "TRANSIENT", "TRANSIENT"]);
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn permanent_goes_dead_and_ambiguous_needs_review_without_retry() {
    let (rt, wk) = (runtime().await, worker().await);
    let (tp, ta) = (unique_type(), unique_type());
    let idp = enqueue_one(&rt, &tp, serde_json::json!({})).await;
    let ida = enqueue_one(&rt, &ta, serde_json::json!({})).await;
    let hp = Probe::new(&tp, || HandlerOutcome::Fail(Failure::permanent("rejected")));
    let ha = Probe::new(&ta, || {
        HandlerOutcome::Fail(Failure::ambiguous("outcome_unknown"))
    });
    let c = cfg("w", 5);
    assert_eq!(run_once(&wk, &hp, &c).await.unwrap(), Some(Processed::Dead));
    assert_eq!(
        run_once(&wk, &ha, &c).await.unwrap(),
        Some(Processed::NeedsReview)
    );
    assert_eq!(state_of(&wk, idp).await.0, "DEAD");
    assert_eq!(state_of(&wk, ida).await.0, "NEEDS_REVIEW");
    expire(&wk, idp).await;
    expire(&wk, ida).await;
    assert_eq!(run_once(&wk, &hp, &c).await.unwrap(), None);
    assert_eq!(
        run_once(&wk, &ha, &c).await.unwrap(),
        None,
        "resultado ambiguo no se reintenta a ciegas"
    );
    assert_eq!((hp.runs(), ha.runs()), (1, 1));
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn retry_after_from_the_provider_is_respected() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;
    let types = [t.as_str()];
    let ev = claim(&wk, &params(&types, "w", 30))
        .await
        .unwrap()
        .remove(0);
    let failure = Failure::transient("rate_limited").with_retry_after(Duration::from_secs(120));
    let policy = RetryPolicy {
        max_attempts: 5,
        base: Duration::from_secs(1),
        cap: Duration::from_secs(5),
    };
    assert_eq!(
        fail_with_jitter(&wk, &ev, &failure, &policy, 0.5)
            .await
            .unwrap(),
        FailOutcome::Retry
    );
    let delay: f64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM available_at - now())::float8 FROM outbox_events WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&wk)
    .await
    .unwrap();
    assert!(
        delay > 100.0,
        "no se reintenta antes del Retry-After del proveedor (delay={delay})"
    );
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn replay_does_not_repeat_effects_of_a_finished_consumer_and_resets_the_budget() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;
    let h = Probe::new(&t, || HandlerOutcome::Done);
    let c = cfg("w", 3);
    assert_eq!(run_once(&wk, &h, &c).await.unwrap(), Some(Processed::Done));
    assert_eq!(h.runs(), 1);

    // Un replay (o un callback duplicado) de un evento ya procesado no repite el efecto.
    assert!(replay(&wk, id).await.unwrap());
    assert_eq!(
        run_once(&wk, &h, &c).await.unwrap(),
        Some(Processed::Duplicate)
    );
    assert_eq!(
        h.runs(),
        1,
        "la deduplicación durable evitó volver a ejecutar el handler"
    );
    assert_eq!(state_of(&wk, id).await.0, "DONE");

    // Un DEAD reanudado con replay recibe presupuesto nuevo (attempts sigue creciendo).
    let t2 = unique_type();
    let id2 = enqueue_one(&rt, &t2, serde_json::json!({})).await;
    let bad = Probe::new(&t2, || HandlerOutcome::Fail(Failure::permanent("bad")));
    assert_eq!(
        run_once(&wk, &bad, &c).await.unwrap(),
        Some(Processed::Dead)
    );
    assert!(replay(&wk, id2).await.unwrap());
    assert!(
        !replay(&wk, id2).await.unwrap(),
        "solo se reencola desde DEAD/NEEDS_REVIEW/DONE"
    );
    let good = Probe::new(&t2, || HandlerOutcome::Done);
    assert_eq!(
        run_once(&wk, &good, &c).await.unwrap(),
        Some(Processed::Done)
    );
    let (state, attempts, _) = state_of(&wk, id2).await;
    assert_eq!((state.as_str(), attempts), ("DONE", 2));
    assert!(
        !replay(&wk, Uuid::new_v4()).await.unwrap(),
        "id inexistente"
    );
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn handler_timeout_is_a_transient_failure() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;
    let mut h = Probe::new(&t, || HandlerOutcome::Done);
    h.sleep = Duration::from_secs(5);
    let mut c = cfg("w", 3);
    c.lease = Duration::from_secs(3);
    c.handler_timeout = Duration::from_millis(500);
    assert_eq!(run_once(&wk, &h, &c).await.unwrap(), Some(Processed::Retry));
    let (state, _, err) = state_of(&wk, id).await;
    assert_eq!(state, "RETRY");
    assert_eq!(err.as_deref(), Some("handler_timeout"));
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn a_worker_that_lost_its_lease_while_running_abandons_without_acking() {
    let (rt, wk) = (runtime().await, worker().await);
    let t = unique_type();
    let id = enqueue_one(&rt, &t, serde_json::json!({})).await;
    let mut h = Probe::new(&t, || HandlerOutcome::Done);
    h.sleep = Duration::from_secs(4);
    let mut c = cfg("worker-a", 5);
    c.lease = Duration::from_secs(3); // heartbeat cada 1 s
    c.handler_timeout = Duration::from_millis(2900);

    let running = tokio::spawn({
        let (wk, c) = (wk.clone(), c.clone());
        async move { run_once(&wk, &h, &c).await.unwrap() }
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    expire(&wk, id).await;
    let types = [t.as_str()];
    let b = claim(&wk, &params(&types, "worker-b", 60))
        .await
        .unwrap()
        .remove(0);

    assert_eq!(running.await.unwrap(), Some(Processed::LeaseLost));
    let token: Option<Uuid> =
        sqlx::query_scalar("SELECT lease_token FROM outbox_events WHERE id = $1")
            .bind(id)
            .fetch_one(&wk)
            .await
            .unwrap();
    assert_eq!(token, Some(b.lease_token), "worker-b conserva el lease");
    assert_eq!(state_of(&wk, id).await.0, "LEASED");
}
