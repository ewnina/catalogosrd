# 14 — Despliegue, CI/CD, monitoreo y operaciones

## Entornos y servicios
LOCAL Docker Compose (PG, Redis, S3-compatible dev o R2 sandbox, correo sink). DEV Railway, UAT/staging Railway y PROD Railway, redes privadas, DBs y secrets separados. GitHub repo privado, PR feature→develop para DEV y release candidate UAT → main tag PROD (gates y aprobación humana, branch protection). No escribir a DB PROD desde CI ordinario. Region única inicial cerca de usuarios y dependencias; validar latencia desde RD.
Railway project por ambiente (o environments aislados), servicios web (public domain), api, worker, postgres, redis (todos privados salvo web), migrator como pre-deploy command del API. R2 fuera de Railway, buckets por env y tipo. No abrir puertos PG/Redis al público ni usar public URLs para tráfico interno. Railway private networking disponible en runtime/predeploy, no build; bind API al PORT e interfaz compatible IPv4/IPv6. Secrets en Railway y KMS aprobado. Railway Redis default single node: evaluar respaldo/HA explícitos; PostgreSQL backups/restore verificados, no asumir HA o retención.
Build imágenes multi-stage reproducibles, usuario no root donde posible, deps pinned, cargo build --locked --release, npm ci + build, Next standalone output si validado, health probes, graceful shutdown. Web /healthz; API /health/live /health/ready; worker heartbeat en DB y supervisor. Readiness comprueba DB y dependencias obligatorias; Redis degradación según política y alertas, no bloquear todo tráfico catálogo si fallback seguro. Web proxy comprueba upstream. Timeouts y límites.
Deploy rolling API compatible con versión web/worker anterior; pre-deploy migrator dentro red privada con rol separado y lock, abort si falla. Si Railway env vars hacen imposible separar rol migrator de runtime, servicio migrator dedicado de alcance mínimo; no dar DDL a API. Expand-contract, backup antes, deploy canario/rollback binario compatible y forward-fix DB; no downgrade destructivo automático.

## Variables (placeholders solamente)
| Env var | Servicio | Notas |
|---|---|---|
| APP_ENV, LOG_LEVEL, PORT | all/applicable | no datos sensibles |
| PUBLIC_BASE_URL, INTERNAL_API_URL | web | absolute server-only internal; no URL arbitraria |
| ALLOWED_ORIGINS, TRUSTED_PROXY, COOKIE_CONFIG, SESSION_TTLS | api | allowlist por env; no wildcard |
| DATABASE_URL, REDIS_URL | api/worker | runtime least privilege y DNS interno |
| MIGRATION_DATABASE_URL | migrator | solo DDL job |
| BOOTSTRAP_DATABASE_URL | bootstrap narrowly scoped | no privilege global |
| KMS_KEY_ID / KMS_AUTH | api/worker | definir proveedor aprobado; nunca key raw repo |
| R2_ACCOUNT_ID, R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY, R2_BUCKET_STAGING, R2_BUCKET_PUBLIC, R2_BUCKET_PRIVATE, R2_BUCKET_FISCAL, MEDIA_PUBLIC_BASE_URL | api/worker | bucket-scope keys; separate if applicable |
| META_APP_ID, META_APP_SECRET, META_CONFIG_ID, META_API_VERSION, META_REDIRECT_URI | backend | state/callback exactos; tenant tokens cifrados DB |
| PAYMENT_PROVIDER_*_BASE | backend | hosts fijos sandbox/prod, no shared merchant key |
| FISCAL_PROVIDER_*_BASE | backend | issuer creds cifradas; no certificado raw |
| MAIL_PROVIDER_API_KEY, MAIL_FROM | api/worker | test sink/local |
| FEATURE_SOCIAL_LIVE, FEATURE_PAYMENTS_LIVE, FEATURE_FISCAL_LIVE | backend | false por default; additional tenant gate |
| OTEL_EXPORTER_* (si disponible) | all | no PII/raw tokens |

Railway variable references p.ej. DATABASE_URL referenciar variable privada de Postgres del proyecto; confirmar nombre del servicio/config antes. Nunca exponer DB creds NEXT_PUBLIC. Local .env.example sin valor real. Rotar secretos y evidenciar. Fuentes docs/17.

