//! Política con Redis CAÍDO (puerto 1: conexión rechazada). No necesita servicios: corre siempre.
//! La caché degrada a miss; el rate limit obedece `FailMode`; una regla inválida nunca permite.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use infrastructure::redisx::{
    Cache, Decision, FailMode, Key, RateLimiter, RateRule, RedisHandle, hash_identifier,
};
use std::time::Duration;
use uuid::Uuid;

const KEY: &[u8] = b"0123456789abcdef0123456789abcdef";

fn down() -> RedisHandle {
    RedisHandle::open("redis://127.0.0.1:1", Duration::from_millis(300)).unwrap()
}

fn rule(fail: FailMode) -> RateRule<'static> {
    RateRule {
        scope: "login",
        limit: 5,
        window: Duration::from_secs(60),
        fail,
    }
}

#[tokio::test]
async fn cache_is_a_miss_when_redis_is_down() {
    let cache = Cache::new(down(), Duration::from_secs(300));
    let key = Key::tenant(Uuid::new_v4(), &["pub", "p1"]).unwrap();
    assert_eq!(cache.get(&key).await, None);
    assert!(!cache.set(&key, b"v", Duration::from_secs(30)).await);
    assert!(!cache.delete(&key).await);
}

#[tokio::test]
async fn rate_limit_fails_closed_for_critical_routes() {
    let limiter = RateLimiter::new(down());
    let id = hash_identifier(KEY, "203.0.113.7").unwrap();
    assert_eq!(
        limiter.check(&rule(FailMode::Closed), &id).await,
        Decision::Unavailable
    );
}

#[tokio::test]
async fn rate_limit_fails_open_only_when_explicitly_chosen() {
    let limiter = RateLimiter::new(down());
    let id = hash_identifier(KEY, "203.0.113.7").unwrap();
    assert!(matches!(
        limiter.check(&rule(FailMode::Open), &id).await,
        Decision::Allow { .. }
    ));
}

#[tokio::test]
async fn invalid_rules_or_identifiers_never_allow() {
    let limiter = RateLimiter::new(down());
    // Identificador en claro (PII) o con caracteres de clave: se rechaza incluso con FailMode::Open.
    for raw in [
        "usuario@ejemplo.do",
        "203.0.113.7",
        "x:y",
        "*",
        "",
        "ABCDEF0123456789ABCD",
    ] {
        assert_eq!(
            limiter.check(&rule(FailMode::Open), raw).await,
            Decision::Unavailable,
            "identificador no hash: {raw:?}"
        );
    }
    let id = hash_identifier(KEY, "a").unwrap();
    let bad_scope = RateRule {
        scope: "Login:*",
        ..rule(FailMode::Open)
    };
    assert_eq!(limiter.check(&bad_scope, &id).await, Decision::Unavailable);
    let zero = RateRule {
        limit: 0,
        ..rule(FailMode::Open)
    };
    assert_eq!(limiter.check(&zero, &id).await, Decision::Unavailable);
}
