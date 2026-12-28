#!/usr/bin/env bash
# Smoke de P01-02 sobre un Postgres/Redis DESECHABLES (proyecto compose aparte, volumen propio).
# Genera contraseñas aleatorias en memoria: no lee ni escribe .env y no imprime secretos.
# Uso: scripts/db-smoke.sh [--keep]   (por defecto elimina el proyecto de humo al terminar)
set -uo pipefail
cd "$(dirname "$0")/.."
command -v docker >/dev/null 2>&1 || export PATH="$PATH:/c/Program Files/Docker/Docker/resources/bin"
command -v cargo  >/dev/null 2>&1 || export PATH="$PATH:$HOME/.cargo/bin"

rand() { python3 -c 'import secrets;print(secrets.token_urlsafe(24))'; }
export COMPOSE_PROJECT_NAME=catalogosrd-smoke
export POSTGRES_DB=catalog_smoke POSTGRES_USER=init_admin
export POSTGRES_PASSWORD="$(rand)" DB_MIGRATOR_PASSWORD="$(rand)" APP_RUNTIME_PASSWORD="$(rand)"
export APP_WORKER_PASSWORD="$(rand)" BOOTSTRAP_PASSWORD="$(rand)" REDIS_PASSWORD="$(rand)"
export POSTGRES_HOST_PORT=55432 REDIS_HOST_PORT=56379 MAILPIT_SMTP_PORT=51025 MAILPIT_UI_PORT=58025
DC="docker compose"
FAIL=0; PASS=0
ok()   { PASS=$((PASS+1)); echo "  PASS  $1"; }
bad()  { FAIL=$((FAIL+1)); echo "  FAIL  $1"; }
expect_ok()   { if out=$("${@:2}" 2>&1); then ok "$1"; else bad "$1 :: $(echo "$out" | tail -1)"; fi; }
expect_fail() { if out=$("${@:2}" 2>&1); then bad "$1 (debía fallar)"; else ok "$1 [rechazado: $(echo "$out" | grep -m1 -oE 'permission denied|violates|row-level|bloqueado|NOAUTH|authentication failed|must be owner|no pg_hba' )]"; fi; }
cleanup() { [ "${1:-}" = "--keep" ] || $DC down -v --remove-orphans >/dev/null 2>&1; }
trap 'cleanup "${KEEP:-}"' EXIT
[ "${1:-}" = "--keep" ] && KEEP=--keep

psql_as() { # rol, password, sql
  $DC exec -T -e PGPASSWORD="$2" postgres psql -h 127.0.0.1 -U "$1" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 -tA -c "$3"
}
psql_tx_as() { # rol, password  (sql por stdin)
  $DC exec -T -e PGPASSWORD="$2" postgres psql -h 127.0.0.1 -U "$1" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 -tA
}

echo "== Arranque desde volumen vacío"
$DC down -v --remove-orphans >/dev/null 2>&1
$DC up -d --wait postgres redis || { echo "No arrancaron los servicios"; exit 1; }
ok "postgres y redis healthy"

echo "== Migraciones (db_migrator) desde BD vacía"
export MIGRATION_DATABASE_URL="postgres://db_migrator:${DB_MIGRATOR_PASSWORD}@127.0.0.1:${POSTGRES_HOST_PORT}/${POSTGRES_DB}"
( cd apps/backend && cargo run -q -p migrator ) && ok "migrator aplica todas las migraciones" || bad "migrator falló"
second=$( cd apps/backend && cargo run -q -p migrator 2>&1 )
# Idempotente: no aplica nada nuevo (antes == ahora) y hay al menos una migración; no depende de cuántas existan.
echo "$second" | grep -Eq "aplicadas antes: ([1-9][0-9]*), ahora: \1([^0-9]|$)" && ok "segunda ejecución idempotente" || bad "segunda ejecución no idempotente: $second"

