//! Estado compartido de la API: pool de PostgreSQL y cliente de Redis.

use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: redis::Client,
}
