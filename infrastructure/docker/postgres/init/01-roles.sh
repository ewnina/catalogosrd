#!/bin/sh
# Se ejecuta UNA vez al inicializar el volumen, como superusuario de init.
# Crea los roles de menor privilegio y deja la BD y el esquema public en manos de db_migrator.
# Las contraseñas llegan por variables de entorno; nada se escribe en disco ni en logs.
set -eu

psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" \
  -v dbname="$POSTGRES_DB" \
  -v migrator_pw="$DB_MIGRATOR_PASSWORD" \
  -v runtime_pw="$APP_RUNTIME_PASSWORD" \
  -v worker_pw="$APP_WORKER_PASSWORD" \
  -v bootstrap_pw="$BOOTSTRAP_PASSWORD" <<'SQL'
CREATE ROLE db_migrator         LOGIN PASSWORD :'migrator_pw'  NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
CREATE ROLE app_runtime         LOGIN PASSWORD :'runtime_pw'   NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
CREATE ROLE app_worker          LOGIN PASSWORD :'worker_pw'    NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
CREATE ROLE restricted_bootstrap LOGIN PASSWORD :'bootstrap_pw' NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;

ALTER DATABASE :"dbname" OWNER TO db_migrator;
REVOKE ALL ON DATABASE :"dbname" FROM PUBLIC;
GRANT CONNECT ON DATABASE :"dbname" TO db_migrator, app_runtime, app_worker, restricted_bootstrap;

ALTER SCHEMA public OWNER TO db_migrator;
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO app_runtime, app_worker, restricted_bootstrap;
SQL