echo "== Roles: sin superusuario ni BYPASSRLS"
bad_roles=$(psql_as init_admin "$POSTGRES_PASSWORD" "SELECT string_agg(rolname, ',') FROM pg_roles WHERE rolname IN ('db_migrator','app_runtime','app_worker','restricted_bootstrap') AND (rolsuper OR rolbypassrls OR rolcreaterole OR rolcreatedb OR rolreplication)")
[ -z "$bad_roles" ] && ok "4 roles sin super/bypassrls/createrole/createdb/replication" || bad "roles con privilegios de más: $bad_roles"
n_roles=$(psql_as init_admin "$POSTGRES_PASSWORD" "SELECT count(*) FROM pg_roles WHERE rolname IN ('db_migrator','app_runtime','app_worker','restricted_bootstrap')")
[ "$n_roles" = "4" ] && ok "existen los 4 roles" || bad "roles encontrados: $n_roles"
expect_fail "contraseña incorrecta rechazada" psql_as app_runtime "incorrecta" "SELECT 1"

echo "== Separación de privilegios"
expect_fail "app_runtime no puede CREATE TABLE"          psql_as app_runtime "$APP_RUNTIME_PASSWORD" "CREATE TABLE x(i int)"
expect_fail "app_worker no puede CREATE TABLE"           psql_as app_worker "$APP_WORKER_PASSWORD" "CREATE TABLE x(i int)"
expect_fail "restricted_bootstrap no puede CREATE TABLE" psql_as restricted_bootstrap "$BOOTSTRAP_PASSWORD" "CREATE TABLE x(i int)"
expect_fail "app_runtime no puede leer _sqlx_migrations" psql_as app_runtime "$APP_RUNTIME_PASSWORD" "SELECT * FROM _sqlx_migrations"
expect_fail "app_runtime no puede DROP outbox_events"    psql_as app_runtime "$APP_RUNTIME_PASSWORD" "DROP TABLE outbox_events"
expect_fail "restricted_bootstrap sin acceso a outbox"   psql_as restricted_bootstrap "$BOOTSTRAP_PASSWORD" "SELECT 1 FROM outbox_events"

echo "== Outbox"
expect_ok   "app_runtime inserta evento" psql_as app_runtime "$APP_RUNTIME_PASSWORD" "INSERT INTO outbox_events(event_type, idempotency_key) VALUES ('smoke.test','k-1')"
expect_fail "app_runtime no puede leer ni actualizar outbox" psql_as app_runtime "$APP_RUNTIME_PASSWORD" "UPDATE outbox_events SET state='DONE'"
expect_fail "idempotency_key duplicada rechazada" psql_as app_runtime "$APP_RUNTIME_PASSWORD" "INSERT INTO outbox_events(event_type, idempotency_key) VALUES ('smoke.test','k-1')"
expect_fail "estado LEASED sin lease rechazado" psql_as app_worker "$APP_WORKER_PASSWORD" "UPDATE outbox_events SET state='LEASED'"
claimed=$(psql_as app_worker "$APP_WORKER_PASSWORD" "WITH c AS (SELECT id FROM outbox_events WHERE state IN ('PENDING','RETRY') AND available_at <= now() ORDER BY available_at FOR UPDATE SKIP LOCKED LIMIT 1) UPDATE outbox_events e SET state='LEASED', lease_token=gen_random_uuid(), lease_until=now()+interval '30 seconds', attempts=attempts+1 FROM c WHERE e.id=c.id RETURNING e.state")
echo "$claimed" | grep -q LEASED && ok "app_worker reclama con SKIP LOCKED y lease" || bad "claim falló: $claimed"
expect_fail "app_worker no puede DELETE outbox" psql_as app_worker "$APP_WORKER_PASSWORD" "DELETE FROM outbox_events"

echo "== Auditoría solo-añadir"
expect_ok   "app_runtime inserta auditoría" psql_as app_runtime "$APP_RUNTIME_PASSWORD" "INSERT INTO platform_audit_logs(actor, action, status) VALUES ('smoke','test','SUCCESS')"
expect_fail "app_runtime no puede UPDATE auditoría" psql_as app_runtime "$APP_RUNTIME_PASSWORD" "UPDATE platform_audit_logs SET action='x'"
expect_fail "app_runtime no puede DELETE auditoría" psql_as app_runtime "$APP_RUNTIME_PASSWORD" "DELETE FROM platform_audit_logs"
expect_fail "ni el propietario puede UPDATE (trigger)" psql_as db_migrator "$DB_MIGRATOR_PASSWORD" "UPDATE platform_audit_logs SET action='x'"
expect_fail "ni el propietario puede TRUNCATE (trigger)" psql_as db_migrator "$DB_MIGRATOR_PASSWORD" "TRUNCATE platform_audit_logs"

