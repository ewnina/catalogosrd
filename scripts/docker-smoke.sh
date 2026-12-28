#!/usr/bin/env bash
# Smoke de las IMÁGENES de producción (P01-06) sobre Postgres y Redis DESECHABLES.
# Comprueba: usuario no root, sin .env/secretos en la imagen, migrador, API, worker (con SIGTERM real en
# Linux), web, contenedores endurecidos (solo lectura, sin capabilities, con límite de memoria).
# Contraseñas aleatorias en memoria; no lee ni escribe .env; no imprime secretos.
set -uo pipefail
cd "$(dirname "$0")/.."
command -v docker >/dev/null 2>&1 || export PATH="$PATH:/c/Program Files/Docker/Docker/resources/bin"
export MSYS_NO_PATHCONV=1

rand() { python3 -c 'import secrets;print(secrets.token_urlsafe(24))'; }
export COMPOSE_PROJECT_NAME=catalogosrd-dk
export POSTGRES_DB=catalog_dk POSTGRES_USER=init_admin
export POSTGRES_PASSWORD="$(rand)" DB_MIGRATOR_PASSWORD="$(rand)" APP_RUNTIME_PASSWORD="$(rand)"
export APP_WORKER_PASSWORD="$(rand)" BOOTSTRAP_PASSWORD="$(rand)" REDIS_PASSWORD="$(rand)"
export POSTGRES_HOST_PORT=55434 REDIS_HOST_PORT=56381 MAILPIT_SMTP_PORT=51027 MAILPIT_UI_PORT=58027
NET="${COMPOSE_PROJECT_NAME}_default"
TAG=smoke
API_HOST_PORT=58181; WEB_HOST_PORT=53101
DC="docker compose"
FAIL=0; PASS=0
ok()  { PASS=$((PASS+1)); echo "  PASS  $1"; }
bad() { FAIL=$((FAIL+1)); echo "  FAIL  $1"; }
CONTAINERS="dk-api dk-worker dk-web dk-api-priv"
cleanup() {
  for c in $CONTAINERS; do docker rm -f "$c" >/dev/null 2>&1; done
  $DC down -v --remove-orphans >/dev/null 2>&1
}
trap cleanup EXIT

HARDEN=(--read-only --cap-drop ALL --security-opt no-new-privileges --network "$NET")
psql_as() { # usuario clave sql
  $DC exec -T -e PGPASSWORD="$2" postgres psql -U "$1" -d "$POSTGRES_DB" -tAc "$3" 2>/dev/null | tr -d '\r'
}
http() { # puerto ruta -> "status cuerpo"
  python3 - "$1" "$2" <<'PY'
import sys, urllib.request, urllib.error
url = f"http://127.0.0.1:{sys.argv[1]}/{sys.argv[2]}"
try:
    r = urllib.request.urlopen(url, timeout=3); print(r.status, r.read().decode()[:300])
except urllib.error.HTTPError as e:
    print(e.code, e.read().decode()[:300])
except Exception as e:
    print("ERR", type(e).__name__)
PY
}
wait_http() { # puerto ruta patron
  local r=""; for _ in $(seq 1 40); do r=$(http "$1" "$2"); case "$r" in $3) echo "$r"; return 0;; esac; sleep 0.5; done; echo "$r"; return 1
}
STOP_CODE=""; STOP_SECS=0
stop_timed() { # contenedor -> deja STOP_SECS y STOP_CODE (sin subshell: son variables globales)
  local t0 t1; t0=$(date +%s); docker stop -t 20 "$1" >/dev/null 2>&1; t1=$(date +%s)
  STOP_CODE=$(docker inspect -f '{{.State.ExitCode}}' "$1"); STOP_SECS=$((t1 - t0))
}

echo "== Construcción de imágenes (Dockerfiles multi-etapa)"
for t in api worker migrator; do
  docker build -q -f apps/backend/Dockerfile --target "$t" -t "catalogosrd/$t:$TAG" . >/dev/null 2>&1 && ok "build backend:$t" || { bad "build backend:$t"; exit 1; }
done
docker build -q -f apps/web/Dockerfile --target web -t "catalogosrd/web:$TAG" . >/dev/null 2>&1 && ok "build web" || { bad "build web"; exit 1; }
for t in api worker migrator web; do echo "        catalogosrd/$t:$TAG $(docker image inspect "catalogosrd/$t:$TAG" --format '{{.Size}}' | awk '{printf "%.0f MB", $1/1048576}')"; done

echo "== Usuario no root y contenido de las imágenes"
for t in api worker migrator; do
  u=$(docker image inspect "catalogosrd/$t:$TAG" --format '{{.Config.User}}')
  [ "$u" = "65532:65532" ] && ok "$t corre como 65532 (no root)" || bad "$t usuario: '$u'"
