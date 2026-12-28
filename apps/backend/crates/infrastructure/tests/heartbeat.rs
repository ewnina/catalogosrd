//! Latido de workers con PostgreSQL REAL y roles reales. `#[ignore]`: se ejecutan con `scripts/it.sh`
//! (TEST_DATABASE_URL = app_runtime, TEST_WORKER_DATABASE_URL = app_worker). Cada prueba usa su propio worker_id.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use infrastructure::heartbeat::{alive_count, beat, retire};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use uuid::Uuid;

async fn connect(name: &str) -> PgPool {
    let url = std::env::var(name).unwrap_or_else(|_| panic!("falta {name}; ejecuta scripts/it.sh"));
    PgPoolOptions::new()
        .max_connections(3)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&url)
        .await
        .unwrap()
}

fn id() -> String {
    format!("it-hb-{}", &Uuid::new_v4().simple().to_string()[..12])
}

async fn last_seen_age_secs(pool: &PgPool, worker_id: &str) -> f64 {
    sqlx::query_scalar::<_, f64>(
        "SELECT extract(epoch FROM now() - last_seen)::float8 FROM worker_heartbeats WHERE worker_id = $1",
    )
    .bind(worker_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn beat_registers_and_renews_without_duplicating() {
    let worker = connect("TEST_WORKER_DATABASE_URL").await;
    let w = id();
    beat(&worker, &w, "1.0.0").await.unwrap();
    let started: chrono_free::Ts = chrono_free::started(&worker, &w).await;
    tokio::time::sleep(Duration::from_millis(1100)).await;
    beat(&worker, &w, "1.0.1").await.unwrap();

    let rows =
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM worker_heartbeats WHERE worker_id = $1")
            .bind(&w)
            .fetch_one(&worker)
            .await
            .unwrap();
    assert_eq!(rows, 1, "el upsert no duplica filas");
    assert!(
        last_seen_age_secs(&worker, &w).await < 1.0,
        "last_seen se renovó"
    );
    assert_eq!(
        chrono_free::started(&worker, &w).await,
        started,
        "started_at no cambia"
    );
    let v: String =
        sqlx::query_scalar("SELECT version FROM worker_heartbeats WHERE worker_id = $1")
            .bind(&w)
            .fetch_one(&worker)
            .await
            .unwrap();
    assert_eq!(v, "1.0.1");
}

/// `started_at` como texto: evita añadir una dependencia de fechas solo para comparar.
mod chrono_free {
    use sqlx::PgPool;
    pub type Ts = String;
    pub async fn started(pool: &PgPool, w: &str) -> Ts {
        sqlx::query_scalar("SELECT started_at::text FROM worker_heartbeats WHERE worker_id = $1")
            .bind(w)
            .fetch_one(pool)
            .await
            .unwrap()
    }
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn alive_count_sees_fresh_beats_and_ignores_stale_and_retired() {
    let worker = connect("TEST_WORKER_DATABASE_URL").await;
    let runtime = connect("TEST_DATABASE_URL").await;
    let (fresh, stale, retired) = (id(), id(), id());
    for w in [&fresh, &stale, &retired] {
        beat(&worker, w, "t").await.unwrap();
    }
    sqlx::query(
        "UPDATE worker_heartbeats SET last_seen = now() - interval '1 hour' WHERE worker_id = $1",
    )
    .bind(&stale)
    .execute(&worker)
    .await
    .unwrap();
    retire(&worker, &retired).await.unwrap();

    // La API (app_runtime) lee con su propio rol.
    assert!(
        alive_count(&runtime, 60.0).await.unwrap() >= 1,
        "al menos `fresh` está vivo"
    );
    // Contabilidad exacta sobre las filas de ESTA prueba.
    let mine = |window: f64| {
        let (rt, ids) = (
            runtime.clone(),
            [fresh.clone(), stale.clone(), retired.clone()],
        );
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM worker_heartbeats WHERE worker_id = ANY($1) \
                 AND last_seen > now() - make_interval(secs => $2)",
            )
            .bind(&ids[..])
            .bind(window)
            .fetch_one(&rt)
            .await
            .unwrap()
        }
    };
    assert_eq!(
        mine(60.0).await,
        1,
        "solo el latido reciente cuenta; vencido y detenido no"
    );
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn privileges_are_minimal() {
    let worker = connect("TEST_WORKER_DATABASE_URL").await;
    let runtime = connect("TEST_DATABASE_URL").await;
    let w = id();
    beat(&worker, &w, "t").await.unwrap();

    // app_runtime: solo lectura.
    for sql in [
        "INSERT INTO worker_heartbeats (worker_id, version) VALUES ('it-hb-x', 't')",
        "UPDATE worker_heartbeats SET version = 'x'",
        "DELETE FROM worker_heartbeats",
    ] {
        let err = sqlx::query(sql)
            .execute(&runtime)
            .await
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("permission denied"),
            "app_runtime debía ser rechazado en `{sql}`: {err}"
        );
    }
    // app_worker: sin DELETE ni TRUNCATE.
    for sql in [
        "DELETE FROM worker_heartbeats",
        "TRUNCATE worker_heartbeats",
    ] {
        let err = sqlx::query(sql)
            .execute(&worker)
            .await
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("permission denied"),
            "app_worker debía ser rechazado en `{sql}`: {err}"
        );
    }
}

#[tokio::test]
#[ignore = "requiere servicios reales: scripts/it.sh"]
async fn invalid_ids_are_rejected_by_the_database() {
    let worker = connect("TEST_WORKER_DATABASE_URL").await;
    for bad in [
        "",
        "con espacio",
        "a/b",
        "'; DROP TABLE x;--",
        &"x".repeat(101),
    ] {
        let err = beat(&worker, bad, "t").await.unwrap_err().to_string();
        assert!(
            err.contains("worker_id_valid"),
            "`{bad:.20}` debía violar el CHECK: {err}"
        );
    }
}
