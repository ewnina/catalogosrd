//! Utilidades de conexión a PostgreSQL con el principio de mínimo privilegio.

use sqlx::PgPool;

/// Usuarios de BD que un proceso de runtime nunca debe usar (credenciales de init/migración).
pub const FORBIDDEN_DB_USERS: [&str; 3] = ["postgres", "init_admin", "db_migrator"];

/// Extrae el usuario de `postgres://usuario[:clave]@host/...` sin devolver nada más.
pub fn db_user(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("postgres://")
        .or_else(|| url.strip_prefix("postgresql://"))?;
    let authority = rest.split('/').next()?;
    let (userinfo, _host) = authority.rsplit_once('@')?;
    let user = userinfo.split(':').next()?;
    if user.is_empty() { None } else { Some(user) }
}

/// `true` solo si el rol de la conexión no es superusuario ni BYPASSRLS.
pub async fn role_is_unprivileged(pool: &PgPool) -> bool {
    matches!(
        sqlx::query_scalar::<_, bool>(
            "SELECT NOT (rolsuper OR rolbypassrls) FROM pg_roles WHERE rolname = current_user",
        )
        .fetch_one(pool)
        .await,
        Ok(true)
    )
}

#[cfg(test)]
mod tests {
    use super::db_user;

    #[test]
    fn extracts_only_the_user() {
        assert_eq!(
            db_user("postgres://app_worker:pw@h:5432/db"),
            Some("app_worker")
        );
        assert_eq!(db_user("postgresql://u@h/db"), Some("u"));
        assert_eq!(db_user("postgres://h/db"), None);
        assert_eq!(db_user("mysql://u:p@h/db"), None);
        assert_eq!(db_user("postgres://:p@h/db"), None);
    }
}