done
u=$(docker run --rm --entrypoint id "catalogosrd/web:$TAG" -u | tr -d '\r')
[ "$u" != "0" ] && [ -n "$u" ] && ok "web corre como uid $u (no root)" || bad "web usuario: '$u'"
for t in api worker migrator web; do
  files=$(docker create --name dk-inspect "catalogosrd/$t:$TAG" >/dev/null 2>&1 && docker export dk-inspect | tar -t 2>/dev/null; docker rm -f dk-inspect >/dev/null 2>&1)
  if echo "$files" | grep -E '(^|/)\.env(\.|$)|\.pem$|\.key$|id_rsa' | grep -v 'node_modules/' | grep -q .; then bad "$t contiene archivos .env/llaves"; else ok "$t sin .env ni llaves en el sistema de archivos"; fi
  hist=$(docker history --no-trunc "catalogosrd/$t:$TAG" 2>/dev/null)
  leak=0; for s in "$POSTGRES_PASSWORD" "$APP_RUNTIME_PASSWORD" "$REDIS_PASSWORD"; do echo "$hist" | grep -qF "$s" && leak=1; done
  [ $leak -eq 0 ] && ok "$t: el historial de capas no contiene secretos" || bad "$t: secreto en el historial"
done

echo "== Servicios desechables y migrador (imagen)"
$DC down -v --remove-orphans >/dev/null 2>&1
$DC up -d --wait postgres redis >/dev/null 2>&1 && ok "postgres y redis healthy" || { bad "no arrancaron"; exit 1; }
out=$(docker run --rm "${HARDEN[@]}" -e MIGRATION_DATABASE_URL="postgres://db_migrator:${DB_MIGRATOR_PASSWORD}@postgres:5432/${POSTGRES_DB}" "catalogosrd/migrator:$TAG" 2>&1); code=$?
[ $code -eq 0 ] && ok "migrador (imagen) aplica migraciones desde BD vacía" || { bad "migrador falló: $(echo "$out" | head -2)"; }
out=$(docker run --rm "${HARDEN[@]}" -e MIGRATION_DATABASE_URL="postgres://db_migrator:${DB_MIGRATOR_PASSWORD}@postgres:5432/${POSTGRES_DB}" "catalogosrd/migrator:$TAG" 2>&1); code=$?
[ $code -eq 0 ] && echo "$out" | grep -Eq "aplicadas antes: ([1-9][0-9]*), ahora: \1([^0-9]|$)" && ok "migrador idempotente (segunda ejecución sin cambios)" || bad "migrador no idempotente: $out"

DB_RT="postgres://app_runtime:${APP_RUNTIME_PASSWORD}@postgres:5432/${POSTGRES_DB}"
DB_WK="postgres://app_worker:${APP_WORKER_PASSWORD}@postgres:5432/${POSTGRES_DB}"
DB_ROOT="postgres://init_admin:${POSTGRES_PASSWORD}@postgres:5432/${POSTGRES_DB}"
REDIS="redis://:${REDIS_PASSWORD}@redis:6379"

echo "== API (imagen)"
out=$(docker run --rm --name dk-api-priv "${HARDEN[@]}" -e DATABASE_URL="$DB_ROOT" -e REDIS_URL="$REDIS" "catalogosrd/api:$TAG" 2>&1); code=$?
[ $code -ne 0 ] && echo "$out" | grep -q "rol privilegiado" && ok "API (imagen) rechaza rol privilegiado (exit $code)" || bad "API arrancó con rol privilegiado"
echo "$out" | grep -qF "$POSTGRES_PASSWORD" && bad "el error de la API filtró la contraseña" || ok "el error de la API no filtra contraseñas"
docker run -d --name dk-api --network-alias api "${HARDEN[@]}" --memory 256m -p 127.0.0.1:${API_HOST_PORT}:8080 \
  -e APP_ENV=local -e LOG_FORMAT=json -e DATABASE_URL="$DB_RT" -e REDIS_URL="$REDIS" "catalogosrd/api:$TAG" >/dev/null
r=$(wait_http $API_HOST_PORT health/ready '200*'); case "$r" in *'"status":"ready"'*) ok "API (imagen, solo lectura, 256 MB) /health/ready => ready";; *) bad "API ready: $r $(docker logs dk-api 2>&1 | tail -3)";; esac
r=$(http $API_HOST_PORT api/v1/nada); case "$r" in 404*) ok "API 404 como Problem Details";; *) bad "404: $r";; esac

