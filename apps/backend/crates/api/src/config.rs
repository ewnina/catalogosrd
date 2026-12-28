//! Configuración tipada, validada al arrancar. Los secretos nunca aparecen en `Debug`/logs/errores.

use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

/// Valor secreto: `Debug` y `Display` no lo revelan.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

impl fmt::Display for Secret {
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

impl AppEnv {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "local" => Some(Self::Local),
            "dev" => Some(Self::Dev),
            "uat" => Some(Self::Uat),
            "prod" => Some(Self::Prod),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Json,
    Pretty,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub app_env: AppEnv,
    pub bind_addr: SocketAddr,
    pub database_url: Secret,
    pub redis_url: Secret,
    pub db_max_connections: u32,
    pub request_timeout: Duration,
    pub body_limit_bytes: usize,
    pub shutdown_grace: Duration,
    pub worker_required: bool,
    pub log_level: String,
    pub log_format: LogFormat,
}

/// Lista de problemas de configuración. Nunca incluye valores, solo nombres de variables.
#[derive(Debug)]
pub struct ConfigError(pub Vec<String>);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "configuración inválida: {}", self.0.join("; "))
    }
}

impl std::error::Error for ConfigError {}

/// Usuarios de BD que la API nunca debe usar (credenciales de init/migración).
const FORBIDDEN_DB_USERS: [&str; 3] = ["postgres", "init_admin", "db_migrator"];

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut errors: Vec<String> = Vec::new();
        let get = |name: &str| get(name).filter(|v| !v.trim().is_empty());

        let app_env = match get("APP_ENV") {
            None => AppEnv::Local,
            Some(v) => AppEnv::parse(&v).unwrap_or_else(|| {
                errors.push("APP_ENV debe ser local, dev, uat o prod".into());
                AppEnv::Local
            }),
        };

        let host = match get("BIND_HOST") {
            None => IpAddr::from([127, 0, 0, 1]),
            Some(v) => v.parse::<IpAddr>().unwrap_or_else(|_| {
                errors.push("BIND_HOST no es una IP válida".into());
                IpAddr::from([127, 0, 0, 1])
            }),
        };
        let port = number(&get, "PORT", 8080u16, 1, 65535, &mut errors);

        let database_url = required(&get, "DATABASE_URL", &mut errors);
        if let Some(url) = &database_url {
            match db_user(url) {
                None => {
                    errors.push("DATABASE_URL debe ser postgres://usuario:clave@host/db".into())
                }
                Some(user) if FORBIDDEN_DB_USERS.contains(&user) => errors.push(
                    "DATABASE_URL usa un rol privilegiado; la API debe usar app_runtime".into(),
                ),
                Some(_) => {}
            }
        }

        let redis_url = required(&get, "REDIS_URL", &mut errors);
        if let Some(url) = &redis_url {
            if !(url.starts_with("redis://") || url.starts_with("rediss://")) {
                errors.push("REDIS_URL debe empezar por redis:// o rediss://".into());
            } else if app_env != AppEnv::Local && !url.contains('@') {
                errors.push("REDIS_URL debe incluir autenticación fuera de local".into());
            }
        }

        let log_format = match get("LOG_FORMAT").as_deref() {
            None if app_env == AppEnv::Local => LogFormat::Pretty,
            None | Some("json") => LogFormat::Json,
            Some("pretty") => LogFormat::Pretty,
            Some(_) => {
                errors.push("LOG_FORMAT debe ser json o pretty".into());
                LogFormat::Json
            }
        };

        let worker_required = match get("WORKER_HEARTBEAT_REQUIRED").as_deref() {
            None | Some("false") => false,
            Some("true") => true,
            Some(_) => {
                errors.push("WORKER_HEARTBEAT_REQUIRED debe ser true o false".into());
                false
            }
        };

        let cfg = Config {
            app_env,
            bind_addr: SocketAddr::new(host, port),
            database_url: Secret::new(database_url.unwrap_or_default()),
            redis_url: Secret::new(redis_url.unwrap_or_default()),
            db_max_connections: number(&get, "DB_MAX_CONNECTIONS", 10u32, 1, 100, &mut errors),
            request_timeout: Duration::from_secs(number(
                &get,
                "REQUEST_TIMEOUT_SECS",
                15u64,
                1,
                120,
                &mut errors,
            )),
            body_limit_bytes: number(
                &get,
                "BODY_LIMIT_BYTES",
                1_048_576usize,
                1,
                10_485_760,
                &mut errors,
            ),
            shutdown_grace: Duration::from_secs(number(
                &get,
                "SHUTDOWN_GRACE_SECS",
                20u64,
                1,
                120,
                &mut errors,
            )),
            worker_required,
            log_level: get("LOG_LEVEL").unwrap_or_else(|| "info".into()),
            log_format,
        };

        if errors.is_empty() {
            Ok(cfg)
        } else {
            Err(ConfigError(errors))
        }
    }
}

