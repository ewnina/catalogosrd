//! Configuración tipada del worker, validada al arrancar. Los secretos no aparecen en `Debug`,
//! logs ni mensajes de error (solo nombres de variables).

use infrastructure::db::{FORBIDDEN_DB_USERS, db_user};
use infrastructure::outbox::{RetryPolicy, RunnerConfig};
use std::fmt;
use std::time::Duration;

#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnv {
    Local,
    Dev,
    Uat,
    Prod,
}

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub app_env: AppEnv,
    pub database_url: Secret,
    pub db_max_connections: u32,
    pub worker_id: String,
    pub poll_interval: Duration,
    /// Cada cuánto se renueva el latido en BD (la API considera vivo un worker con latido en los últimos 60 s).
    pub heartbeat_interval: Duration,
    pub lease: Duration,
    pub handler_timeout: Duration,
    pub max_attempts: i32,
    pub retry_base: Duration,
    pub shutdown_grace: Duration,
    pub log_level: String,
    pub json_logs: bool,
    /// Job de prueba `test.noop` (sin efectos). Apagado por defecto y prohibido en prod.
    pub enable_test_jobs: bool,
}

#[derive(Debug)]
pub struct ConfigError(pub Vec<String>);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "configuración inválida: {}", self.0.join("; "))
    }
}

impl std::error::Error for ConfigError {}

impl WorkerConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut errors: Vec<String> = Vec::new();
        let get = |name: &str| get(name).filter(|v| !v.trim().is_empty());

        let app_env = match get("APP_ENV").as_deref() {
            None | Some("local") => AppEnv::Local,
            Some("dev") => AppEnv::Dev,
            Some("uat") => AppEnv::Uat,
            Some("prod") => AppEnv::Prod,
            Some(_) => {
                errors.push("APP_ENV debe ser local, dev, uat o prod".into());
                AppEnv::Local
            }
        };

        let database_url = get("DATABASE_URL");
        match database_url.as_deref() {
            None => errors.push("falta DATABASE_URL".into()),
            Some(url) => match db_user(url) {
                None => {
                    errors.push("DATABASE_URL debe ser postgres://usuario:clave@host/db".into())
                }
                Some(user) if FORBIDDEN_DB_USERS.contains(&user) => errors.push(
                    "DATABASE_URL usa un rol privilegiado; el worker debe usar app_worker".into(),
                ),
                Some(_) => {}
            },
        }

        let enable_test_jobs = match get("WORKER_ENABLE_TEST_JOBS").as_deref() {
            None | Some("false") => false,
            Some("true") => true,
            Some(_) => {
                errors.push("WORKER_ENABLE_TEST_JOBS debe ser true o false".into());
                false
            }
        };
        if enable_test_jobs && app_env == AppEnv::Prod {
            errors.push("WORKER_ENABLE_TEST_JOBS no se permite con APP_ENV=prod".into());
        }

        let json_logs = match get("LOG_FORMAT").as_deref() {
            None => app_env != AppEnv::Local,
            Some("json") => true,
            Some("pretty") => false,
            Some(_) => {
                errors.push("LOG_FORMAT debe ser json o pretty".into());
                true
            }
        };

        let worker_id = match get("WORKER_ID") {
            Some(id)
                if (1..=100).contains(&id.chars().count()) && id.chars().all(valid_id_char) =>
            {
                id
            }
            Some(_) => {
                errors.push("WORKER_ID debe tener 1..=100 caracteres (a-z A-Z 0-9 _ - .)".into());
                String::new()
            }
            None => format!("worker-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]),
        };

        let poll_ms = number(&get, "POLL_INTERVAL_MS", 2000u64, 100, 60_000, &mut errors);
        let lease_secs = number(&get, "LEASE_SECS", 60u64, 5, 3600, &mut errors);
        let timeout_secs = number(&get, "HANDLER_TIMEOUT_SECS", 30u64, 1, 3600, &mut errors);
        if timeout_secs >= lease_secs {
            errors.push("HANDLER_TIMEOUT_SECS debe ser menor que LEASE_SECS".into());
        }

        let cfg = WorkerConfig {
            app_env,
            database_url: Secret(database_url.unwrap_or_default()),
            db_max_connections: number(&get, "DB_MAX_CONNECTIONS", 5u32, 1, 50, &mut errors),
            worker_id,
            poll_interval: Duration::from_millis(poll_ms),
            heartbeat_interval: Duration::from_secs(number(
                &get,
                "HEARTBEAT_SECS",
                15u64,
                1,
                30,
                &mut errors,
            )),
            lease: Duration::from_secs(lease_secs),
            handler_timeout: Duration::from_secs(timeout_secs),
            max_attempts: number(&get, "MAX_ATTEMPTS", 5i32, 1, 20, &mut errors),
            retry_base: Duration::from_secs(number(
                &get,
                "RETRY_BASE_SECS",
                5u64,
                1,
                3600,
                &mut errors,
            )),
            shutdown_grace: Duration::from_secs(number(
                &get,
                "SHUTDOWN_GRACE_SECS",
                20u64,
                1,
                120,
                &mut errors,
            )),
            log_level: get("LOG_LEVEL").unwrap_or_else(|| "info".into()),
            json_logs,
            enable_test_jobs,
        };
        if errors.is_empty() {
            Ok(cfg)
        } else {
            Err(ConfigError(errors))
        }
    }

    pub fn runner(&self) -> RunnerConfig {
        RunnerConfig {
            worker_id: self.worker_id.clone(),
            lease: self.lease,
            handler_timeout: self.handler_timeout,
            retry: RetryPolicy {
                max_attempts: self.max_attempts,
                base: self.retry_base,
                cap: Duration::from_secs(15 * 60),
            },
        }
    }
}

