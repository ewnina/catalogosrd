//! Caché y rate limit contra Redis REAL y desechable (con contraseña). `scripts/it.sh` exporta
//! TEST_REDIS_URL. Cada prueba usa tenants/identificadores únicos para poder correr en paralelo.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use infrastructure::redisx::{
    Cache, Decision, FailMode, Key, RateLimiter, RateRule, RedisHandle, hash_identifier,
};
use std::time::Duration;
use uuid::Uuid;

const HMAC_KEY: &[u8] = b"0123456789abcdef0123456789abcdef";

fn handle() -> RedisHandle {
    let url = std::env::var("TEST_REDIS_URL").expect("falta TEST_REDIS_URL; ejecuta scripts/it.sh");
    RedisHandle::open(&url, Duration::from_secs(2)).unwrap()
}

fn unique_id() -> String {
    hash_identifier(HMAC_KEY, &Uuid::new_v4().to_string()).unwrap()
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn cache_roundtrip_ttl_and_delete() {
    let cache = Cache::new(handle(), Duration::from_secs(300));
    let key = Key::tenant(Uuid::new_v4(), &["pub", "p1", "item", "zapato"]).unwrap();
    assert_eq!(cache.get(&key).await, None);
    assert!(cache.set(&key, b"{\"n\":1}", Duration::from_secs(60)).await);
    assert_eq!(cache.get(&key).await.as_deref(), Some(&b"{\"n\":1}"[..]));
    assert!(cache.delete(&key).await);
    assert_eq!(cache.get(&key).await, None);

    // Siempre con TTL: nunca queda una clave inmortal.
    assert!(cache.set(&key, b"x", Duration::from_secs(60)).await);
    let client = redis::Client::open(std::env::var("TEST_REDIS_URL").unwrap()).unwrap();
    let mut conn = client.get_multiplexed_async_connection().await.unwrap();
    let pttl: i64 = redis::cmd("PTTL")
        .arg(key.as_str())
        .query_async(&mut conn)
        .await
        .unwrap();
    assert!((1..=70_000).contains(&pttl), "pttl={pttl}");

    // Y expira de verdad.
    let short = Key::tenant(Uuid::new_v4(), &["short"]).unwrap();
    assert!(cache.set(&short, b"x", Duration::from_secs(1)).await);
    tokio::time::sleep(Duration::from_millis(1400)).await;
    assert_eq!(cache.get(&short).await, None);
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn cache_is_isolated_between_tenants_and_enforces_limits() {
    let cache = Cache::new(handle(), Duration::from_secs(300));
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    let ka = Key::tenant(a, &["media", "search", "abc123"]).unwrap();
    let kb = Key::tenant(b, &["media", "search", "abc123"]).unwrap();
    assert!(cache.set(&ka, b"datos-de-A", Duration::from_secs(30)).await);
    assert_eq!(
        cache.get(&kb).await,
        None,
        "el tenant B no ve la caché de A"
    );
    assert_eq!(cache.get(&ka).await.as_deref(), Some(&b"datos-de-A"[..]));

    assert!(
        !cache
            .set(&ka, &vec![0u8; 256 * 1024 + 1], Duration::from_secs(30))
            .await,
        "valores grandes no se cachean"
    );
    assert_eq!(
        cache.get(&ka).await.as_deref(),
        Some(&b"datos-de-A"[..]),
        "no pisó el valor previo"
    );
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn rate_limit_counts_and_isolates_scopes_and_identifiers() {
    let limiter = RateLimiter::new(handle());
    let rule = RateRule {
        scope: "login",
        limit: 3,
        window: Duration::from_secs(30),
        fail: FailMode::Closed,
    };
    let (a, b) = (unique_id(), unique_id());
    for remaining in [2, 1, 0] {
        assert_eq!(
            limiter.check(&rule, &a).await,
            Decision::Allow { remaining }
        );
    }
    match limiter.check(&rule, &a).await {
        Decision::Limited { retry_after } => {
            assert!(
                retry_after > Duration::ZERO && retry_after <= Duration::from_secs(30),
                "{retry_after:?}"
            );
        }
        other => panic!("debía limitar: {other:?}"),
    }
    assert!(
        matches!(limiter.check(&rule, &b).await, Decision::Allow { .. }),
        "otro identificador"
    );
    let other_scope = RateRule {
        scope: "signup",
        ..rule
    };
    assert!(
        matches!(
            limiter.check(&other_scope, &a).await,
            Decision::Allow { .. }
        ),
        "otro scope"
    );
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn rate_limit_is_atomic_under_concurrency() {
    let limiter = RateLimiter::new(handle());
    let rule = RateRule {
        scope: "burst",
        limit: 10,
        window: Duration::from_secs(30),
        fail: FailMode::Closed,
    };
    let id = unique_id();
    let mut tasks = Vec::new();
    for _ in 0..60 {
        let (limiter, id) = (limiter.clone(), id.clone());
        tasks.push(tokio::spawn(async move { limiter.check(&rule, &id).await }));
    }
    let mut allowed = 0;
    for t in tasks {
        if matches!(t.await.unwrap(), Decision::Allow { .. }) {
            allowed += 1;
        }
    }
    assert_eq!(
        allowed, 10,
        "exactamente `limit` permitidas aunque lleguen en paralelo"
    );
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn rate_limit_window_resets() {
    let limiter = RateLimiter::new(handle());
    let rule = RateRule {
        scope: "reset",
        limit: 1,
        window: Duration::from_secs(1),
        fail: FailMode::Closed,
    };
    let id = unique_id();
    assert!(matches!(
        limiter.check(&rule, &id).await,
        Decision::Allow { .. }
    ));
    assert!(matches!(
        limiter.check(&rule, &id).await,
        Decision::Limited { .. }
    ));
    tokio::time::sleep(Duration::from_millis(1200)).await;
    assert!(
        matches!(limiter.check(&rule, &id).await, Decision::Allow { .. }),
        "ventana nueva"
    );
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn wrong_password_behaves_like_an_outage() {
    // Redis exige autenticación: sin la clave correcta no hay acceso y se aplica la política de caída.
    let url = std::env::var("TEST_REDIS_URL").unwrap();
    let bad = url.replacen("redis://:", "redis://:clave-incorrecta-", 1);
    let limiter = RateLimiter::new(RedisHandle::open(&bad, Duration::from_millis(800)).unwrap());
    let rule = RateRule {
        scope: "auth",
        limit: 5,
        window: Duration::from_secs(30),
        fail: FailMode::Closed,
    };
    assert_eq!(
        limiter.check(&rule, &unique_id()).await,
        Decision::Unavailable
    );
    let cache = Cache::new(
        RedisHandle::open(&bad, Duration::from_millis(800)).unwrap(),
        Duration::from_secs(60),
    );
    let key = Key::global(&["x"]).unwrap();
    assert!(!cache.set(&key, b"v", Duration::from_secs(10)).await);
}
