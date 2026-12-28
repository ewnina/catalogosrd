#!/usr/bin/env bash
# Integración de la API (AT-01) sobre Postgres y Redis DESECHABLES, y arranque del binario real.
# Contraseñas aleatorias en memoria; no lee ni escribe .env; no imprime secretos.
set -uo pipefail
cd "$(dirname "$0")/.."
command -v docker >/dev/null 2>&1 || export PATH="$PATH:/c/Program Files/Docker/Docker/resources/bin"
command -v cargo  >/dev/null 2>&1 || export PATH="$PATH:$HOME/.cargo/bin"

rand() { python3 -c 'import secrets;print(secrets.token_urlsafe(24))'; }
export COMPOSE_PROJECT_NAME=catalogosrd-it
export POSTGRES_DB=catalog_it POSTGRES_USER=init_admin
export POSTGRES_PASSWORD="$(rand)" DB_MIGRATOR_PASSWORD="$(rand)" APP_RUNTIME_PASSWORD="$(rand)"
export APP_WORKER_PASSWORD="$(rand)" BOOTSTRAP_PASSWORD="$(rand)" REDIS_PASSWORD="$(rand)"
export POSTGRES_HOST_PORT=55433 REDIS_HOST_PORT=56380 MAILPIT_SMTP_PORT=51026 MAILPIT_UI_PORT=58026
API_PORT=58080
DC="docker compose"
FAIL=0; PASS=0
ok()  { PASS=$((PASS+1)); echo "  PASS  $1"; }
bad() { FAIL=$((FAIL+1)); echo "  FAIL  $1"; }
LOG="$(mktemp)"; WEBLOG="$(mktemp)"; API_PID=""; WEB_PID=""
cleanup() {
  [ -n "$WEB_PID" ] && kill "$WEB_PID" >/dev/null 2>&1
  [ -n "$API_PID" ] && kill "$API_PID" >/dev/null 2>&1
  $DC down -v --remove-orphans >/dev/null 2>&1; rm -f "$LOG" "$WEBLOG"
}
trap cleanup EXIT

probe() { # path -> "status body"
  python3 - "$1" <<'PY'
import sys, urllib.request, urllib.error
url = f"http://127.0.0.1:{__import__('os').environ.get('API_PORT','58080')}/{sys.argv[1]}"
try:
    r = urllib.request.urlopen(url, timeout=3); print(r.status, r.read().decode())
except urllib.error.HTTPError as e:
    print(e.code, e.read().decode())
except Exception as e:
    print("ERR", type(e).__name__)
PY
}
export API_PORT

wprobe() { # path [cookie] -> "status|location|x-frame|x-powered|content-type|x-request-id|body"
  python3 - "$1" "${2:-}" <<'PY'
import sys, http.client, os
conn = http.client.HTTPConnection("127.0.0.1", int(os.environ["WEB_PORT"]), timeout=5)
headers = {"X-Tenant-ID": "otro-tenant", "X-User-ID": "admin"}
if sys.argv[2]: headers["Cookie"] = sys.argv[2]
try:
    conn.request("GET", "/" + sys.argv[1], headers=headers)
    r = conn.getresponse(); body = r.read().decode("utf-8", "replace")[:200].replace("\n", " ")
    h = lambda n: r.getheader(n) or "-"
    print(f"{r.status}|{h('location')}|{h('x-frame-options')}|{h('x-powered-by')}|{h('content-type')}|{h('x-request-id')}|{body}")
except Exception as e:
    print("ERR", type(e).__name__)
PY
}
WEB_PORT=53000; export WEB_PORT

echo "== Servicios desechables y migración"
$DC down -v --remove-orphans >/dev/null 2>&1
$DC up -d --wait postgres redis >/dev/null 2>&1 && ok "postgres y redis healthy" || { bad "no arrancaron"; exit 1; }
export MIGRATION_DATABASE_URL="postgres://db_migrator:${DB_MIGRATOR_PASSWORD}@127.0.0.1:${POSTGRES_HOST_PORT}/${POSTGRES_DB}"
( cd apps/backend && cargo run -q -p migrator >/dev/null ) && ok "migraciones aplicadas" || bad "migrator falló"

