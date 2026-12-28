# P01 — Infraestructura y fundamentos Rust + Redis

**Entrada:** P00 green. **FR:** 13. **AT:** 01,02,25. **Esfuerzo:** 4–7 días. Leer docs/02,03,04,09,14,16.

## Implementación ordenada
- [ ] P01-01: crear monorepo apps/web y apps/backend Cargo workspace con domain/application/infrastructure/API/worker/migrator, scripts y CI. Pin Rust estable, edition compatible, Node LTS para Next16, Cargo.lock/package-lock y .gitignore. Documentar tool versions.
- [ ] P01-02: Docker Compose para postgres redis (volúmenes dev, sin puertos públicos; bind local si se necesita), S3 dev/sandbox, email sink opcional. Healthchecks y .env.example sin secretos. Roles db_migrator/app_runtime/app_worker/bootstrap acotado; migrations de infra (outbox/idempotency, audits) versionadas y smoke con DB vacía.
- [ ] P01-03: API Axum router v1, config typed startup validate env, connection pools SQLx y Redis manager, error Problem Details, request-id, structured logging/redaction, body limit, timeout, graceful shutdown, liveness/readiness. Port Railway configurable.
- [ ] P01-04: Next.js App Router UI skeleton, layout marketing/admin, rutas no públicas de dashboard hasta sesión, server API client + BFF allowlist y health. No DB client. Generar OpenAPI y TS client de baseline.
- [ ] P01-05: worker lease/outbox minimal con job test y durable dedup; Redis cache/rate utility, namespaces y config; test crash/lease expiry, duplicate. No jobs live.
- [ ] P01-06: multi-stage Dockerfiles user non-root, GitHub Actions lint/tests/build, DB/Redis ephemeral, security scan, artifacts sin secretos. DEV/UAT skeleton config Railway sin prod. 
- [ ] P01-07: documentar dev start, comandos, migrations, health, graceful kill y reset datos test.

## Entregables
Repo reproducible, config, DB infra, health endpoints, worker job de prueba, CI y OpenAPI base. No migraciones en build, runner dedicado. 
## Acceptance / evidencias
- AT-01 local start en entorno limpio: DB/Redis reachable por Rust, web→API; readiness fail si DB no accesible; Redis policy degradada; sin DB pública.
- AT-02 comandos documentados ejecutados; CI PR green y tests dep; secrets scan.
- AT-25 crash job duplicate, lease recover, replay no efectos no críticos; status durable.
Gate: no avanzar si roles runtime son superuser o hay secretos hardcoded, si build no reproducible, o si API worker falla shutdown. Siguiente: [P02](P02-IDENTITY.md).
