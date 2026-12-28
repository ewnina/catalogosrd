# 09 — Redis, caché y procesamiento asíncrono

## Redis
Privado, ACL y contraseña, TLS si red/contrato lo exige, límites de memoria, métricas. Railway Redis single-node inicial no implica HA; decidir persistencia/HA según impacto. Para MVP una instancia con namespaces; si mezcla caché y sesiones con presión/eviction, separar instancias o mantener sesiones sólo cache con fallback PostgreSQL. No usar una política que inadvertidamente haga perder controles de seguridad: monitor evictions; fail closed rate/auth si autoridad no disponible. No persistir PII innecesaria ni secretos de larga duración, no KEYS/FLUSHALL en prod.

| Key ejemplo | TTL inicial | Fuente / política |
|---|---|---|
| t:{tenant}:pub:{publication}:list:{filterhash} | 120s ± jitter | snapshot DB |
| t:{tenant}:pub:{publication}:item:{slug} | 300s | DB published |
| route:{slug}:{catalog} | 15s o sin cache para revocación | DB route enabled; purge inmediata |
| sess:{hash} | 60s máx y <= expiración | session DB; revocación y permisos vigentes verificados DB en toda ruta protegida |
| rate:{scope}:{hmac_identifier}:{window} | window | script atómico; no PII raw |
| t:{tenant}:quota:{period}:{feature} | 60s | durable counters DB, no autoridad única |
| t:{tenant}:fiscal_token:{issuer}:{env} | <= provider expiry - safety | token breve sólo si aprobado, cache aislada |
| t:{tenant}:media:search:{queryhash} | 30s | datos propios, versionado, autorización previa |
| library:approved:{approval_revision}:{queryhash} | 30s | sólo proyección G aprobada; validar rights en PG al resolver/seleccionar/publicar |
| worker:signal:{queue} | breve | hint; durable queue PG |

Cache-aside: authorize + publication pointer active -> get -> miss -> DB -> set TTL; single flight por key/lock token con TTL y safe release opcional; DB protegida por pool/rate. Invalidate tras commit por outbox, key con versión evita datos de borrador, ruta/suspensión verificada DB en acceso crítico. Evitar wildcard purge, usar versioning, deletes de keys específicas. No cache privada CDN; etiquetas/cache key version+slug/currency. Redis outage: catálogos leen DB dentro límites, 503 cuando saturado, no omitir rate/auth para rutas críticas; jobs continúan polling PG; alarmar.

## Outbox y worker
Cada mutación crítica inserta evento outbox dentro de misma transacción de dominio (ej. product.published, media.process, import.confirm, social.publish, order.payment.confirmed, fiscal.submit). Estado PENDING -> LEASED -> DONE / RETRY / DEAD/NEEDS_REVIEW. available_at y lease_until, token de claim. Claim atómico con SELECT ... FOR UPDATE SKIP LOCKED en transacción corta, commit antes de ejecutar I/O externo. Poll interval inicial 1–5s, Redis signal opcional acelera, nunca reemplaza polling. Worker abre contexto T por evento, valida estado/permiso aplicable y feature flag, revocación de cuenta. Lease heartbeat y compare token para ack; si expira otro worker reclama. No asumir exactly once.

Reintento: backoff exponencial con jitter, respeta Retry-After y rate provider, max configurable (ej. 5) y clasificación: transient timeout/429/5xx, permanent invalid/auth/rejected, ambiguous external outcome -> reconcile/query before retry. Guardar intento/redacted reason; DLQ/review, replay por admin autorizado con idempotency; no reemisión fiscal/pago sin consulta previa. 
Handler: durable idempotency per consumer/event, si proveedor soporta idempotency key enviar misma, persistir remote reference ASAP, verificar estado en retry. No hacer llamada externa dentro transaction; al recibir resultado transacción actualiza estado/outbox. Acknowledge sólo resultado durable. Si crash post-efecto externo pre-commit, reconciliar por remote/idempotency; si no existe lookup fiable poner NEEDS_REVIEW. Provider callback se registra/dedup primero y se procesa async, nunca confiar en timestamp/identidad de cliente.
Jobs P03 media/import; P04 snapshots/invalidation; P05 metrics; P06 schedule posts/renew connection; P07 payment recon/reservation timeout; P08 fiscal status/RI. UTC schedules display timezone; FIFO sólo donde necesario, límites por tenant/proveedor, no retry sin límites.

## Tests/observabilidad
Redis hit/miss, invalidation/revocation, tenant keys, cache failure/rate fail closed; concurrence de claims, lease expiry/crash, duplicate callback y out-of-order, DLQ/replay, retry/timeout, cron schedule TZ, cancellation race. Métricas: queue age p95, oldest job, lease expired, dead jobs, hit ratio/evictions/latency, error/fail-closed; alert distinct by provider and tenant (no tenant as unbounded metrics label). Runbooks docs/14.

Media P03: separar jobs limitados por CPU/memoria/tenant, codecs nativos aislados y timeouts reales, no bloquear Tokio I/O. Idempotencia por scope/id/version/profile/rendition; Redis señales no autoridad. Revocación global genera outbox, invalida metadata y snapshots, elimina/purga claves públicas según rights, backoff/alerta; PG fail closed sin esperar caché. Métricas de bytes, codec/quality, p95 encoding y cola; ver docs/19.
