//! Outbox durable sobre PostgreSQL (docs/09): `PENDING -> LEASED -> DONE | RETRY | DEAD | NEEDS_REVIEW`.
//!
//! - Entrega *at-least-once*: nunca se asume exactly-once; los handlers deben ser idempotentes.
//! - Claim atómico con `FOR UPDATE SKIP LOCKED` en una transacción corta; el I/O del handler ocurre
//!   FUERA de cualquier transacción.
//! - Lease con token: ack/fail/heartbeat comparan el token; si el lease expiró y otro worker reclamó,
//!   el ack del primero se rechaza (`LeaseLost`).
//! - Deduplicación durable por consumidor en `processed_events`.
//! - Los motivos de fallo son códigos `&'static str`: no pueden transportar PII ni secretos.

use sqlx::{PgExecutor, PgPool, Row};
use std::fmt;
use std::future::Future;
use std::time::Duration;
use uuid::Uuid;

/// El payload del outbox es mínimo (ids y versiones), nunca PII ni secretos.
pub const MAX_PAYLOAD_BYTES: usize = 4096;

#[derive(Debug)]
pub enum OutboxError {
    Invalid(&'static str),
    Database(sqlx::Error),
}

impl fmt::Display for OutboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(why) => write!(f, "evento de outbox inválido: {why}"),
            Self::Database(_) => f.write_str("error de base de datos en outbox"),
        }
    }
}

impl std::error::Error for OutboxError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(e) => Some(e),
            Self::Invalid(_) => None,
        }
    }
}

impl From<sqlx::Error> for OutboxError {
    fn from(e: sqlx::Error) -> Self {
        Self::Database(e)
    }
}

// ---------------------------------------------------------------------------------------------
// Encolado (lo usan API y worker dentro de la transacción de dominio)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct NewEvent {
    pub tenant_id: Option<Uuid>,
    pub event_type: String,
    pub aggregate_id: Option<Uuid>,
    pub event_version: i32,
    pub payload: serde_json::Value,
    pub idempotency_key: String,
}

impl NewEvent {
    pub fn new(event_type: impl Into<String>, idempotency_key: impl Into<String>) -> Self {
        Self {
            tenant_id: None,
            event_type: event_type.into(),
            aggregate_id: None,
            event_version: 1,
            payload: serde_json::json!({}),
            idempotency_key: idempotency_key.into(),
        }
    }

