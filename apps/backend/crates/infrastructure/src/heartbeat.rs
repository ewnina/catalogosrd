//! Latido de workers en PostgreSQL (`worker_heartbeats`). La hora la pone siempre la BD (`now()`).
//! Redis no interviene: el estado de vida de un worker no puede depender de una caché descartable.

use sqlx::PgPool;

/// Registra o renueva el latido del worker. La primera vez fija `started_at`.
pub async fn beat(pool: &PgPool, worker_id: &str, version: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO worker_heartbeats (worker_id, version) VALUES ($1, $2) \
         ON CONFLICT (worker_id) DO UPDATE SET last_seen = now(), version = EXCLUDED.version",
    )
    .bind(worker_id)
    .bind(version)
    .execute(pool)
    .await
    .map(|_| ())
}

/// Marca al worker como detenido (su latido deja de contar de inmediato, sin esperar a que expire la ventana).
pub async fn retire(pool: &PgPool, worker_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE worker_heartbeats SET last_seen = 'epoch' WHERE worker_id = $1")
        .bind(worker_id)
        .execute(pool)
        .await
        .map(|_| ())
}

/// Workers con latido dentro de los últimos `window_secs` segundos.
pub async fn alive_count(pool: &PgPool, window_secs: f64) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM worker_heartbeats WHERE last_seen > now() - make_interval(secs => $1)",
    )
    .bind(window_secs)
    .fetch_one(pool)
    .await
}