echo "== RLS en idempotency_records (AT-05 parcial)"
A=11111111-1111-1111-1111-111111111111; B=22222222-2222-2222-2222-222222222222
H="decode(repeat('ab',32),'hex')"
expect_ok "tenant A inserta su registro" bash -c "$(declare -f psql_tx_as); DC='$DC'; export POSTGRES_DB='$POSTGRES_DB'; printf \"BEGIN; SELECT set_config('app.tenant_id','$A',true); INSERT INTO idempotency_records(tenant_id,scope,key,canonical_request_hash,expires_at) VALUES ('$A','s','k',$H,now()+interval '1 day'); COMMIT;\" | psql_tx_as app_runtime '$APP_RUNTIME_PASSWORD'"
cross=$(printf "BEGIN; SELECT set_config('app.tenant_id','$B',true); SELECT count(*) FROM idempotency_records; COMMIT;" | psql_tx_as app_runtime "$APP_RUNTIME_PASSWORD" | grep -E '^[0-9]+$' | tail -1)
[ "$cross" = "0" ] && ok "tenant B no ve registros de A" || bad "tenant B ve $cross filas de A"
nocx=$(psql_as app_runtime "$APP_RUNTIME_PASSWORD" "SELECT count(*) FROM idempotency_records")
[ "$nocx" = "0" ] && ok "sin contexto no ve registros de tenant (falla cerrado)" || bad "sin contexto ve $nocx filas"
expect_fail "tenant B no puede insertar como A (WITH CHECK)" bash -c "$(declare -f psql_tx_as); DC='$DC'; export POSTGRES_DB='$POSTGRES_DB'; printf \"BEGIN; SELECT set_config('app.tenant_id','$B',true); INSERT INTO idempotency_records(tenant_id,scope,key,canonical_request_hash,expires_at) VALUES ('$A','s','k2',$H,now()+interval '1 day'); COMMIT;\" | psql_tx_as app_runtime '$APP_RUNTIME_PASSWORD'"
reuse=$(printf "BEGIN; SELECT set_config('app.tenant_id','$A',true); COMMIT; SELECT count(*) FROM idempotency_records;" | psql_tx_as app_runtime "$APP_RUNTIME_PASSWORD" | grep -E '^[0-9]+$' | tail -1)
[ "$reuse" = "0" ] && ok "el contexto no sobrevive a la transacción (is_local)" || bad "contexto filtrado entre transacciones: $reuse"

echo "== Redis"
noauth=$($DC exec -T -e REDISCLI_AUTH= redis redis-cli -h 127.0.0.1 ping 2>&1)
echo "$noauth" | grep -q NOAUTH && ok "PING sin contraseña rechazado (NOAUTH)" || bad "PING sin contraseña respondió: $noauth"
pong=$($DC exec -T redis redis-cli ping 2>&1); [ "$pong" = "PONG" ] && ok "PING autenticado = PONG" || bad "PING: $pong"
expect_ok "clave con TTL" $DC exec -T redis sh -c 'redis-cli set smoke:k 1 EX 30 >/dev/null && redis-cli ttl smoke:k | grep -qE "^[0-9]+$"'

echo "== Exposición de puertos"
pub=$(docker ps --filter "label=com.docker.compose.project=$COMPOSE_PROJECT_NAME" --format '{{.Ports}}' | tr ',' '\n' | grep -E '0\.0\.0\.0|\[::\]' || true)
[ -z "$pub" ] && ok "ningún puerto publicado fuera de 127.0.0.1" || bad "puertos expuestos: $pub"

echo
echo "RESULTADO: $PASS pasaron, $FAIL fallaron"
[ "$FAIL" -eq 0 ]
