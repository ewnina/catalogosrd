# 16 — Estrategia de pruebas y aceptación

## Pirámide
- Unit Rust: entidades, state machine, decimal, RLS context guard, tipo atributo, claves cache, idempotencia, parsing; property-based para money/quantities y combinaciones.
- Integration Rust: PostgreSQL real con roles runtime y Redis real desechables (Docker/testcontainers), migraciones, concurrency/locking, outbox, RLS/no-context. Verificar tests no se conecten a prod.
- API contract: OpenAPI validate, generated TS diff, request/response errors, provider adapters mocks/fixtures sandbox y webhooks signed/verified real protocol según docs. No tests con secretos reales.
- Frontend: render, form validation, table filters/permissions (backend still authority), test accessibility, Playwright e2e multi tenant.
- Security: threat model docs/04, pruebas negras, dependency/secret/container scan; pentest independiente previo producción con alcance aprobado.
- Load: k6 o equivalente configurable, staging sintéticos, no ataques reales, respetar provider sandboxes rate. Dataset FR NFR, medir p95/p99/error/db/redis; ajustar objetivos con evidencia.
- DR: restore aislado DB+R2, verificar checksum, roles/RLS, queue resume, no duplicar efectos externos, RPO/RTO medidos.

## Casos de aceptación por ID
| ID | Caso | Criterio observable | Fase |
|---|---|---|---|
| AT-01 | Setup | web/API worker arrancan local; DB/RLS migrations fresh, Redis PING privado | P01 |
| AT-02 | CI | fmt/lint/test/build, lockfiles, no secrets, health | P01 |
| AT-03 | Auth lifecycle | register verify login logout/reset revoke, MFA admin, error generic, expired token denied | P02 |
| AT-04 | Tenant escape | A token lee/escribe ID tenant B y fails 404/403; no metadata leak | P02+ |
| AT-05 | DB RLS | rol runtime non-bypass; txn A→B→missing; update/insert cross T y cross-FK rechazados | P02+ |
| AT-06 | RBAC | editor no cambia roles/pay/fiscal; owner final protegido; step-up/CSRF fail | P02 |
| AT-07 | CRUD | producto genérico variantes/options, uniqueness y precio decimal, revision stale conflict | P03 |
| AT-08 | Excel | dry-run sin writes, filas inválidas marcadas, duplicate SKU, reimport no duplicar, fórmula/zip bomb rechazado | P03 |
| AT-09 | Media | bytes/mime/pixels malicious rechazados, cross tenant/finalize replay, URLs privadas sólo scoped; approved rendition visible | P03 |
| AT-10 | Publish | 2 catálogos reusan product, versión pública sólo approved; draft y admin oculta; unpublish/suspend revoca | P04 |
| AT-11 | Public UX | móvil, busca filtros, QR URL correcta, WhatsApp mensajes encoded, no PII innecesaria, SEO | P04 |
| AT-12 | Redis | hit/miss, keys tenant, invalidación, outage safe fallback, auth fail closed | P04 |
| AT-13 | Plan limits | quota concurrente no excede, flags false bloquean API, downgrade no borra; superadmin scope | P05 |
| AT-14 | Metrics | dedup evento, sin PII raw, aggregate correct tenant | P05 |
| AT-15 | Promo | imagen/price snapshot correcto, JPEG descargable, no credenciales | P06 |
| AT-16 | OAuth Meta | state replay/expired/other T denied, scopes missing, revoke cancels, no raw token | P06 |
| AT-17 | Social job | schedule timezone, 429 retry, ambiguous no duplicate, cancel race, sandbox proof | P06 |
| AT-18 | Order quote | server recalcula cantidad/precio/moneda/tax; quote expirado y producto de otro tenant denied | P07 |
| AT-19 | Stock | dos compras último item no oversell, reserva expire/movement exactly-once durable, pago tardío review | P07 |
| AT-20 | Payment | host allowlist, tampered signature/amount/ref/merchant denied; replay/out-of-order no doble pago | P07 |
| AT-21 | Reconcile | timeout -> query before new, refund sum cap, discrepancy visible, no PAN/CVV | P07 |
| AT-22 | Fiscal activation | RNC scope + psfe + env flag, test no producción, missing cert/auth gate | P08 |
| AT-23 | Fiscal issuance | E31/E32/threshold RFCE/E34 y otras exigencias cert; decimales exactos, secuencia única, duplicate/retry/timeout safe | P08 |
| AT-24 | Fiscal states/artifact | rejected/conditional not accepted, XML hash/RI/QR verificable por standard, download scoped, restore | P08 |
| AT-25 | Resilience | worker crash/lease recover, duplicate/outbox idempotent; Redis fail, external timeout | P01/P06–P09 |
| AT-26 | Performance | carga sintética objetivos docs/01 medidos; report bottlenecks | P09 |
| AT-27 | DR | backup restore aislado y rollback smoke; no duplicar transacciones externas | P09 |
| AT-28 | External gates | Meta App Review, merchant approval, PSFE authorization/issuer contract, terms/PCI scope as applicable, live flag explicit | P06–P09 |
| AT-29 | UX | desktop/móvil 360,768,1440, teclado/contraste/axe, estados error/lento, no clipping | P04–P09 |
| AT-30 | Audit privacy | redacción con request ID, append only, retention/export scope, support access expires | P02–P09 |
| AT-31 | Calidad | original SHA-256 idéntico, baseline misma dimensión, SSIM objetivo >=0.98 y revisión visual del corpus, lossless píxel/alfa exacto, orientación y color, no upscale, tamaño medido/excepciones documentadas | P03/P09 |
| AT-32 | Pipeline | límites bytes/pixels/CPU/memoria/tiempo, formato malicioso, EXIF privado, worker crash/retry sin duplicados, versionado y READY condicionado | P03/P09 |
| AT-33 | Bibliotecas y seguridad | A/B privados aislados, sólo global aprobado vigente, no fuga de originales/evidence/hash, permiso curador/MFA/auditoría | P03/P05 |
| AT-34 | Reutilización | dos tenants seleccionan versión autorizada, un binario compartido por rendition; búsqueda GTIN/texto, match ambiguo no autoasocia, quitar referencia local no rompe B | P03/P05 |
| AT-35 | Onboarding | 100 filas ficticias, preview readonly candidatos, confirm selección explícita y recheck derechos, no overwrite ni precios/stock ajenos, reimport idempotente | P03/P05 |
| AT-36 | Revocación | dos publicaciones y cache caliente, revocar rights bloquea resolución en PG incluso Redis caído, placeholder, purga/borrado versionado medido/retry, social gate y restore refs/rights | P04/P09 (social P06) |

## Checklist por integración
- Sandbox contract fixtures y códigos reales desensibilizados, pruebas de firma con secret de test, sin datos de cuentas reales.
- Status normalizado separado de provider raw; event/idempotency + payload hash; out-of-order, missing receipt, duplicate, timeout, rate limit, auth revoked.
- Validar que los tests no hacen cobro/publicación/emisión real. Gate externo documentar link/fecha/entidad/alcance de aprobación, pruebas certificación, manual de soporte y opt-out.
- Evidencia: test report CI/command exit, versiones, ambiente, datos ficticios, issue/PR, métricas, screenshots UI si procede, pending/blocker. No afirmar pruebas no ejecutadas. Cada fase define suite mínima.
