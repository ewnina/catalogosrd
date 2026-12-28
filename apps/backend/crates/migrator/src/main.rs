//! Runner de migraciones. Usa un rol dedicado (`db_migrator`) vía `MIGRATION_DATABASE_URL`.
//! Es el único binario con permisos DDL; la API y el worker nunca migran (docs/14).

use sqlx::postgres::PgPoolOptions;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let url = std::env::var("MIGRATION_DATABASE_URL")
        .map_err(|_| "MIGRATION_DATABASE_URL no está definida")?;

    // Nunca se imprime la URL: contiene credenciales.
    println!("{}: conectando", application::service_label("migrator"));
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(15))
        .connect(&url)
        .await
        .map_err(|e| format!("no se pudo conectar a la base de datos: {e}"))?;

    let migrator = sqlx::migrate!("../../migrations");
    let before = applied_count(&pool).await;
    migrator.run(&pool).await?;
    let after = applied_count(&pool).await;
    println!(
        "migraciones disponibles: {}; aplicadas antes: {}, ahora: {}",
        migrator.iter().count(),
        before,
        after
    );
    Ok(())
}

async fn applied_count(pool: &sqlx::PgPool) -> i64 {
    // Si la tabla aún no existe (BD vacía) cuenta 0.
    sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations")
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}