export TEST_DATABASE_URL="postgres://app_runtime:${APP_RUNTIME_PASSWORD}@127.0.0.1:${POSTGRES_HOST_PORT}/${POSTGRES_DB}"
export TEST_PRIVILEGED_DATABASE_URL="postgres://init_admin:${POSTGRES_PASSWORD}@127.0.0.1:${POSTGRES_HOST_PORT}/${POSTGRES_DB}"
export TEST_REDIS_URL="redis://:${REDIS_PASSWORD}@127.0.0.1:${REDIS_HOST_PORT}"

echo "== Pruebas de integración (cargo test -- --ignored)"
( cd apps/backend && cargo test -q -p api --test integration -- --ignored 2>&1 | grep -E "^test |test result|panicked" )
[ "${PIPESTATUS[0]}" -eq 0 ] && ok "integration.rs" || bad "integration.rs"

echo "== Binario real"
( cd apps/backend && cargo build -q -p api ) || { bad "no compila el binario"; exit 1; }
BIN=apps/backend/target/debug/api; [ -e "$BIN.exe" ] && BIN="$BIN.exe"

# 1) Config inválida: rol privilegiado y variables faltantes => no arranca, sin filtrar secretos
out=$(env -i PATH="$PATH" DATABASE_URL="$TEST_PRIVILEGED_DATABASE_URL" REDIS_URL="$TEST_REDIS_URL" "$BIN" 2>&1); code=$?
[ $code -ne 0 ] && echo "$out" | grep -q "rol privilegiado" && ok "rechaza rol privilegiado al arrancar (exit $code)" || bad "arrancó con rol privilegiado"
echo "$out" | grep -qF "$POSTGRES_PASSWORD" && bad "el error filtró la contraseña" || ok "el error de config no filtra contraseñas"
out=$(env -i PATH="$PATH" "$BIN" 2>&1); code=$?
[ $code -ne 0 ] && echo "$out" | grep -q "falta DATABASE_URL" && ok "falla sin variables obligatorias (exit $code)" || bad "arrancó sin configuración"

# 2) Arranque normal
env -i PATH="$PATH" APP_ENV=local LOG_FORMAT=json PORT=$API_PORT \
  DATABASE_URL="$TEST_DATABASE_URL" REDIS_URL="$TEST_REDIS_URL" "$BIN" >"$LOG" 2>&1 &
API_PID=$!
for _ in $(seq 1 30); do r=$(probe health/live); case "$r" in 200*) break;; esac; sleep 0.5; done
case "$r" in 200*) ok "/health/live 200";; *) bad "/health/live: $r";; esac
r=$(probe health/ready)
case "$r" in 200*) ;; *) r="FALLO $r";; esac
for needle in '"database":"ok"' '"redis":"ok"' '"status":"ready"'; do case "$r" in *"$needle"*) ;; *) r="FALLO $r";; esac; done
case "$r" in FALLO*) bad "/health/ready: $r";; *) ok "/health/ready 200 con BD y Redis ok";; esac
r=$(probe api/v1/nada); case "$r" in 404*problem*|404*NOT_FOUND*) ok "404 como Problem Details";; *) bad "404: $r";; esac


