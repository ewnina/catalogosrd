//! Utilidades de Redis (docs/09): claves con namespace, caché descartable y rate limit atómico.
//! Redis nunca es autoridad de dinero, stock, numeración fiscal ni jobs: PostgreSQL lo es.

pub mod cache;
pub mod keys;
pub mod rate;

use redis::aio::ConnectionManager;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

pub use cache::Cache;
pub use keys::{Key, KeyError};
pub use rate::{Decision, FailMode, RateLimiter, RateRule, hash_identifier};

/// Conexión perezosa y reconectable. Arrancar con Redis caído es válido (política degradada): cada
/// operación intenta conectar con un timeout corto y, si falla, informa indisponibilidad.
#[derive(Clone)]
pub struct RedisHandle {
    client: redis::Client,
    manager: Arc<Mutex<Option<ConnectionManager>>>,
    op_timeout: Duration,
}

impl RedisHandle {
    pub fn new(client: redis::Client, op_timeout: Duration) -> Self {
        Self {
            client,
            manager: Arc::new(Mutex::new(None)),
            op_timeout,
        }
    }

    pub fn open(url: &str, op_timeout: Duration) -> Result<Self, redis::RedisError> {
        Ok(Self::new(redis::Client::open(url)?, op_timeout))
    }

    pub(crate) fn op_timeout(&self) -> Duration {
        self.op_timeout
    }

    /// `None` si Redis no está disponible dentro del timeout.
    pub(crate) async fn conn(&self) -> Option<ConnectionManager> {
        let mut guard = self.manager.lock().await;
        if let Some(m) = guard.as_ref() {
            return Some(m.clone());
        }
        let connected =
            tokio::time::timeout(self.op_timeout, ConnectionManager::new(self.client.clone()))
                .await
                .ok()?
                .ok()?;
        *guard = Some(connected.clone());
        Some(connected)
    }
}