    pub fn validate(&self) -> Result<(), OutboxError> {
        let len = |s: &str| s.chars().count();
        if !(1..=100).contains(&len(&self.event_type)) {
            return Err(OutboxError::Invalid(
                "event_type debe tener 1..=100 caracteres",
            ));
        }
        if !(1..=200).contains(&len(&self.idempotency_key)) {
            return Err(OutboxError::Invalid(
                "idempotency_key debe tener 1..=200 caracteres",
            ));
        }
        if self.event_version < 1 {
            return Err(OutboxError::Invalid("event_version debe ser positivo"));
        }
        if !self.payload.is_object() {
            return Err(OutboxError::Invalid("payload debe ser un objeto JSON"));
        }
        if self.payload.to_string().len() > MAX_PAYLOAD_BYTES {
            return Err(OutboxError::Invalid(
                "payload excede el tamaño mínimo permitido",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enqueued {
    Inserted,
    /// Ya existía un evento con la misma `idempotency_key`; no se creó otro.
    Duplicate,
}

/// Inserta el evento. Idempotente por `idempotency_key`. Pensado para ejecutarse en la MISMA
/// transacción que la mutación de dominio (pasar `&mut *tx`). `app_runtime` solo tiene INSERT, por eso
/// no se usa `RETURNING` ni `ON CONFLICT (columna)`: ambos exigirían SELECT. `ON CONFLICT DO NOTHING`
/// sin objetivo basta y la unicidad la impone el índice de `idempotency_key`.
pub async fn enqueue<'e, E: PgExecutor<'e>>(
    executor: E,
    event: &NewEvent,
) -> Result<Enqueued, OutboxError> {
    event.validate()?;
    let done = sqlx::query(
        "INSERT INTO outbox_events (tenant_id, event_type, aggregate_id, event_version, payload, idempotency_key)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT DO NOTHING",
    )
    .bind(event.tenant_id)
    .bind(&event.event_type)
    .bind(event.aggregate_id)
    .bind(event.event_version)
    .bind(&event.payload)
    .bind(&event.idempotency_key)
    .execute(executor)
    .await?;
    Ok(if done.rows_affected() == 1 {
        Enqueued::Inserted
    } else {
        Enqueued::Duplicate
    })
}

// ---------------------------------------------------------------------------------------------
// Reintentos
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct RetryPolicy {
    /// Intentos máximos por ronda (una ronda se reinicia con `replay`).
    pub max_attempts: i32,
    pub base: Duration,
    pub cap: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            base: Duration::from_secs(5),
            cap: Duration::from_secs(15 * 60),
        }
    }
}

impl RetryPolicy {
    /// Backoff exponencial con jitter. `jitter` en `[0, 1]`: el resultado queda entre 50 % y 100 %
    /// del valor exponencial (acotado por `cap`). `round_attempt` empieza en 1.
    pub fn backoff(&self, round_attempt: i32, jitter: f64) -> Duration {
        let exp = round_attempt.saturating_sub(1).clamp(0, 30) as u32;
        let raw = self.base.saturating_mul(1u32 << exp.min(30));
        let capped = raw.min(self.cap);
        capped.mul_f64(0.5 + 0.5 * jitter.clamp(0.0, 1.0))
    }
}

fn random_unit() -> f64 {
    (Uuid::new_v4().as_u128() >> 75) as f64 / (1u64 << 53) as f64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    /// Timeout, 429, 5xx: se reintenta con backoff.
    Transient,
    /// Inválido/rechazado/sin autorización: no se reintenta (DEAD).
    Permanent,
    /// Resultado externo incierto: no se reintenta a ciegas; requiere conciliar (NEEDS_REVIEW).
    Ambiguous,
}

#[derive(Debug, Clone, Copy)]
pub struct Failure {
    pub kind: FailureKind,
    /// Código estático (p. ej. `"provider_timeout"`). Nunca texto libre del proveedor.
    pub code: &'static str,
    /// Respeta `Retry-After` del proveedor: el reintento no ocurre antes.
    pub retry_after: Option<Duration>,
}

impl Failure {
    pub fn transient(code: &'static str) -> Self {
        Self {
            kind: FailureKind::Transient,
            code,
            retry_after: None,
        }
    }
    pub fn permanent(code: &'static str) -> Self {
        Self {
            kind: FailureKind::Permanent,
            code,
            retry_after: None,
        }
    }
    pub fn ambiguous(code: &'static str) -> Self {
        Self {
            kind: FailureKind::Ambiguous,
            code,
            retry_after: None,
        }
    }
    pub fn with_retry_after(mut self, after: Duration) -> Self {
        self.retry_after = Some(after);
        self
    }
}

// ---------------------------------------------------------------------------------------------
// Claim / lease
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ClaimedEvent {
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub event_type: String,
    pub aggregate_id: Option<Uuid>,
    pub event_version: i32,
    pub payload: serde_json::Value,
    /// Número de intento global (el de `job_attempts`).
    pub attempt: i32,
    /// Intento dentro de la ronda actual (1 = primero tras encolar o tras un replay).
    pub round_attempt: i32,
    pub lease_token: Uuid,
}

#[derive(Debug, Clone)]
pub struct ClaimParams<'a> {
    pub worker_id: &'a str,
    /// Solo se reclaman estos tipos; los demás quedan intactos (p. ej. jobs sin habilitar).
    pub event_types: &'a [&'a str],
    pub limit: i64,
    pub lease: Duration,
    pub max_attempts: i32,
}

/// Reclama hasta `limit` eventos listos: `PENDING`/`RETRY` con `available_at` vencido, y `LEASED` con
/// lease expirado (worker caído). Un evento cuyo lease expiró con el presupuesto agotado pasa a `DEAD`.
pub async fn claim(pool: &PgPool, p: &ClaimParams<'_>) -> Result<Vec<ClaimedEvent>, OutboxError> {
    let types: Vec<String> = p.event_types.iter().map(|t| (*t).to_owned()).collect();
    let lease_secs = p.lease.as_secs_f64();
    let mut tx = pool.begin().await?;

    let rows = sqlx::query(
        "SELECT id, tenant_id, event_type, aggregate_id, event_version, payload, state, attempts, attempts_base
           FROM outbox_events
          WHERE event_type = ANY($1)
            AND ((state IN ('PENDING', 'RETRY') AND available_at <= now())
              OR (state = 'LEASED' AND lease_until < now()))
          ORDER BY available_at
          LIMIT $2
          FOR UPDATE SKIP LOCKED",
    )
    .bind(&types)
    .bind(p.limit.clamp(1, 100))
    .fetch_all(&mut *tx)
    .await?;

    let mut claimed = Vec::with_capacity(rows.len());
    for row in rows {
        let id: Uuid = row.try_get("id")?;
        let state: String = row.try_get("state")?;
        let attempts: i32 = row.try_get("attempts")?;
        let base: i32 = row.try_get("attempts_base")?;

        if state == "LEASED" {
            // El worker anterior no terminó: su intento queda como perdido.
            sqlx::query(
                "UPDATE job_attempts SET finished_at = now(), outcome = 'LEASE_LOST', error_redacted = 'lease_expired'
                  WHERE event_id = $1 AND finished_at IS NULL",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
        }

        if attempts - base >= p.max_attempts {
            sqlx::query(
                "UPDATE outbox_events
                    SET state = 'DEAD', lease_token = NULL, lease_until = NULL,
                        last_error_redacted = 'lease_expired_attempts_exhausted', updated_at = now()
                  WHERE id = $1",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
            continue;
        }

        let token = Uuid::new_v4();
        let attempt = attempts + 1;
        sqlx::query(
            "UPDATE outbox_events
                SET state = 'LEASED', attempts = $2, lease_token = $3,
                    lease_until = now() + make_interval(secs => $4), updated_at = now()
              WHERE id = $1",
        )
        .bind(id)
        .bind(attempt)
        .bind(token)
        .bind(lease_secs)
        .execute(&mut *tx)
        .await?;
        sqlx::query("INSERT INTO job_attempts (event_id, attempt, worker_id) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(attempt)
            .bind(p.worker_id)
            .execute(&mut *tx)
            .await?;

        claimed.push(ClaimedEvent {
            id,
            tenant_id: row.try_get("tenant_id")?,
            event_type: row.try_get("event_type")?,
            aggregate_id: row.try_get("aggregate_id")?,
            event_version: row.try_get("event_version")?,
            payload: row.try_get("payload")?,
            attempt,
            round_attempt: attempt - base,
            lease_token: token,
        });
    }

    tx.commit().await?;
    Ok(claimed)
}

/// Extiende el lease. `false` si el token ya no es el vigente (otro worker reclamó).
pub async fn heartbeat(
    pool: &PgPool,
    event: &ClaimedEvent,
    lease: Duration,
) -> Result<bool, OutboxError> {
    let done = sqlx::query(
        "UPDATE outbox_events
            SET lease_until = now() + make_interval(secs => $3), updated_at = now()
          WHERE id = $1 AND state = 'LEASED' AND lease_token = $2",
    )
    .bind(event.id)
    .bind(event.lease_token)
    .bind(lease.as_secs_f64())
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ack {
    Done,
    /// El lease ya no es nuestro: no se escribe nada.
    LeaseLost,
}

/// Marca `DONE` y registra la deduplicación durable del consumidor, en una sola transacción.
pub async fn complete(
    pool: &PgPool,
    event: &ClaimedEvent,
    consumer: &str,
) -> Result<Ack, OutboxError> {
    let mut tx = pool.begin().await?;
    let done = sqlx::query(
        "UPDATE outbox_events
            SET state = 'DONE', lease_token = NULL, lease_until = NULL,
                last_error_redacted = NULL, updated_at = now()
          WHERE id = $1 AND state = 'LEASED' AND lease_token = $2",
    )
    .bind(event.id)
    .bind(event.lease_token)
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() != 1 {
        tx.rollback().await?;
        return Ok(Ack::LeaseLost);
    }
    sqlx::query(
        "INSERT INTO processed_events (consumer, event_id) VALUES ($1, $2)
         ON CONFLICT (consumer, event_id) DO NOTHING",
    )
    .bind(consumer)
    .bind(event.id)
    .execute(&mut *tx)
    .await?;
    close_attempt(&mut tx, event, "SUCCESS", None).await?;
    tx.commit().await?;
    Ok(Ack::Done)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailOutcome {
    Retry,
    Dead,
    NeedsReview,
    LeaseLost,
}

/// Registra un fallo y decide el siguiente estado según la clasificación y el presupuesto.
pub async fn fail(
    pool: &PgPool,
    event: &ClaimedEvent,
    failure: &Failure,
    policy: &RetryPolicy,
) -> Result<FailOutcome, OutboxError> {
    fail_with_jitter(pool, event, failure, policy, random_unit()).await
}

pub async fn fail_with_jitter(
    pool: &PgPool,
    event: &ClaimedEvent,
    failure: &Failure,
    policy: &RetryPolicy,
    jitter: f64,
) -> Result<FailOutcome, OutboxError> {
    let (state, outcome, result) = match failure.kind {
        FailureKind::Permanent => ("DEAD", "PERMANENT", FailOutcome::Dead),
        FailureKind::Ambiguous => ("NEEDS_REVIEW", "AMBIGUOUS", FailOutcome::NeedsReview),
        FailureKind::Transient if event.round_attempt >= policy.max_attempts => {
            ("DEAD", "TRANSIENT", FailOutcome::Dead)
        }
        FailureKind::Transient => ("RETRY", "TRANSIENT", FailOutcome::Retry),
    };
    let delay = policy
        .backoff(event.round_attempt, jitter)
        .max(failure.retry_after.unwrap_or_default());

    let mut tx = pool.begin().await?;
    let done = sqlx::query(
        "UPDATE outbox_events
            SET state = $3, lease_token = NULL, lease_until = NULL,
                available_at = now() + make_interval(secs => $4),
                last_error_redacted = $5, updated_at = now()
          WHERE id = $1 AND state = 'LEASED' AND lease_token = $2",
    )
    .bind(event.id)
    .bind(event.lease_token)
    .bind(state)
    .bind(delay.as_secs_f64())
    .bind(failure.code)
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() != 1 {
        tx.rollback().await?;
        return Ok(FailOutcome::LeaseLost);
    }
    close_attempt(&mut tx, event, outcome, Some(failure.code)).await?;
    tx.commit().await?;
    Ok(result)
}

async fn close_attempt(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: &ClaimedEvent,
    outcome: &str,
    error: Option<&str>,
) -> Result<(), OutboxError> {
    sqlx::query(
        "UPDATE job_attempts SET finished_at = now(), outcome = $3, error_redacted = $4
          WHERE event_id = $1 AND attempt = $2 AND finished_at IS NULL",
    )
    .bind(event.id)
    .bind(event.attempt)
    .bind(outcome)
    .bind(error)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn is_processed(
    pool: &PgPool,
    consumer: &str,
    event_id: Uuid,
) -> Result<bool, OutboxError> {
    Ok(sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM processed_events WHERE consumer = $1 AND event_id = $2)",
    )
    .bind(consumer)
    .bind(event_id)
    .fetch_one(pool)
    .await?)
}

/// Vuelve a encolar un evento `DEAD`, `NEEDS_REVIEW` o `DONE` con presupuesto de reintentos nuevo.
/// La autorización de quién puede pedir un replay (superadmin, con auditoría) llega en P02/P05; esta
/// función es solo el mecanismo. La deduplicación de `processed_events` evita repetir efectos de un
/// consumidor que ya terminó; un handler con efectos fiscales o de pago debe consultar el estado
/// remoto antes de reintentar (docs/09), nunca reemitir a ciegas.
pub async fn replay(pool: &PgPool, event_id: Uuid) -> Result<bool, OutboxError> {
    let done = sqlx::query(
        "UPDATE outbox_events
            SET state = 'PENDING', available_at = now(), attempts_base = attempts,
                lease_token = NULL, lease_until = NULL, last_error_redacted = NULL, updated_at = now()
          WHERE id = $1 AND state IN ('DEAD', 'NEEDS_REVIEW', 'DONE')",
    )
    .bind(event_id)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

// ---------------------------------------------------------------------------------------------
// Runner
// ---------------------------------------------------------------------------------------------

#[derive(Debug)]
pub enum HandlerOutcome {
    Done,
    Fail(Failure),
}

/// Un consumidor de eventos. `handle` debe ser idempotente: puede ejecutarse más de una vez.
pub trait Handler: Send + Sync {
    /// Nombre estable del consumidor (clave de deduplicación).
    fn consumer(&self) -> &'static str;
    fn event_types(&self) -> &[&'static str];
    fn handle(&self, event: &ClaimedEvent) -> impl Future<Output = HandlerOutcome> + Send;
}

#[derive(Debug, Clone)]
pub struct RunnerConfig {
    pub worker_id: String,
    pub lease: Duration,
    pub handler_timeout: Duration,
    pub retry: RetryPolicy,
}

impl RunnerConfig {
    pub fn validate(&self) -> Result<(), OutboxError> {
        if self.handler_timeout >= self.lease {
            return Err(OutboxError::Invalid(
                "handler_timeout debe ser menor que lease",
            ));
        }
        if self.retry.max_attempts < 1 {
            return Err(OutboxError::Invalid("max_attempts debe ser >= 1"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Processed {
    Done,
    /// Ya estaba en `processed_events`: se confirmó sin ejecutar el handler.
    Duplicate,
    Retry,
    Dead,
    NeedsReview,
    LeaseLost,
}

enum Exec {
    Finished(HandlerOutcome),
    Timeout,
    LeaseLost,
}

/// Reclama UN evento de los tipos del handler y lo procesa. `None` si no hay trabajo listo.
pub async fn run_once<H: Handler>(
    pool: &PgPool,
    handler: &H,
    cfg: &RunnerConfig,
) -> Result<Option<Processed>, OutboxError> {
    cfg.validate()?;
    let params = ClaimParams {
        worker_id: &cfg.worker_id,
        event_types: handler.event_types(),
        limit: 1,
        lease: cfg.lease,
        max_attempts: cfg.retry.max_attempts,
    };
    let Some(event) = claim(pool, &params).await?.into_iter().next() else {
        return Ok(None);
    };
    Ok(Some(process(pool, handler, cfg, &event).await?))
}

async fn process<H: Handler>(
    pool: &PgPool,
    handler: &H,
    cfg: &RunnerConfig,
    event: &ClaimedEvent,
) -> Result<Processed, OutboxError> {
    let consumer = handler.consumer();

    if is_processed(pool, consumer, event.id).await? {
        tracing::info!(event_id = %event.id, event_type = %event.event_type, "evento ya procesado; se confirma sin ejecutar");
        return Ok(match complete(pool, event, consumer).await? {
            Ack::Done => Processed::Duplicate,
            Ack::LeaseLost => Processed::LeaseLost,
        });
    }

    let outcome = match execute(pool, handler, cfg, event).await {
        Exec::LeaseLost => {
            tracing::warn!(event_id = %event.id, "lease perdido durante la ejecución; se abandona");
            return Ok(Processed::LeaseLost);
        }
        Exec::Timeout => HandlerOutcome::Fail(Failure::transient("handler_timeout")),
        Exec::Finished(o) => o,
    };

    match outcome {
        HandlerOutcome::Done => Ok(match complete(pool, event, consumer).await? {
            Ack::Done => Processed::Done,
            Ack::LeaseLost => Processed::LeaseLost,
        }),
        HandlerOutcome::Fail(failure) => {
            tracing::warn!(event_id = %event.id, event_type = %event.event_type, attempt = event.attempt, code = failure.code, "handler falló");
            Ok(match fail(pool, event, &failure, &cfg.retry).await? {
                FailOutcome::Retry => Processed::Retry,
                FailOutcome::Dead => Processed::Dead,
                FailOutcome::NeedsReview => Processed::NeedsReview,
                FailOutcome::LeaseLost => Processed::LeaseLost,
            })
        }
    }
}

/// Ejecuta el handler con timeout y heartbeat de lease (cada tercio del lease).
async fn execute<H: Handler>(
    pool: &PgPool,
    handler: &H,
    cfg: &RunnerConfig,
    event: &ClaimedEvent,
) -> Exec {
    let work = handler.handle(event);
    tokio::pin!(work);
    let deadline = tokio::time::sleep(cfg.handler_timeout);
    tokio::pin!(deadline);
    let mut beat = tokio::time::interval(cfg.lease / 3);
    beat.tick().await; // el primer tick es inmediato

    loop {
        tokio::select! {
            out = &mut work => return Exec::Finished(out),
            () = &mut deadline => return Exec::Timeout,
            _ = beat.tick() => match heartbeat(pool, event, cfg.lease).await {
                Ok(true) => {}
                Ok(false) => return Exec::LeaseLost,
                // Fallo transitorio de BD: se sigue; si el lease vence de verdad, el ack se rechaza.
                Err(_) => tracing::warn!(event_id = %event.id, "heartbeat falló"),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> RetryPolicy {
        RetryPolicy {
            max_attempts: 5,
            base: Duration::from_secs(10),
            cap: Duration::from_secs(60),
        }
    }

    #[test]
    fn backoff_is_exponential_capped_and_jittered() {
        let p = policy();
        assert_eq!(p.backoff(1, 1.0), Duration::from_secs(10));
        assert_eq!(p.backoff(2, 1.0), Duration::from_secs(20));
        assert_eq!(p.backoff(3, 1.0), Duration::from_secs(40));
        assert_eq!(p.backoff(4, 1.0), Duration::from_secs(60), "tope");
        assert_eq!(p.backoff(30, 1.0), Duration::from_secs(60), "sin desbordar");
        assert_eq!(
            p.backoff(1, 0.0),
            Duration::from_secs(5),
            "jitter mínimo = 50 %"
        );
        assert_eq!(p.backoff(1, 9.0), Duration::from_secs(10), "jitter acotado");
        assert_eq!(p.backoff(i32::MAX, 1.0), Duration::from_secs(60));
        assert_eq!(p.backoff(0, 1.0), Duration::from_secs(10));
    }

    #[test]
    fn random_unit_is_in_range() {
        for _ in 0..1000 {
            let u = random_unit();
            assert!((0.0..1.0).contains(&u));
        }
    }

    #[test]
    fn new_event_validation() {
        assert!(NewEvent::new("a.b", "k").validate().is_ok());
        assert!(NewEvent::new("", "k").validate().is_err());
        assert!(NewEvent::new("a", "").validate().is_err());
        assert!(NewEvent::new("x".repeat(101), "k").validate().is_err());
        assert!(NewEvent::new("a", "k".repeat(201)).validate().is_err());
        let mut e = NewEvent::new("a", "k");
        e.payload = serde_json::json!([1]);
        assert!(e.validate().is_err(), "payload debe ser objeto");
        e.payload = serde_json::json!({"x": "y".repeat(MAX_PAYLOAD_BYTES)});
        assert!(e.validate().is_err(), "payload mínimo");
        e.payload = serde_json::json!({});
        e.event_version = 0;
        assert!(e.validate().is_err());
    }

    #[test]
    fn runner_requires_timeout_below_lease() {
        let mut c = RunnerConfig {
            worker_id: "w".into(),
            lease: Duration::from_secs(30),
            handler_timeout: Duration::from_secs(30),
            retry: policy(),
        };
        assert!(c.validate().is_err());
        c.handler_timeout = Duration::from_secs(10);
        assert!(c.validate().is_ok());
    }
}