fn required(
    get: &impl Fn(&str) -> Option<String>,
    name: &str,
    errors: &mut Vec<String>,
) -> Option<String> {
    let value = get(name);
    if value.is_none() {
        errors.push(format!("falta {name}"));
    }
    value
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

/// Extrae el usuario de `postgres://usuario[:clave]@host/...` sin devolver nada más.
fn db_user(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("postgres://")
        .or_else(|| url.strip_prefix("postgresql://"))?;
    let authority = rest.split('/').next()?;
    let (userinfo, _host) = authority.rsplit_once('@')?;
    let user = userinfo.split(':').next()?;
    if user.is_empty() { None } else { Some(user) }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cfg(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::from_lookup(|k| map.get(k).cloned())
    }

    const OK: [(&str, &str); 2] = [
        (
            "DATABASE_URL",
            "postgres://app_runtime:s3cret@127.0.0.1:5432/db",
        ),
        ("REDIS_URL", "redis://:s3cret@127.0.0.1:6379"),
    ];

    #[test]
    fn defaults_are_safe() {
        let c = cfg(&OK).unwrap();
        assert_eq!(c.app_env, AppEnv::Local);
        assert_eq!(c.bind_addr.to_string(), "127.0.0.1:8080");
        assert_eq!(c.body_limit_bytes, 1_048_576);
        assert_eq!(c.log_format, LogFormat::Pretty);
    }

    #[test]
    fn missing_required_lists_names_only() {
        let err = cfg(&[]).unwrap_err().to_string();
        assert!(err.contains("DATABASE_URL") && err.contains("REDIS_URL"));
    }

    #[test]
    fn debug_and_errors_never_reveal_secrets() {
        let c = cfg(&OK).unwrap();
        assert!(!format!("{c:?}").contains("s3cret"));
        let err = cfg(&[
            ("DATABASE_URL", "mysql://u:s3cret@h/db"),
            ("REDIS_URL", "redis://x"),
        ])
        .unwrap_err()
        .to_string();
        assert!(!err.contains("s3cret"));
    }

    #[test]
    fn privileged_db_roles_are_rejected() {
        for user in ["postgres", "init_admin", "db_migrator"] {
            let url = format!("postgres://{user}:pw@127.0.0.1/db");
            let err = cfg(&[("DATABASE_URL", &url), OK[1]])
                .unwrap_err()
                .to_string();
            assert!(err.contains("rol privilegiado"), "{user}");
        }
    }

    #[test]
    fn worker_heartbeat_requirement_is_off_by_default_and_strict() {
        assert!(!cfg(&OK).unwrap().worker_required);
        let mut v = OK.to_vec();
        v.push(("WORKER_HEARTBEAT_REQUIRED", "true"));
        assert!(cfg(&v).unwrap().worker_required);
        let mut v = OK.to_vec();
        v.push(("WORKER_HEARTBEAT_REQUIRED", "1"));
        assert_eq!(cfg(&v).unwrap_err().0.len(), 1);
    }

    #[test]
    fn rejects_invalid_numbers_and_enums() {
        let mut v = OK.to_vec();
        v.extend([
            ("PORT", "70000"),
            ("APP_ENV", "staging"),
            ("LOG_FORMAT", "xml"),
        ]);
        let err = cfg(&v).unwrap_err().0;
        assert_eq!(err.len(), 3);
    }

    #[test]
    fn redis_auth_required_outside_local() {
        let err = cfg(&[
            OK[0],
            ("REDIS_URL", "redis://127.0.0.1:6379"),
            ("APP_ENV", "prod"),
        ])
        .unwrap_err()
        .to_string();
        assert!(err.contains("autenticación"));
        assert!(cfg(&[OK[0], OK[1], ("APP_ENV", "prod")]).is_ok());
    }

    #[test]
    fn prod_defaults_to_json_logs() {
        let c = cfg(&[OK[0], OK[1], ("APP_ENV", "prod")]).unwrap();
        assert_eq!(c.log_format, LogFormat::Json);
    }
}