echo "== Worker (imagen)"
docker run -d --name dk-worker "${HARDEN[@]}" --memory 128m -e APP_ENV=local -e LOG_FORMAT=json -e POLL_INTERVAL_MS=100 -e HEARTBEAT_SECS=1 -e WORKER_ID=dk-hb \
  -e WORKER_ENABLE_TEST_JOBS=true -e DATABASE_URL="$DB_WK" "catalogosrd/worker:$TAG" >/dev/null
sleep 1
psql_as app_runtime "$APP_RUNTIME_PASSWORD" "INSERT INTO outbox_events (event_type, idempotency_key) VALUES ('test.noop','dk-ok-1')" >/dev/null
s=""; for _ in $(seq 1 40); do s=$(psql_as init_admin "$POSTGRES_PASSWORD" "SELECT state FROM outbox_events WHERE idempotency_key='dk-ok-1'"); [ "$s" = "DONE" ] && break; sleep 0.5; done
[ "$s" = "DONE" ] && ok "worker (imagen, solo lectura, 128 MB) procesa test.noop => DONE" || bad "worker no procesó: $s $(docker logs dk-worker 2>&1 | tail -3)"

echo "== Web (imagen)"
docker run -d --name dk-web "${HARDEN[@]}" --tmpfs /tmp --memory 512m -p 127.0.0.1:${WEB_HOST_PORT}:3000 \
  -e INTERNAL_API_URL="http://api:8080" "catalogosrd/web:$TAG" >/dev/null
r=$(wait_http $WEB_HOST_PORT healthz '200*'); case "$r" in 200*) ok "web (imagen, solo lectura, 512 MB) /healthz 200";; *) bad "web healthz: $r $(docker logs dk-web 2>&1 | tail -3)";; esac
r=$(http $WEB_HOST_PORT healthz/upstream); case "$r" in 200*'"upstream":"ok"'*) ok "web -> API entre contenedores: /healthz/upstream 200";; *) bad "upstream: $r";; esac
h=""; for _ in $(seq 1 30); do h=$(docker inspect -f '{{.State.Health.Status}}' dk-web 2>/dev/null); [ "$h" = "healthy" ] && break; sleep 1; done
[ "$h" = "healthy" ] && ok "HEALTHCHECK de la imagen web => healthy" || bad "HEALTHCHECK web: $h"

echo "== Cierre ordenado con SIGTERM real (Linux)"
hb_recent() { psql_as init_admin "$POSTGRES_PASSWORD" "SELECT count(*) FROM worker_heartbeats WHERE worker_id='dk-hb' AND last_seen > now() - interval '10 seconds'"; }
[ "$(hb_recent)" = "1" ] && ok "worker (imagen) registra su latido" || bad "worker sin latido reciente"
stop_timed dk-worker; secs=$STOP_SECS
sleep 1; [ "$(hb_recent)" = "0" ] && ok "worker: SIGTERM real => latido marcado como detenido" || bad "el latido sigue vivo tras docker stop"
[ "$STOP_CODE" = "0" ] && [ "$secs" -lt 10 ] && ok "worker: docker stop => exit 0 en ${secs}s (no SIGKILL)" || bad "worker: exit $STOP_CODE en ${secs}s"
docker logs dk-worker 2>&1 | grep -q "worker detenido" && ok "worker registró el cierre ordenado" || bad "worker sin log de cierre"
stop_timed dk-api; secs=$STOP_SECS
[ "$STOP_CODE" = "0" ] && [ "$secs" -lt 10 ] && ok "API: docker stop => exit 0 en ${secs}s (no SIGKILL)" || bad "API: exit $STOP_CODE en ${secs}s"
stop_timed dk-web; secs=$STOP_SECS
# serve.mjs (envoltorio) drena peticiones en curso y sale con 0; 143 o 137 serían regresión.
[ "$STOP_CODE" = "0" ] && [ "$secs" -lt 10 ] && ok "web: docker stop => exit 0 en ${secs}s (drenado, no SIGKILL)" || bad "web: exit $STOP_CODE en ${secs}s"
docker logs dk-web 2>&1 | grep -q "web detenido" && ok "web registró el cierre ordenado" || bad "web sin log de cierre"

echo "== Logs sin secretos"
leak=0; for c in dk-api dk-worker dk-web; do
  for s in "$POSTGRES_PASSWORD" "$APP_RUNTIME_PASSWORD" "$APP_WORKER_PASSWORD" "$REDIS_PASSWORD" "$DB_MIGRATOR_PASSWORD"; do docker logs "$c" 2>&1 | grep -qF "$s" && leak=1; done
done
[ $leak -eq 0 ] && ok "los logs de api/worker/web no contienen contraseñas" || bad "algún log filtró una contraseña"

echo; echo "RESULTADO: $PASS pasaron, $FAIL fallaron"
[ "$FAIL" -eq 0 ]
