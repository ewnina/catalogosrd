//! Rate limit de ventana fija con script Lua atómico. El identificador se pasa SIEMPRE como HMAC
//! (nunca IP/correo/usuario en claro). La política ante la caída de Redis la elige el llamador:
//! `FailMode::Closed` (auth y rutas críticas: se deniega) o `FailMode::Open` (rutas no críticas).

use super::{Key, RedisHandle};
use hmac::{Hmac, KeyInit, Mac};
use redis::Script;
use sha2::Sha256;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SCRIPT: &str = r"
local c = redis.call('INCR', KEYS[1])
if c == 1 then redis.call('PEXPIRE', KEYS[1], ARGV[1]) end
local ttl = redis.call('PTTL', KEYS[1])
if ttl < 0 then redis.call('PEXPIRE', KEYS[1], ARGV[1]); ttl = tonumber(ARGV[1]) end
return {c, ttl}
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailMode {
    /// Redis no disponible => `Decision::Unavailable` (el llamador responde 503/deniega).
    Closed,
    /// Redis no disponible => `Decision::Allow`.
    Open,
}

#[derive(Debug, Clone, Copy)]
pub struct RateRule<'a> {
    /// Nombre estable del límite (`login`, `public_catalog`, ...): `a-z 0-9 _ - .`.
    pub scope: &'a str,
    pub limit: u32,
    pub window: Duration,
    pub fail: FailMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow {
        remaining: u32,
    },
    Limited {
        retry_after: Duration,
    },
    /// Solo con `FailMode::Closed` y Redis caído, o con una regla/identificador inválido.
    Unavailable,
}

#[derive(Clone)]
pub struct RateLimiter {
    redis: RedisHandle,
    script: std::sync::Arc<Script>,
}

impl RateLimiter {
    pub fn new(redis: RedisHandle) -> Self {
        Self {
            redis,
            script: std::sync::Arc::new(Script::new(SCRIPT)),
        }
    }

    pub async fn check(&self, rule: &RateRule<'_>, identifier_hmac: &str) -> Decision {
        self.check_at(rule, identifier_hmac, SystemTime::now())
            .await
    }

    pub(crate) async fn check_at(
        &self,
        rule: &RateRule<'_>,
        identifier_hmac: &str,
        now: SystemTime,
    ) -> Decision {
        let window_ms = rule.window.as_millis().clamp(1, u128::from(u64::MAX)) as u64;
        let now_ms = now
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        // El identificador debe ser un digest hexadecimal: bloquea PII en claro y la inyección de clave.
        let id_ok = (16..=128).contains(&identifier_hmac.len())
            && identifier_hmac
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let key = Key::rate(rule.scope, identifier_hmac, now_ms / window_ms);
        let (true, Ok(key)) = (id_ok && rule.limit > 0, key) else {
            // Configuración inválida: nunca se permite en silencio.
            return Decision::Unavailable;
        };

        let Some(mut conn) = self.redis.conn().await else {
            return self.unavailable(rule);
        };
        let mut invocation = self.script.key(key.as_str());
        invocation.arg(window_ms);
        let call = invocation.invoke_async::<(i64, i64)>(&mut conn);
        match tokio::time::timeout(self.redis.op_timeout(), call).await {
            Ok(Ok((count, ttl_ms))) => {
                if count <= i64::from(rule.limit) {
                    Decision::Allow {
                        remaining: (i64::from(rule.limit) - count) as u32,
                    }
                } else {
                    Decision::Limited {
                        retry_after: Duration::from_millis(ttl_ms.max(0) as u64),
                    }
                }
            }
            _ => self.unavailable(rule),
        }
    }

    fn unavailable(&self, rule: &RateRule<'_>) -> Decision {
        tracing::warn!(scope = rule.scope, "rate limit sin Redis");
        match rule.fail {
            FailMode::Closed => Decision::Unavailable,
            FailMode::Open => Decision::Allow { remaining: 0 },
        }
    }
}

/// HMAC-SHA256 en hex del identificador (IP, correo, usuario). La clave (>= 32 bytes) viene de la
/// configuración por ambiente; `None` si es demasiado corta.
pub fn hash_identifier(hmac_key: &[u8], raw: &str) -> Option<String> {
    if hmac_key.len() < 32 {
        return None;
    }
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(hmac_key).ok()?;
    mac.update(raw.as_bytes());
    let bytes = mac.finalize().into_bytes();
    Some(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &[u8] = b"0123456789abcdef0123456789abcdef";

    #[test]
    fn hash_is_stable_hex_and_does_not_contain_the_input() {
        let a = hash_identifier(KEY, "203.0.113.7").unwrap();
        assert_eq!(a, hash_identifier(KEY, "203.0.113.7").unwrap());
        assert_ne!(a, hash_identifier(KEY, "203.0.113.8").unwrap());
        assert_eq!(a.len(), 64);
        assert!(
            a.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        );
        assert!(!a.contains("203"));
        assert_ne!(
            a,
            hash_identifier(b"fedcba9876543210fedcba9876543210", "203.0.113.7").unwrap()
        );
    }

    #[test]
    fn short_keys_are_rejected() {
        assert!(hash_identifier(b"corta", "x").is_none());
    }
}
