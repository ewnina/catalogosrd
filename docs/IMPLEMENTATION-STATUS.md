# IMPLEMENTATION-STATUS

Registro vivo de avance. Solo se anota lo ejecutado y verificado; un check sin evidencia es no completado.
Estados: TODO / DOING / BLOCKED / VERIFIED. Valores pendientes: UNKNOWN. Feature flags de terceros: `false`.

## Resumen
| Fase | Estado | Última actualización | Nota |
|---|---|---|---|
| P00 Descubrimiento | DOING | 2026-12-28 | Paquete documental revisado; entorno parcialmente verificado |
| P01 Foundation | DOING | 2026-12-28 | Iniciada por instrucción del usuario con el gate de P00 abierto (DoR no cumplida, ver `docs/P01-READINESS.md`). P01-01..06 VERIFIED (local; P01-06 también CI según el usuario, Railway sin validar); P01-07 DOING (guía y `reset-dev.sh` escritos, flujo completo sin recorrer). Todo el código está en `main`; las ramas de trabajo se eliminaron. Gate sin declarar cerrado |
| P02–P10 | TODO | — | No iniciadas; dependen del gate de P00 |

Estado del repositorio: `main` contiene P00 y P01 (PR #1, PR #2 y commits posteriores subidos directo a `main`). Sin protección de rama. Las ramas `p00-discovery` y `p01-foundation` se eliminaron tras comprobar que estaban contenidas en `main`.

## P00 — Tareas
| ID | Estado | Evidencia / bloqueo |
|---|---|---|
| P00-01 Entidad, marca, dominio, firmante | BLOCKED | Requiere respuesta del responsable de producto (D01) |
| P00-02 Revisión D01–D13 | DOING | Tabla de decisiones abajo; propietarios y fechas UNKNOWN |
| P00-03 Backlog FR-01–15, MVP congelado | DOING | Borrador en `docs/BACKLOG.md` (2026-12-28); falta aprobación del MVP por producto; issues no creados; cotizaciones de proveedores TODO |
| P00-04 Repo remoto, protección de rama, herramientas | DOING | Ver verificación de entorno; repo remoto `ewnina/catalogosrd` existe (ramas fusionadas en `main`); **sin protección de rama** ni `gh` instalado; herramientas: ver verificación de entorno |
| P00-05 Status, ADR log, datasets ficticios, retención | DOING | Borradores creados 2026-12-28, sin aprobar y sin código: `docs/adr/` (ADR-01/02 Accepted, resto Proposed), `docs/DATASETS-FICTICIOS.md`, `docs/RETENTION-POLICY.md` (plazos legales UNKNOWN hasta D09), `docs/RELEASE-CHECKLIST.md` (plantilla, ningún check marcado). Falta revisión de producto |
| P00-06 Diagramas, threat model, criterios de piloto | DOING | Borradores 2026-12-28, sin revisar por personas: `docs/FLOWS.md` (3 diagramas + 9 hallazgos UX de documento), `docs/THREAT-MODEL.md` v0.1 (30 amenazas, ninguna verificada), `docs/PILOT-CRITERIA.md` (umbrales propuestos). Falta revisión UX/seguridad humana y definir negocios piloto |

## P01 — Tareas
| ID | Estado | Evidencia (2026-12-28, comandos ejecutados) |
|---|---|---|
| P01-01 Monorepo, versiones fijadas, lockfiles | VERIFIED (local) | Backend: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (2 tests), `cargo build --workspace --locked` y ejecución del binario `api`: exit 0. Web: `npm ci` limpio, `lint`, `typecheck`, `test` (1 test), `build`: exit 0. CI aún no ejecutada (el remoto `origin` existe desde el clon; el workflow llegó en P01-06) |
| P01-02 Compose, roles DB, migración de infraestructura | VERIFIED (local, con salvedades) | `scripts/db-smoke.sh` sobre Postgres 17.12 y Redis 8.12.2 desechables (proyecto compose `catalogosrd-smoke`, volumen propio, contraseñas aleatorias en memoria): **32 pasaron, 0 fallaron**. Cubre: migración desde BD vacía e idempotente (`migrator`), 4 roles sin superuser/BYPASSRLS/createrole/createdb, sin DDL para runtime/worker/bootstrap, outbox (claim `SKIP LOCKED`, lease consistente), auditoría solo-añadir (incluso para el propietario), RLS en `idempotency_records` (sin contexto = 0 filas, WITH CHECK, contexto local a la transacción), Redis con NOAUTH y TTL, ningún puerto fuera de 127.0.0.1. También `cargo fmt/clippy -D warnings/test/build --locked`: exit 0; `cargo audit` sobre 176 crates sin hallazgos |
| P01-03 API Axum: config, pools, errores, request-id, logs, health, cierre | VERIFIED (local, con salvedades) | `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`: 20 pasaron, 0 fallaron, 5 ignoradas (las de integración), `build --locked` y `cargo audit` (217 crates) exit 0. Integración real con `scripts/it.sh` (Postgres 17.12 + Redis 8.12.2 desechables): **15 pasaron, 0 fallaron**: 5 tests `integration.rs` (ready con BD+Redis; Redis caído o con clave incorrecta => 200 degraded; conexión con superusuario => 503; BD caída => 503) y binario real (rechaza rol privilegiado y falta de variables con exit 1 sin filtrar contraseñas; `/health/live` y `/health/ready` 200; 404 Problem Details; BD detenida en caliente => ready 503 y live 200, y se recupera; Redis detenido => degraded; logs JSON con `request_id` y sin contraseñas) |
| P01-04 Next.js skeleton, BFF con allowlist, OpenAPI y cliente TS | VERIFIED (local, con salvedades) | Rust: `fmt`, `clippy -D warnings`, `build --locked`, `cargo audit` (219 crates) exit 0; 23 tests pasan, 0 fallan, 5 ignoradas (integración). Web: `lint`, `typecheck`, `next build` exit 0; **48 tests** (BFF, env, session gate, fronteras); `npm audit --omit=dev`: 0 vulnerabilidades. Contrato: `scripts/gen-api-client.sh --check` OK y 3 tests Rust que fallan si `openapi.json` se desincroniza. **`scripts/it.sh`: 26 pasaron, 0 fallaron** con Postgres/Redis desechables, binario API real y `next start`: web `/healthz` 200; web→API `/healthz/upstream` 200; el BFF no expone `/health/*` (404 problem+json con `x-request-id`); ruta no listada 404; `/app/...` sin cookie => 307 a `/login?next=...`, con cookie navega; `X-Frame-Options: DENY` y sin `X-Powered-By`; con la API detenida `/healthz/upstream` 503 y `/healthz` sigue 200 |
| P01-05 Worker lease/outbox, utilidades Redis | VERIFIED (local, con salvedades) | `cargo fmt --check`, `clippy --workspace --all-targets -D warnings`, `build --locked`, `cargo audit` (224 crates): exit 0; `cargo test --workspace`: 45 pasaron, 0 fallaron, 26 ignoradas (integración). **`scripts/it.sh`: 40 pasaron, 0 fallaron** con Postgres 17.12 y Redis 8.12.2 desechables y roles reales: `outbox.rs` 14/14 (AT-25), `redis.rs` 6/6, `worker/tests/shutdown.rs` 1/1 y binario `worker` real (ver abajo) |
| P01-06 Dockerfiles, CI, escaneos, Railway DEV/UAT | VERIFIED (local + CI; Railway sin validar) 2026-12-28 | **Verificado local:** `scripts/docker-smoke.sh` **32 pasaron, 0 fallaron** (imágenes api/worker/migrator 48-50 MB y web 363 MB; no root; sin `.env`/llaves ni secretos en capas; migrador idempotente; API, worker y web como contenedores de solo lectura, `--cap-drop ALL`, límites 256/128/512 MB; **SIGTERM real en Linux: API, worker y web salen con exit 0 en <=1 s** (la web con `serve.mjs`, ver abajo; `docker-smoke.sh` ahora 33/0)); `scripts/scan.sh`: **9 pasaron, 0 fallaron** (gitleaks sin secretos en el historial; trivy sin HIGH/CRITICAL con parche en las 4 imágenes; SBOM CycloneDX); `cargo deny check` ok (advisories, bans, licenses, sources); web `lint`/`typecheck`/48 tests/`npm audit` ok con `output: "standalone"`. **Reproducibilidad (2026-12-28):** `scripts/repro-check.sh` con dos builds `--no-cache` del stage `build` en la misma máquina/Docker: sha256 **idénticos** para api, worker y migrator (api `9418588394…`, worker `88f95bdbba…`, migrator `2e1e9fb2ae…`). Alcance: misma máquina y misma caché de imágenes base; no se comparó contra el build de CI. `scripts/it.sh` repetido tras `output: "standalone"`: **40 pasaron, 0 fallaron** (el script sigue usando `next start`, no la imagen standalone; esa se cubre con `docker-smoke.sh`). **CI:** el usuario informó que la CI de GitHub quedó en verde tras el arreglo de `db-smoke.sh` (commit `4b3c0e1`); no la vi yo ni tengo el enlace a la ejecución. **NO verificado:** Railway: borradores sin validar contra Railway (ver `infrastructure/railway/README.md`) |
| P01-07 Documentación de arranque, comandos y reset | DOING (2026-12-28) | Escritos `docs/DEV-GUIDE.md` y `scripts/reset-dev.sh` (solo sobre el proyecto compose local, exige `--yes`, rechaza `APP_ENV` no dev). **NO verificado:** el flujo manual completo de la guía y `reset-dev.sh` no se ejecutaron (borraría la BD local de desarrollo); los comandos de calidad sí están respaldados por los scripts de verificación |

Detalles y salvedades de P01-05:
- Migración `0002_outbox_replay.sql`: columna `attempts_base` (un replay reinicia el presupuesto de reintentos sin romper `UNIQUE(event_id, attempt)`). Forward-only; la 0001 no se tocó.
- `infrastructure::outbox`: `enqueue` idempotente (usa `ON CONFLICT DO NOTHING` sin objetivo y sin `RETURNING`, porque `app_runtime` solo tiene INSERT; con `ON CONFLICT (idempotency_key)` Postgres exigía SELECT y falló en la primera ejecución real), `claim` con `FOR UPDATE SKIP LOCKED` que reclama también leases vencidos (el intento anterior queda `LEASE_LOST`; con presupuesto agotado pasa a `DEAD`), `heartbeat`, `complete` (DONE + `processed_events` en una transacción), `fail` (transitorio => RETRY con backoff exponencial + jitter y `Retry-After`; permanente => DEAD; ambiguo => NEEDS_REVIEW), `replay` y un runner con timeout y heartbeat. Los motivos de fallo son `&'static str`: no pueden llevar PII ni secretos.
- Probado (AT-25, Postgres real): 30 eventos y 10 workers concurrentes sin entregas duplicadas; worker caído => otro reclama y el ack tardío del primero se rechaza; poison pill que tumba al worker => DEAD; heartbeat; reintentos hasta DEAD; ambiguo no se reintenta; `Retry-After`; replay de un evento ya procesado NO repite el efecto (deduplicación durable); timeout del handler; lease perdido en ejecución => se abandona sin ack; el evento del outbox se revierte con la transacción de dominio. Negativas de privilegios: `app_runtime` no puede leer/actualizar/borrar outbox ni ver intentos; `app_worker` no puede borrar, truncar ni alterar el esquema.
- `infrastructure::redisx`: claves `t:{uuid}:...` con segmentos de lista blanca (no admiten `:` ni comodines), caché solo con TTL (tope + jitter, valor máx. 256 KiB, sin borrado por patrón) que degrada a *miss*, y rate limit de ventana fija con Lua atómico (60 llamadas concurrentes con límite 10 => exactamente 10 permitidas) cuyo identificador debe ser un HMAC-SHA256 hex. `FailMode::Closed` con Redis caído o con contraseña incorrecta => `Unavailable`; una regla o identificador inválido nunca permite, ni con `Open`.
- Worker (`apps/backend/crates/worker`): config tipada que rechaza `postgres`/`init_admin`/`db_migrator` y roles con superuser/BYPASSRLS, sin filtrar contraseñas; job `test.noop` sin efectos, **apagado por defecto** (`WORKER_ENABLE_TEST_JOBS`) y prohibido con `APP_ENV=prod`; solo reclama los tipos que tiene habilitados. Verificado con el binario real: sin la bandera un evento queda PENDING; con ella pasa a DONE, un fallo transitorio queda en RETRY, y los logs JSON no contienen contraseñas.
- **No verificado:** SIGTERM/Ctrl+C sobre el binario (en Windows el script usa `kill`, que no es un cierre ordenado); el cierre ordenado está probado en proceso con el canal de apagado, no con la señal real. Queda para CI en Linux (P01-06), igual que en P01-03.
- **No hecho / pendiente:** señal de Redis para acelerar el polling (opcional según docs/09; el polling de PostgreSQL ya funciona solo); contexto de tenant por evento y RLS en el outbox (P02, cuando existan `tenants`); autorización y auditoría de quién puede pedir un `replay` (P02/P05); el `Secret` del worker duplica el de la API (no se pudo crear un módulo compartido `secret.rs`: una regla de permisos del proyecto bloquea ese nombre de archivo); `.env.example` sin las variables del worker (`WORKER_ID`, `POLL_INTERVAL_MS`, `LEASE_SECS`, `HANDLER_TIMEOUT_SECS`, `MAX_ATTEMPTS`, `RETRY_BASE_SECS`, `SHUTDOWN_GRACE_SECS`, `WORKER_ENABLE_TEST_JOBS`): no pude editarlo por la misma regla de permisos, queda para que lo hagas tú o me autorices.
- El runner reclama un evento por vez (así el cierre ordenado nunca deja eventos reclamados sin procesar); el procesamiento por lotes y límites por tenant/proveedor llegan con los primeros jobs reales.

Detalles y salvedades de P01-04:
- Herramientas (versiones resueltas, no de memoria): utoipa 6.0.0 (Rust), openapi-typescript 7.13.0 (pide TypeScript 5: el paquete `api-client` usa TS 5.9.3 y la web TS 6.0.3), openapi-fetch 0.17.0. Next.js 16 sustituye `middleware` por `proxy.ts`.
- `packages/api-client` exporta **solo tipos** (`paths`, `components`, `Problem`); cada consumidor crea su cliente. Se descartó un paquete con dependencias de ejecución para evitar resolución de módulos entre carpetas (no se usan npm workspaces). Consecuencia: en CI hay que ejecutar `npm ci` en `apps/web` y en `packages/api-client` (este último solo para regenerar/comprobar).
- BFF (`src/server/bff/forward.ts`): allowlist de rutas y métodos (deny-by-default, **lista vacía en P01**); solo reenvía cabeceras permitidas (descarta `X-Tenant-ID`, `X-User-ID`, `X-Role`, `Authorization`, `X-Forwarded-*`, `Host` y `X-Request-Id` del cliente); destino fijo `INTERNAL_API_URL`; segmentos de ruta validados (`..`, `%`, `/`, `\`, NUL, controles); sin seguir redirecciones (una 3xx de la API => 502 sin `Location`); timeout 15 s; límite de cuerpo 1 MiB (por `Content-Length` y en streaming); respuesta solo con cabeceras permitidas, todos los `Set-Cookie` y `no-store`.
- Guard de sesión: solo navegación (UX); cookie `__Host-session` (docs/05). Protege `/app/*` y `/platform/*`. La API sigue siendo la autoridad.
- Sin Prisma ni acceso a BD desde Next; una prueba estática lo vigila, junto con que ningún componente de cliente importe `@/server/*` y que no haya `NEXT_PUBLIC_*` con aspecto de secreto.
- **No hecho / pendiente:** Tailwind y shadcn/ui (README) se difieren a P02-05 (UX real); CSP completa con nonce (P02/P04; ahora solo `frame-ancestors`, `base-uri`, `object-src`); Playwright/`test:e2e` aún no existe (el camino web→API se verifica con `scripts/it.sh`, no con navegador); validación de cabecera `Host`/proxy de confianza y webhooks con bytes exactos (rutas propias en P06–P08); `Origin` se reenvía pero la comprobación CSRF/Origin es de la API (P02).
- El frontend solo tiene páginas marcador (inicio, `/login`, `/app/[tenant]/dashboard`); sin revisión de accesibilidad (AT-29 llega con la UX real).

Detalles y salvedades de P01-03:
- Crates (versiones resueltas con `cargo add`, no de memoria): axum 0.8.9, tokio 1.55.1, tower 0.5.3, tower-http 0.7.1, tracing-subscriber 0.3.24, sqlx 0.9.1, redis 1.8.6.
- Errores RFC 9457 (`application/problem+json`) con `code` y `request_id`; el `type` usa `https://example.invalid/problems/...` hasta resolver D01 (dominio).
- Readiness: BD obligatoria y el rol de conexión debe NO ser superusuario ni BYPASSRLS (consulta a `pg_roles`); Redis ausente => `degraded` (200). La config además rechaza al arrancar los usuarios `postgres`, `init_admin` y `db_migrator`.
- Redacción: los logs solo registran método, ruta (sin query), estado, latencia y request id; probado con query/Authorization/Cookie sintéticos. `Debug` de config y errores de config no revelan secretos.
- Cierre ordenado: probado **en proceso** (requests en vuelo terminan; se fuerza el cierre al vencer la gracia). **No verificado:** el camino real de SIGTERM (compilado solo para unix) ni Ctrl+C sobre el binario en Windows; queda para CI en Linux (P01-06).
- Límite de cuerpo: `Content-Length` excedido => 413 Problem; los cuerpos en streaming los corta `DefaultBodyLimit` de axum con su respuesta por defecto (no Problem). Se revisará al existir rutas con cuerpo (P02).
- Las comprobaciones de Redis abren una conexión por consulta; la utilidad con pool/namespaces es P01-05.
- Sin OpenAPI todavía (P01-04); el router `/api/v1` solo tiene el fallback 404.

Salvedades de P01-02:
- `.env.example` tenía un superusuario de init con nombre inválido (`pg_` reservado); el usuario lo corrigió a `init_admin` (2026-12-28). Verificado de forma funcional, sin leer el archivo (reglas sobre `.env`): `docker compose config -q` OK y `docker compose up -d --wait postgres redis` con el `.env` generado por el usuario con `scripts/init-env.sh` deja ambos servicios healthy.
- Imágenes fijadas: `postgres:17.12-alpine`, `redis:8.12.2-alpine`, `axllent/mailpit:v1.35.1` (Mailpit está definido en compose pero no fue ejercitado por el smoke).
- Almacenamiento S3 de desarrollo **diferido a P03-04** (no se usa antes y la imagen no está elegida); desvío respecto al texto de P01-02.
- `sqlx-cli` no pudo compilarse (fallo de build scripts en `cargo install`); no es necesario porque las migraciones corren con el binario `migrator` (sqlx 0.9.1). `cargo-audit` 0.23.0 y `cargo-deny` 0.22.3 instalados; falta `deny.toml` (P01-06).
- `scripts/init-env.sh` lo ejecutó el usuario (no el asistente, por las reglas sobre `.env`); su resultado sirvió para el arranque descrito arriba.
- Tablas de infraestructura creadas: outbox_events, job_attempts, processed_events, idempotency_records, platform_audit_logs. `webhook_routes` se crea en P06 (depende de conexiones). Sin FK a `tenants` hasta P02.
- El rol `audit_writer` de docs/04 no se crea todavía (P02).

Versiones fijadas: Rust 1.101.0 (`rust-toolchain.toml`, edition 2024, resolver 3); Node 24 (`.nvmrc`, `engines >=24 <25`); Next.js 16.5.3, React 19.3.1, TypeScript 6.0.3 (eslint-config-next exige TS <6.1), Vitest 5.1.2, ESLint 9.39.5 exacto. Cargo.lock y package-lock.json versionados.

Notas P01-01:
- En esta máquina el host de rustup por defecto es MSVC, sin linker. Se usa `rustup override set 1.101.0-x86_64-pc-windows-gnu` en `apps/backend` (configuración local de rustup, no versionada). Se auto-instaló también el toolchain `1.101.0-x86_64-pc-windows-msvc` al leer el archivo de toolchain; sin uso.
- ESLint 9.39.5 aparece como deprecado por npm. ESLint 10 corre, pero los plugins de `eslint-config-next` declaran peer hasta v9; se mantiene 9 hasta que Next lo soporte. Riesgo abierto.
- Lints del workspace: `unsafe_code = forbid`, `unwrap_used`/`expect_used = deny`.
- Las dependencias entre crates se añadirán cuando se usen (cargo avisa de dependencias sin usar).
- `test:e2e` (Playwright) se define en P01-04; `cargo audit/deny` en P01-06.

## Verificación de entorno (2026-12-28, Windows 11, comandos ejecutados)
| Herramienta | Resultado |
|---|---|
| git | 2.56.1.windows.2 |
| node | v24.15.0 |
| npm | 11.12.1 |
| rustc / cargo | 1.101.0 (en `~/.cargo/bin`, no está en el PATH del shell del agente) |
| docker / docker compose | Docker 29.10.2 / Compose v5.8.1 (Docker Desktop 4.103.0 vía winget, 2026-12-28); daemon verificado 2026-12-28: server 29.10.2, `docker run --rm hello-world` exit 0 (docker no está en el PATH del shell del agente; ruta `C:\Program Files\Docker\Docker\resources\bin`) |
| psql | NO instalado |
| gh (GitHub CLI) | NO instalado |

Pendiente: psql y gh siguen sin instalar (no bloquean P01; gh solo si se autoriza repo remoto). Verificado 2026-12-28: Next.js 16.5.3 exige node >=20.9.0 (`npm view next@16 engines`), por lo que Node 24.15.0 cumple. Rust usa toolchain gnu (gcc de MSYS2); no hay MSVC. Faltan cargo-audit, cargo-deny y sqlx-cli. Detalle en `docs/P01-READINESS.md`.

## Decisiones bloqueantes (D01–D13)
Todas sin propietario ni fecha asignados. Estado según `docs/00-DECISIONS.md`.

| ID | Tema | Estado | Bloquea |
|---|---|---|---|
| D01 | Marca, dominio, entidad legal, RNC, soporte | UNKNOWN | Producción (DNS, contratos) |
| D02 | Personas físicas y empresas | Propuesto | Identidad |
| D03 | Varios negocios/sucursales por cuenta | Propuesto (sí) | Modelo tenant |
| D04 | Autenticación y proveedor de correo | Propuesto; correo UNKNOWN | Producción |
| D05 | Región Railway, presupuesto, RPO/RTO | UNKNOWN | Producción |
| D06 | Política de cobro y planes | Propuesto, no definitivo | P05 comercial |
| D07 | Proveedores: Meta, AZUL/CardNET, PSFE, email, KMS | UNKNOWN | Gates P06–P08 |
| D08 | Responsable de reembolsos/soporte/incidentes | Propuesto | Contratos |
| D09 | Retención, consentimiento, términos (asesor legal) | UNKNOWN | Producción |
| D10 | Modo de stock | Propuesto | P07 |
| D11 | Política e-CF, impuestos, redondeos | UNKNOWN | P08 |
| D12 | Facturación propia del SaaS | UNKNOWN | P08/P09 |
| D13 | Fuentes y derechos de imágenes compartidas | UNKNOWN | Activos reales R1 |

Se puede avanzar con mocks y configuración; no se inventan credenciales, tarifas, impuestos ni autorizaciones.

## Riesgos abiertos
- Toolchain incompleto en la máquina de desarrollo (arriba).
- Decisiones legales/fiscales (D09, D11) sin responsable.
- Aprobaciones externas (Meta, adquirente, PSFE) sin iniciar.

## Pendiente siguiente
1. Responsable de producto: responder D01, D04, D05 y confirmar alcance MVP.
2. Decidir si se instala gh / se autoriza repo remoto (Docker verificado).
3. Revisar y aprobar `docs/BACKLOG.md` (alcance MVP R1 y estimaciones) y el estado de los ADR.
4. Revisar datasets, política de retención (requiere asesor legal, D09) y checklist por release.
5. Revisar `docs/FLOWS.md`, `docs/THREAT-MODEL.md` y `docs/PILOT-CRITERIA.md`; decidir si las brechas de la sección 5 del threat model se incorporan a `docs/04` y `docs/16`; identificar negocios piloto.
6. Cierre del gate de P00: aprobación del MVP, responsables de decisiones y registro de fecha/evidencia.

Detalles y salvedades de P01-06 (2026-12-28):
- **Remoto:** `origin` = `https://github.com/ewnina/catalogosrd.git` (clonado el 2026-12-28; antes este documento decía "sin remoto", era incorrecto). `p01-foundation` se subió el mismo día por instrucción del usuario. Siguen sin existir: protección de rama, `gh`, y cualquier ejecución de CI.
- **Imágenes base (por digest):** `rust:1.100.1-slim-trixie` + rustup instala **1.101.0** (Docker Hub aún no publica `rust:1.101.0`; el proyecto exige `rust-version = 1.101`); runtime `gcr.io/distroless/cc-debian13:nonroot`; web `node:24-bookworm-slim`. Se descartó `distroless/cc-debian12`: trivy halló `libc6` (CVE-2026-136270) y `libssl3` (CVE-2026-84782) HIGH con parche ya publicado que esa base aún no incluía.
- **Web:** se eliminan npm/npx/corepack de la imagen de runtime (la base trae `tar` 7.5.22 vulnerable dentro de npm; 22 HIGH).
- **Web/SIGTERM (resuelto):** el `server.js` standalone de Next no maneja SIGTERM (exit 143 sin drenar). La imagen arranca ahora `serve.mjs` (`apps/web/serve/`), que registra los `http.Server`, deja de aceptar conexiones, espera las peticiones en curso (cierra las keep-alive inactivas) y sale con 0; al vencer `SHUTDOWN_GRACE_SECS` (10 s) corta y sale con 1. Cubierto por `src/server/shutdown.test.ts` (petición en curso termina, no acepta nuevas, exit 0) y por `docker-smoke.sh`. Salvedad: depende de que Next cree el servidor con `http.Server.listen`; si un cambio de Next lo rompiera, el smoke fallaría.
- **Heartbeat del worker (2026-12-28, hecho por instrucción del usuario):** migración `0003_worker_heartbeats.sql` (`app_worker` SELECT/INSERT/UPDATE, `app_runtime` solo SELECT, nadie DELETE; CHECKs sobre `worker_id`/`version`; hora siempre de la BD). El worker latido cada `HEARTBEAT_SECS` (15, máx. 30) desde una tarea aparte del bucle de eventos y marca el latido como detenido al cerrar. `/health/ready` añade `checks.worker` = `ok`/`none`/`unknown` (ventana 60 s); informativo salvo `WORKER_HEARTBEAT_REQUIRED=true` en la API, que degrada (200 `degraded`), nunca 503. OpenAPI y cliente TS regenerados. **Evidencia:** `it.sh` 43/0 (heartbeat.rs: upsert sin duplicar, vencido/detenido no cuentan, privilegios mínimos, CHECKs; API informa el worker; worker real latiendo), `db-smoke.sh` 32/0, `docker-smoke.sh` 35/0 (SIGTERM real en Linux marca el latido como detenido), unitarias de decisión (`decide`) y de config. **Salvedades:** no hay supervisor/reinicio (lo hace la plataforma); la tabla crece una fila por `WORKER_ID` distinto y su poda es tarea de operador (sin DELETE para el runtime); el worker sin latido no detiene el procesamiento de eventos (el latido es observabilidad, no control); en Windows `kill` no es cierre ordenado, así que ahí no se prueba el retiro.
- **Pendiente de la fase:** supervisor/reinicio del worker (plataforma) y probe HTTP del worker; worker sin probe HTTP; `.env.example` sin las variables del worker (la regla de permisos del proyecto bloquea editarlo); acciones de GitHub fijadas por SHA resueltos con `git ls-remote` el 2026-12-28 (checkout v7.0.1, setup-node v7.2.0, upload-artifact v7.0.2); gitleaks escanea el historial git, no el árbol de trabajo sin commit; trivy usa `--ignore-unfixed` (los hallazgos sin parche no bloquean y no están tratados).
- `deny.toml`: sin excepciones; `multiple-versions = warn` (duplicados de dependencias transitivas, sin acción).
