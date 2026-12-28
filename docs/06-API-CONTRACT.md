# 06 — Contrato API REST v1

## Normas
Base browser `/api/v1` -> Rust interno `/api/v1`. OpenAPI fuente de contrato; versionar cambios incompatibles, generar cliente TS, pruebas de schema. JSON snake_case; UUID string; fechas ISO8601 UTC; dinero/cantidades como string decimal con currency ISO. Paginación cursor opaco/firmado ligado a tenant/filtros, limit default 25 máximo 100. Sort y filtros allowlist. Usar If-Match o revision en cambios concurrentes. Idempotency-Key requerido para checkout, intent, refund, import confirm, publish social/fiscal; persistir hash de payload, scope (tenant,actor/op), estado, referencia; mismo key+payload devuelve resultado, distinto payload 409. TTL según operación; fiscal/pagos conservar dedup durable. Request ID propagado, logs sin PII.

Respuesta ejemplo:
```json
{"data":{"id":"uuid","name":"Arroz","price":{"amount":"249.00","currency":"DOP"},"revision":3},"meta":{"request_id":"uuid"}}
```
Errores tipo RFC 9457 (application/problem+json), sin stack/credenciales:
```json
{"type":"https://example.invalid/problems/validation","title":"Datos inválidos","status":422,"code":"VALIDATION_ERROR","request_id":"uuid","errors":[{"field":"name","code":"required"}]}
```
HTTP: 200/201 OK, 202 async con job/status location, 204 delete/revoke sin body; 400 malformed, 401 sesión, 403 permisos, 404 recurso no visible incluso otro tenant, 409 conflicto/idempotencia/revisión, 413 size, 415 MIME, 422 validación, 429 rate + Retry-After, 503 dependencia. No exponer proveedor payload a público.

## Endpoints matriz
Abreviaturas: **A** autenticado, **T** autenticado + membership + permiso específico, **P** público proyección/guest, **S** superadmin, **W** callback autenticado por proveedor. Todas las rutas T usan tenant ID path como candidato. La ruta puede usar slug en frontend, la API resuelve ID.

| Método / recurso | Scope | Requisitos / respuesta |
|---|---|---|
| GET /health/live; GET /health/ready | I | live sin dependencias; ready DB, capacidad; señal Redis degradada según policy; no divulgar detalles públicamente |
| POST /auth/register, /verify-email, /login, /mfa/verify | public rate + CSRF | generic, challenge/Set-Cookie, sin token raw body |
| POST /auth/password/forgot, /reset | public rate | single-use, genérico |
| GET /auth/me; POST /auth/logout, /logout-all, /mfa/enroll, /mfa/confirm | A | session / MFA, CSRF |
| GET /tenants; POST /tenants | A | memberships activas; bootstrap tenant |
| GET/PATCH /tenants/{t} | T | profile/settings/revision |
| GET/POST /tenants/{t}/members/invitations | T members.manage | email/role validado |
| POST /invitations/accept | A | token one-use |
| GET/PATCH/DELETE /tenants/{t}/members/{member} | T members.manage | último owner protegido |
| GET/POST/PATCH/DELETE /tenants/{t}/roles[/{id}] | T | GRANT limitado |
| GET/POST/PATCH/DELETE /tenants/{t}/stores[/{id}] | T | code/name/status |
| GET/POST/PATCH/DELETE /tenants/{t}/categories[/{id}] | T catalog.write | parent same tenant, cycle guard |
| GET/POST/PATCH/DELETE /tenants/{t}/brands[/{id}], /units[/{id}], /attributes[/{id}], /attribute-options[/{id}] | T | atributos tipados |
| GET/POST /tenants/{t}/products | T | filtros sku/category/status/price/brand, pagination |
| GET/PATCH/DELETE /tenants/{t}/products/{id} | T | revision; archive if referenced |
| GET/POST/PATCH/DELETE /tenants/{t}/products/{id}/variants[/{variant}] | T | canonical option combination |
| GET/PUT /tenants/{t}/products/{id}/attributes; GET/POST/PATCH /prices | T | type/ownership/currency, exact decimals |
| POST /tenants/{t}/media/uploads | T media.upload | file metadata/size/idempotency -> presign PUT or upload |
| POST /tenants/{t}/media/{id}/complete; GET /media/{id}; DELETE /media/{id} | T | verify object; 202 processing; refs protected |
| GET /tenants/{t}/media/library | T media.library.use | búsqueda de medios propios listos/private preview; q/tags/status/pagination |
| GET /tenants/{t}/media/shared-library | T media.library.use | GTIN, q, brand, category, presentation, cursor; sólo aprobadas/vigentes |
| POST /tenants/{t}/media/shared-library/selections | T media.library.use + catalog.write | asset_id/version/approval_revision, idempotency; devuelve media_id T lógico, valida rights |
| POST /platform/image-library/uploads; POST /platform/image-library/{asset}/complete | S platform.library.manage | staging global, processing asíncrono |
| GET/POST/PATCH /platform/image-library[/{asset}]; POST /platform/image-library/{asset}/approve, /withdraw | S platform.library.manage + MFA | versionado, evidencia/alcance, auditoría y revocation; cambios autorizados |
| POST /tenants/{t}/imports; GET /imports/{id}; POST /imports/{id}/preview, /confirm; GET /imports/{id}/errors | T | dry-run then explicit commit; async |
| GET/POST/PATCH /tenants/{t}/catalogs[/{id}] | T | state/revision |
| PUT /tenants/{t}/catalogs/{id}/items | T | atomic reorder; same tenant |
| POST /tenants/{t}/catalogs/{id}/preview, /publish, /unpublish | T catalog.publish | snapshot built; version pointer; cache invalidate; preview auth/no cache |
| GET /public/{tenantSlug}/catalogs | P | active tenant published only |
| GET /public/{tenantSlug}/{catalogSlug} | P | metadata/version and public facets |
| GET /public/{tenantSlug}/{catalogSlug}/products | P | q, category, filters, cursor, snapshot |
| GET /public/{tenantSlug}/{catalogSlug}/products/{slug} | P | exact published version only |
| POST /public/{tenantSlug}/{catalogSlug}/inquiries | P | validated snapshot, rate, consent; optional DB |
| GET /tenants/{t}/subscription; POST /subscription/change-request | T subscription.manage | no auto-charge in P05 |
| GET /tenants/{t}/usage; GET /analytics | T | aggregate |
| GET/PATCH /platform/tenants[/{id}], GET/POST/PATCH /platform/plans[/{id}], GET /platform/metrics | S | MFA, explicit reasons, no cross-tenant content read by default |
| POST /tenants/{t}/social/accounts/connect; GET /integrations/meta/callback | T / OAuth state binding | provider auth URL, code exchange server |
| GET/DELETE /tenants/{t}/social/accounts[/{id}] | T | masked, disconnect stop jobs |
| POST /tenants/{t}/social/previews | T | preview media ready async |
| GET/POST/PATCH /tenants/{t}/social/posts[/{id}] | T | draft caption/media |
| POST /tenants/{t}/social/posts/{id}/approve, /publish, /schedule, /cancel | T social.publish | explicit approval; queue 202 |
| POST/GET /webhooks/meta | W | validation/challenge if applicable, signature and dedup |
| POST /public/{tenantSlug}/checkout/quote | P | canonical products/taxes/availability recheck |
| POST /public/{tenantSlug}/orders | P | idempotent, opaque order token, snapshot/stock reservation |
| GET /public/{tenantSlug}/orders/{token} | P | opaque token/scope, minimal info, no cache |
| GET/PATCH /tenants/{t}/orders[/{id}]; POST /orders/{id}/transition | T | state machine + inventory |
| GET/POST/PATCH /tenants/{t}/payment-connections[/{id}]; POST /{id}/validate | T payment.configure | masked step-up, sandbox |
| POST /public/{tenantSlug}/orders/{token}/payment-intents | P | idempotent hosted checkout redirect/form contract |
| POST /tenants/{t}/orders/{id}/payments/manual-confirm | T payments.reconcile | reason + authorization + evidence |
| GET /payments/{provider}/return/{routingKey}; POST/GET /webhooks/payments/{provider}/{routingKey} | W | exact bytes/query; verify, lookup provider, outbox; public redirect status only |
| POST /tenants/{t}/payments/{id}/refund; GET /tenants/{t}/reconciliation | T step-up | idempotent, amount cap, audit |
| GET/POST/PATCH /tenants/{t}/fiscal/entities[/{id}], /connections[/{id}] | T fiscal.configure | masked; environment and issuer validate |
| POST /tenants/{t}/fiscal/documents; GET /fiscal/documents[/{id}] | T fiscal.issue/query | source operation, type, key -> 202 |
| POST /tenants/{t}/fiscal/documents/{id}/refresh-status | T | async, no re-issue |
| GET /tenants/{t}/fiscal/documents/{id}/artifacts/{type} | T | authorized short-lived URL, no public XML |
| POST /tenants/{t}/fiscal/documents/{id}/credit-notes | T | references, certified rules |
| POST /webhooks/fiscal/{provider}/{routingKey} | W | verify/dedup if offered; otherwise poll |
| GET /tenants/{t}/audit | T | paginated redacted data |

