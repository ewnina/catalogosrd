# Guía de desarrollo local (P01-07)

Solo para desarrollo local con datos ficticios. No usar contra servicios reales ni producción.
Los binarios de Rust **no leen `.env`**: las variables deben estar en el entorno del proceso. Nunca imprimas ni
pegues sus valores en tickets, logs o commits.

## 1. Requisitos
Rust (toolchain fijado en `rust-toolchain.toml`), Node 24 + npm, Docker con Compose, Python 3 (scripts), Git Bash en Windows.

## 2. Primer arranque
1. `scripts/init-env.sh` crea `.env` con contraseñas aleatorias desde `.env.example` (no sobrescribe uno existente, no imprime secretos).
2. Servicios: `docker compose up -d --wait postgres redis mailpit` (puertos solo en `127.0.0.1`).
3. Migraciones (runner dedicado, rol `db_migrator`, nunca en el build ni en el arranque de la API):
   `cd apps/backend && cargo run -p migrator` con `MIGRATION_DATABASE_URL` en el entorno.
   Es idempotente; informa «aplicadas antes: N, ahora: M».
4. API: `cd apps/backend && cargo run -p api` (rol `app_runtime`; variables `DATABASE_URL`, `REDIS_URL`; opcionales `BIND_HOST`, `PORT` (8080), `LOG_FORMAT`, `LOG_LEVEL`, `REQUEST_TIMEOUT_SECS`, `BODY_LIMIT_BYTES`, `SHUTDOWN_GRACE_SECS`).
5. Web: `cd apps/web && npm ci && INTERNAL_API_URL=http://127.0.0.1:8080 npm run dev` (puerto 3000).
6. Worker (opcional): `cd apps/backend && cargo run -p worker` (rol `app_worker`; `DATABASE_URL`, `REDIS_URL`). El job `test.noop`
   solo se registra con `WORKER_ENABLE_TEST_JOBS=true` y está prohibido con `APP_ENV=prod`.
   El worker renueva su latido en `worker_heartbeats` cada `HEARTBEAT_SECS` (15 por defecto, máx. 30) desde una tarea aparte, y lo marca
   como detenido al cerrar. Una fila por `WORKER_ID`: con ID generado (uno por arranque) la tabla crece; la poda de filas antiguas
   (`DELETE ... WHERE last_seen < now() - interval '30 days'`) es tarea de operador con un rol que tenga DELETE, no del runtime.

Los roles `postgres`/`init_admin`/`db_migrator` son rechazados por API y worker al arrancar; el rol de runtime no es superusuario ni `BYPASSRLS`.

## 3. Salud
- `GET /health/live`: proceso vivo, sin dependencias.
- `GET /health/ready`: comprueba PostgreSQL y Redis. Responde 503 (`not_ready`) si la BD falla o el rol es privilegiado; con Redis caído responde 200 `degraded`.
  `checks.worker` informa `ok` (algún worker con latido en los últimos 60 s), `none` o `unknown` (no se pudo consultar). Es solo
  informativo: con `WORKER_HEARTBEAT_REQUIRED=true` en la API, `none`/`unknown` pasan el estado a `degraded` (nunca a 503).
  En desarrollo sin worker déjalo en `false` (por defecto). Ejemplo sano: `{"status":"ready","checks":{"database":"ok","redis":"ok"}}`.
- Web: `GET /healthz` (propio) y `GET /healthz/upstream` (comprueba la API).

## 4. Comandos de calidad
| Área | Comando |
|---|---|
| Rust formato | `cargo fmt --all -- --check` |
| Rust lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Rust tests | `cargo test --workspace` (los de integración están `#[ignore]`; los corre `scripts/it.sh`) |
| Dependencias | `cargo audit`, `cargo deny check` (en `apps/backend`) |
| Web | `npm run lint`, `npm run typecheck`, `npm test`, `npm run build` (en `apps/web`) |
| Cliente API | `scripts/gen-api-client.sh` (regenera) y `scripts/gen-api-client.sh --check` (falla si hay deriva) |
| BD + Redis desechables | `scripts/db-smoke.sh` |
| Integración (API, web, worker, outbox, Redis) | `scripts/it.sh` |
| Imágenes (no-root, sin secretos, SIGTERM) | `scripts/docker-smoke.sh` |
| Escaneos (gitleaks historial, trivy HIGH/CRITICAL, SBOM) | `scripts/scan.sh` |
| Build reproducible | `scripts/repro-check.sh` (dos builds sin caché; compara sha256) |

Los scripts de integración usan proyectos compose y volúmenes propios (`catalogosrd-smoke`, `catalogosrd-dk`, …) con
contraseñas aleatorias en memoria; no tocan tu base de desarrollo.

## 5. Cierre ordenado (graceful kill)
API y worker atienden SIGTERM/Ctrl-C: dejan de aceptar trabajo, terminan lo en curso hasta `SHUTDOWN_GRACE_SECS` y salen con 0.
El worker termina el evento en curso antes de salir; si muere en seco, el lease expira y otro worker reintenta (entrega *at-least-once*,
dedup en `processed_events`). Salvedad conocida: la web (Next standalone) no drena peticiones con SIGTERM y sale con 143.

## 6. Reset de datos de prueba
`scripts/reset-dev.sh --yes` elimina contenedores **y volúmenes** del proyecto compose local (`catalogosrd`) y los recrea vacíos;
luego vuelve a ejecutar el migrador (paso 2.3). Rechaza proyectos que no sean locales de este repo y `APP_ENV` distinto de dev/local/test.
Sin `--yes` no hace nada. Solo para datos ficticios: nunca lo ejecutes apuntando a un entorno compartido.
Para vaciar solo Redis (caché descartable): `docker compose exec redis sh -c 'redis-cli FLUSHDB'`.

## 7. Problemas frecuentes
- `DATABASE_URL no se pudo interpretar` / `invalid port number`: quedaron marcadores `<...>` sin sustituir; define variables reales.
- `/health/ready` en 503: Postgres no está sano (`docker compose ps`) o el rol/contraseña no coincide con el inicializado en el volumen.
  Si cambiaste contraseñas en `.env` después de crear el volumen, haz reset (sección 6).
- Puerto ocupado: ajusta `POSTGRES_HOST_PORT`, `REDIS_HOST_PORT`, `MAILPIT_*` o `PORT`.

## 8. Alcance y estado
Los comandos de las secciones 2–5 están respaldados por los scripts de verificación listados; el flujo manual paso a paso y
`reset-dev.sh` **no se han ejecutado de principio a fin** (ver `docs/IMPLEMENTATION-STATUS.md`).