# 2b) Web (Next.js) -> API: camino real con el servidor de producción de Next
echo "== Web -> API (next start)"
( cd apps/web && npm run build >/dev/null 2>&1 ) && ok "next build" || bad "next build falló"
( cd apps/web && INTERNAL_API_URL="http://127.0.0.1:${API_PORT}" exec node node_modules/next/dist/bin/next start -p "$WEB_PORT" -H 127.0.0.1 ) >"$WEBLOG" 2>&1 &
WEB_PID=$!
for _ in $(seq 1 40); do r=$(wprobe healthz); case "$r" in 200*) break;; esac; sleep 0.5; done
case "$r" in 200*) ok "web /healthz 200";; *) bad "web /healthz: $r";; esac
r=$(wprobe healthz/upstream); case "$r" in 200*'"upstream":"ok"'*) ok "web -> API: /healthz/upstream 200 (upstream ok)";; *) bad "healthz/upstream: $r";; esac
r=$(wprobe api/v1/health/ready); IFS='|' read -r st _ _ _ ct rid body <<<"$r"
[ "$st" = "404" ] && [ "$ct" = "application/problem+json" ] && [ "$rid" != "-" ] && ok "el BFF no expone /health/* de la API (404 problem+json con x-request-id)" || bad "BFF health: $r"
r=$(wprobe api/v1/lo-que-sea); case "$r" in 404*problem+json*) ok "ruta no listada en el BFF => 404";; *) bad "BFF no listada: $r";; esac
r=$(wprobe app/acme/dashboard); IFS='|' read -r st loc _ <<<"$r"
[ "$st" = "307" ] && [ "$loc" = "/login?next=%2Fapp%2Facme%2Fdashboard" ] && ok "/app sin sesión redirige a /login (UX)" || bad "gate sin cookie: $r"
r=$(wprobe app/acme/dashboard "__Host-session=x"); case "$r" in 200*) ok "/app con cookie de sesión navega (la API sigue siendo la autoridad)";; *) bad "gate con cookie: $r";; esac
r=$(wprobe ""); IFS='|' read -r st _ xfo xpb _ <<<"$r"
[ "$st" = "200" ] && [ "$xfo" = "DENY" ] && [ "$xpb" = "-" ] && ok "marketing 200; X-Frame-Options DENY; sin X-Powered-By" || bad "cabeceras web: $r"

# 3) BD caída con la API ya en marcha => ready 503, live sigue 200
$DC stop postgres >/dev/null 2>&1
r=$(probe health/ready); case "$r" in 503*not_ready*) ok "BD detenida => /health/ready 503";; *) bad "ready con BD caída: $r";; esac
r=$(probe health/live); case "$r" in 200*) ok "BD detenida => /health/live sigue 200";; *) bad "live con BD caída: $r";; esac
$DC start postgres >/dev/null 2>&1; sleep 4
r=$(probe health/ready); case "$r" in 200*) ok "BD recuperada => /health/ready 200";; *) bad "ready tras recuperar BD: $r";; esac

# 4) Redis caído => degradado, no 503
$DC stop redis >/dev/null 2>&1
r=$(probe health/ready); case "$r" in 200*degraded*) ok "Redis detenido => 200 degraded";; *) bad "ready con Redis caído: $r";; esac

# 5) Logs: JSON estructurado y sin secretos
grep -q '"request_id"' "$LOG" && ok "logs JSON con request_id" || bad "logs sin request_id"
leak=0; for s in "$APP_RUNTIME_PASSWORD" "$REDIS_PASSWORD" "$POSTGRES_PASSWORD" "$DB_MIGRATOR_PASSWORD"; do grep -qF "$s" "$LOG" && leak=1; done
[ $leak -eq 0 ] && ok "los logs del binario no contienen contraseñas" || bad "los logs filtraron una contraseña"

# 6) API detenida => el web sigue vivo pero /healthz/upstream marca 503
kill "$API_PID" >/dev/null 2>&1; API_PID=""; sleep 1
r=$(wprobe healthz/upstream); case "$r" in 503*'"upstream":"fail"'*) ok "API detenida => web /healthz/upstream 503";; *) bad "upstream con API caída: $r";; esac
r=$(wprobe healthz); case "$r" in 200*) ok "API detenida => web /healthz sigue 200";; *) bad "web live con API caída: $r";; esac
r=$(wprobe api/v1/lo-que-sea); case "$r" in 404*) ok "BFF responde 404 (no depende de la API para rutas no listadas)";; *) bad "BFF con API caída: $r";; esac

echo; echo "RESULTADO: $PASS pasaron, $FAIL fallaron"
[ "$FAIL" -eq 0 ]