## GitHub Actions
PR: checkout minimal permissions, pin action versions, Rust fmt/clippy/test workspace, integration PG+Redis services, DB migrate fresh/upgrade, cargo audit/deny, dependency scanning, npm ci/lint/typecheck/test/build, generate OpenAPI and TS diff; Playwright E2E con mocks. Scan container/SBOM, secret scanning. Fail con any gate, exception security por aprobación formal y fecha. Artefactos y logs no secretos. 
Merge develop -> DEV; release tags -> UAT deploy + smoke; main release PROD approval, migration, health check, smoke no external charge; rollback if SLO error. Deploy secrets por env, least privilege, sin PR fork tokens. No real webhooks/pagos en CI. Registrar changelog commit, image digest, migrations, config version, test report.
 
## Cloudflare
DNS custom public app and published media, TLS full(strict) con origen válido, WAF/rate compatible plan, no confiar IP header si origin accesible directo; restringir origen según Railway supported y verificar origin/auth, no asumir WAF única barrera. CDN sólo público, cache key canonical host/path/query/version; R1 sólo medios aprobados, no cachear HTML ni puntero de publicación en edge hasta tener invalidación comprobada. No admin/auth/preview/checkout/webhook/PII. Purge by URL/tag if plan supports, retry with outbox. R2 bucket publico custom domain; privados presigned expiry. DNS/Meta callback whitelist y UAT sandbox. HSTS tras verificar HTTPS, CSP, X-Content-Type-Options, Referrer-Policy, frame-ancestors.

## Operaciones y métricas
Prometheus/OpenTelemetry/tracing structured logs y error tracking compatible; no PII ni payload fiscal raw. Correlation request_id, event_id, provider ref pseudonymized. Dashboard p95,p99, uptime/error rates, DB pool/timeouts/space, Redis hit/evict/latency, queue age/dead, R2 errors, payment reconciled mismatch, fiscal rejected/conditional/pending, certificate/token expiry. Alertas al soporte, thresholds iniciales 5xx>2% 5min (calibrar), queue oldest>5min (por tipo), failed jobs, expiry <14d, DB disk >80%; incident response. Logs append-only fiscal/audit con acceso mínimo; retención contractual/legal.
Costo: Railway factura consumo CPU/RAM/egress/storage, R2 computa storage y requests con tier vigente, PSFE costos por RNC/doc negociados, mail/WAF/KMS/monitor. No fijar precios en código ni asumir gratis. Presupuesto inicial propuesto y límites/alerts, escala por medición. 
Sizing orientativo no benchmark: web 512MB, API Rust 256MB, PG 512MB, Redis 128MB, worker 128MB, ajustar por import/imagen y carga; RAM suma 1.5GB. P09 revisar límites, CPU, HA y presupuesto.

## Backups / RPO/RTO / retention
PG respaldo automatizado cifrado y restore a entorno aislado; si P07/P08 política exige PITR o replica, adquirir capacidad y ensayar; backups R2 private/fiscal con versionado/replicación/export según soporte/contrato, checksum y acceso; Redis cache recreable, si durable sessions no única copia, backup según modo. P00 catálogo RPO 24h RTO 4h propuestos; antes P07/P08 definir más estricto con asesor, PSFE y negocio; probar restauración de DB+artifacts y reconciliación jobs/remote side-effects; no repetir pagos/e-CF restaurados. No asegurar RTO no medido. Calendario retención especialmente fiscal y PII aprobado D09. 
Runbooks:
- Redis down: activar fallback lectura con rate edge y DB pool; rutas críticas fail closed/DB; reparar, invalidar cache, verificar sesiones.
- DB down: 503 para mutaciones; no generar números ni pagos; restaurar/failover, reconcile provider & fiscal pending.
- R2 down: detener upload/publicación parcial, conservar drafts, retry safe; no RI falso.
- Provider timeout: circuito, pending/contingency, reconcile antes de reintentar; alerta; no fail open ni doble transacción.
- Leak/security: revoke sessions/keys, disable integrations, freeze affected tenant, preserve redacted evidence, notify según obligaciones, rotate, post-mortem.
- Bad release: stop deploy, rollback compatible, gate smoke y verify schema; no auto DROP.
- Tenant termination: suspender, export autorizado, retener fiscal y consent, eliminar PII/media no retenido según política.

## Operación de biblioteca y pipeline
R2 originales privados + derivados publicados y metadata/rights en PG, validar backup/restore/checksum/refs. Medir bytes de originales/derivados por scope, dedup, transferencia, operaciones R2 y tiempo CPU/memoria del worker; configurar límite por tenant/cola y presupuesto, revisar en P09 antes de escalar. Quota de referencias compartidas separada de bytes físicos propios. Alertas de calidad/fail, expiración derechos, purga CDN fallida, queue age y cleanup. Runbook retiro global, placeholder, aviso a afectados, evidencia de purge con ventana medida; sin prometer recuperar copias descargadas. Ver docs/19.