fn valid_id_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')
}

fn number<T: std::str::FromStr + PartialOrd + Copy>(
    get: &impl Fn(&str) -> Option<String>,
    name: &str,
    default: T,
    min: T,
    max: T,
    errors: &mut Vec<String>,
) -> T {
    match get(name) {
        None => default,
        Some(v) => match v.parse::<T>() {
            Ok(n) if n >= min && n <= max => n,
            _ => {
                errors.push(format!("{name} fuera de rango o no numérico"));
                default
            }
        },
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    const URL: &str = "postgres://app_worker:s3cret@127.0.0.1:5432/db";

    fn cfg(pairs: &[(&str, &str)]) -> Result<WorkerConfig, ConfigError> {
        let owned: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        WorkerConfig::from_lookup(move |n| {
            owned.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone())
        })
    }

    #[test]
    fn defaults_are_safe() {
        let c = cfg(&[("DATABASE_URL", URL)]).unwrap();
        assert!(!c.enable_test_jobs, "jobs de prueba apagados por defecto");
        assert!(c.handler_timeout < c.lease);
        assert!(c.worker_id.starts_with("worker-"));
        assert_eq!(c.max_attempts, 5);
        assert_eq!(c.heartbeat_interval, Duration::from_secs(15));
    }

    #[test]
    fn heartbeat_interval_is_bounded_so_two_misses_stay_inside_the_api_window() {
        for bad in ["0", "31", "x"] {
            let e = cfg(&[("DATABASE_URL", URL), ("HEARTBEAT_SECS", bad)]).unwrap_err();
            assert!(e.to_string().contains("HEARTBEAT_SECS"), "{bad}");
        }
        let c = cfg(&[("DATABASE_URL", URL), ("HEARTBEAT_SECS", "30")]).unwrap();
        assert_eq!(c.heartbeat_interval, Duration::from_secs(30));
    }

    #[test]
    fn missing_database_url_fails() {
        let e = cfg(&[]).unwrap_err().to_string();
        assert!(e.contains("falta DATABASE_URL"));
    }

    #[test]
    fn privileged_roles_are_rejected_without_leaking_the_password() {
        for user in FORBIDDEN_DB_USERS {
            let url = format!("postgres://{user}:s3cret@h/db");
            let e = cfg(&[("DATABASE_URL", &url)]).unwrap_err().to_string();
            assert!(e.contains("rol privilegiado"), "{user}");
            assert!(!e.contains("s3cret"));
        }
    }

    #[test]
    fn debug_does_not_reveal_the_url() {
        let c = cfg(&[("DATABASE_URL", URL)]).unwrap();
        assert!(!format!("{c:?}").contains("s3cret"));
    }

    #[test]
    fn test_jobs_are_forbidden_in_prod_and_must_be_boolean() {
        let e = cfg(&[
            ("DATABASE_URL", URL),
            ("APP_ENV", "prod"),
            ("WORKER_ENABLE_TEST_JOBS", "true"),
        ])
        .unwrap_err()
        .to_string();
        assert!(e.contains("no se permite con APP_ENV=prod"));
        assert!(cfg(&[("DATABASE_URL", URL), ("WORKER_ENABLE_TEST_JOBS", "yes")]).is_err());
        assert!(
            cfg(&[("DATABASE_URL", URL), ("WORKER_ENABLE_TEST_JOBS", "true")])
                .unwrap()
                .enable_test_jobs
        );
    }

    #[test]
    fn timeout_must_be_below_lease_and_ranges_are_enforced() {
        assert!(
            cfg(&[
                ("DATABASE_URL", URL),
                ("LEASE_SECS", "10"),
                ("HANDLER_TIMEOUT_SECS", "10")
            ])
            .is_err()
        );
        assert!(cfg(&[("DATABASE_URL", URL), ("POLL_INTERVAL_MS", "5")]).is_err());
        assert!(cfg(&[("DATABASE_URL", URL), ("MAX_ATTEMPTS", "0")]).is_err());
        assert!(cfg(&[("DATABASE_URL", URL), ("WORKER_ID", "a b")]).is_err());
        assert!(cfg(&[("DATABASE_URL", URL), ("WORKER_ID", "w-1.a")]).is_ok());
    }
}