Paths abbreviated with /resource and /{id} inherit /tenants/{t}; implementation enumerates exact paths in OpenAPI; no implicit public routes. Provider-specific callback HTTP method/path determined by official contract and allowlist, not by this preliminary API map. Access to health detail via internal network only.

## Payload examples (illustrative)
Create product: {"sku":"ARROZ-001","name":"Arroz premium","product_type":"SIMPLE","unit_id":"uuid","category_ids":["uuid"],"base_price":{"amount":"249.00","currency":"DOP"},"stock_mode":"INFO"}
Create catalog: {"title":"Ofertas","slug":"ofertas","theme_id":"uuid"}
Publish: {"expected_revision":5}; 202 if build jobs pending; only success when pointer committed and projection ready.
Import preview: {"media_id":"uuid","mode":"UPSERT_BY_SKU","mapping":{"SKU":"sku","Nombre":"name","Precio":"price"}}; response counts/errors; confirm references unchanged file/mapping hash.
Create order: {"publication_id":"uuid","items":[{"product_id":"uuid","variant_id":null,"quantity":"2"}],"fulfillment":"pickup","store_id":"uuid","contact":{"name":"Ejemplo","phone":"..."},"quote_id":"uuid"}; server recalculates and checks stock/currency. Never accept total from client.
Social draft: {"account_id":"uuid","post_type":"IMAGE","caption":"Oferta","media_ids":["uuid"]}; approve/schedule specify draft revision and UTC date, local timezone display.
Fiscal emit: {"source_order_id":"uuid","document_type":"E32","fiscal_entity_id":"uuid","buyer_id":null}; actual fiscal event/type, totals, issue time resolved server side per contract. No raw XML from public client.

FR-15: status de procesamiento en GET media/{id} con reason code no sensible, dimensiones, bytes/renditions seguras y estado. Excel preview incluye candidatos de media global y versión/approval_revision, confirm admite elección explícita por fila; valida en PG rights vigente, conflicto/retiro devuelve error de fila, no sobrescribe foto salvo confirmación. DELETE media para shared retira referencia local con guard de usos; no elimina G. OpenAPI exacta según docs/19.
