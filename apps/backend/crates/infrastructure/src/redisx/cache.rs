//! Caché descartable. Cualquier fallo de Redis se comporta como *miss*: la caché nunca es la fuente de
//! verdad y su caída no debe romper la petición (cache-aside, docs/09). Sin borrado por patrón: solo
//! claves concretas (o claves con versión).

use super::{Key, RedisHandle};
use std::time::Duration;
use uuid::Uuid;

/// Valores grandes no se cachean en Redis (evita presión de memoria/eviction).
pub const MAX_VALUE_BYTES: usize = 256 * 1024;

#[derive(Clone)]
pub struct Cache {
    redis: RedisHandle,
    max_ttl: Duration,
}

impl Cache {
    pub fn new(redis: RedisHandle, max_ttl: Duration) -> Self {
        Self { redis, max_ttl }
    }

    /// `None` si no existe O si Redis no está disponible.
    pub async fn get(&self, key: &Key) -> Option<Vec<u8>> {
        let mut conn = self.redis.conn().await?;
        let mut cmd = redis::cmd("GET");
        cmd.arg(key.as_str());
        let query = cmd.query_async::<Option<Vec<u8>>>(&mut conn);
        match tokio::time::timeout(self.redis.op_timeout(), query).await {
            Ok(Ok(v)) => v,
            _ => {
                tracing::warn!("caché no disponible en get; se trata como miss");
                None
            }
        }
    }

    /// Guarda con TTL obligatorio (acotado a `max_ttl`, con jitter ±10 %). `false` si no se guardó.
    pub async fn set(&self, key: &Key, value: &[u8], ttl: Duration) -> bool {
        self.set_with_jitter(key, value, ttl, random_unit()).await
    }

    pub(crate) async fn set_with_jitter(
        &self,
        key: &Key,
        value: &[u8],
        ttl: Duration,
        jitter: f64,
    ) -> bool {
        if value.len() > MAX_VALUE_BYTES {
            return false;
        }
        let ttl_ms = effective_ttl(ttl, self.max_ttl, jitter).as_millis() as u64;
        let Some(mut conn) = self.redis.conn().await else {
            return false;
        };
        let mut cmd = redis::cmd("SET");
        cmd.arg(key.as_str()).arg(value).arg("PX").arg(ttl_ms);
        let query = cmd.query_async::<()>(&mut conn);
        match tokio::time::timeout(self.redis.op_timeout(), query).await {
            Ok(Ok(())) => true,
            _ => {
                tracing::warn!("caché no disponible en set");
                false
            }
        }
    }

    /// Borra UNA clave concreta. Si Redis falla, el TTL acotado limita la obsolescencia; las
    /// invalidaciones críticas usan claves versionadas o verifican en PostgreSQL.
    pub async fn delete(&self, key: &Key) -> bool {
        let Some(mut conn) = self.redis.conn().await else {
            return false;
        };
        let mut cmd = redis::cmd("DEL");
        cmd.arg(key.as_str());
        let query = cmd.query_async::<i64>(&mut conn);
        matches!(
            tokio::time::timeout(self.redis.op_timeout(), query).await,
            Ok(Ok(_))
        )
    }
}

/// TTL efectivo: mínimo 1 s, máximo `max_ttl`, con jitter de ±10 % (`jitter` en `[0, 1]`) y sin
/// superar nunca `max_ttl`.
pub(crate) fn effective_ttl(requested: Duration, max_ttl: Duration, jitter: f64) -> Duration {
    let base = requested.clamp(Duration::from_secs(1), max_ttl.max(Duration::from_secs(1)));
    let factor = 0.9 + 0.2 * jitter.clamp(0.0, 1.0);
    base.mul_f64(factor)
        .min(max_ttl.max(Duration::from_secs(1)))
}

fn random_unit() -> f64 {
    (Uuid::new_v4().as_u128() >> 75) as f64 / (1u64 << 53) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX: Duration = Duration::from_secs(300);

    #[test]
    fn ttl_is_clamped_and_jittered() {
        assert_eq!(
            effective_ttl(Duration::from_secs(100), MAX, 0.5),
            Duration::from_secs(100)
        );
        assert_eq!(
            effective_ttl(Duration::from_secs(100), MAX, 0.0),
            Duration::from_secs(90)
        );
        assert_eq!(
            effective_ttl(Duration::from_secs(100), MAX, 1.0),
            Duration::from_secs(110)
        );
        assert!(
            effective_ttl(Duration::from_secs(10_000), MAX, 1.0) <= MAX,
            "nunca supera el máximo"
        );
        assert!(
            effective_ttl(Duration::ZERO, MAX, 0.0) >= Duration::from_millis(900),
            "mínimo ~1 s"
        );
    }
}
