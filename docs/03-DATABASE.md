# 03 — Modelo de datos y migraciones PostgreSQL

## Convenciones de diseño
Modelo lógico de referencia, no migración ejecutada. Nombres snake_case. UUID id PK por defecto, created_at/updated_at timestamptz UTC, atributos de actor cuando aplique. T = tenant_id UUID NOT NULL FK tenants; cada tabla T tiene UNIQUE(tenant_id,id), RLS y FK compuesta para cualquier referencia tenant-owned. FK global sólo para tablas clasificadas G. Columnas sensibles cifradas (ciphertext, nonce, key_version), no texto plano. Identificadores externos guardados como texto. Estados con enum/check y transiciones en dominio. Soft delete sólo donde corresponda; no borrar ventas o documentos fiscales emitidos. Dinero numeric(19,4) como valor exacto, moneda char(3), cálculo y redondeos explícitos y validados por fiscal/proveedor. Cantidades numeric(19,6), timestamps y zona IANA por tienda. Índices por T en filtros y FKs; UNIQUE parcial para activos si requerido.

## Clasificación
G = global restringida (no CRUD tenant directo); T = tenant-owned; P = registro público proyectado desde snapshot; I = infraestructura (jobs, routing de eventos), acceso dedicado sin datos de dominio amplios por defecto. T y P no usan bypass RLS; P consulta únicamente tenant resuelto y versiones publicadas. La fila tenants es G; su lectura/update sólo por operaciones de tenancy autorizadas. Usuarios G para identidad, membresías T, no exponer directorio global.

### Identidad, tenancy y configuraciones (P02)
El entitlement básico provisional se guarda en tenant_settings hasta P05, donde se materializa la suscripción. Introducir FKs a entidades de fases futuras (como logo_media_id) al crear la tabla destino, no antes.
| Tabla | Clase | Columnas de dominio / constraints |
|---|---|---|
| users | G | email_normalized unique, password_hash nullable para identidad federada, display_name, status, email_verified_at, last_login_at |
| auth_identities | G | user_id, provider, subject, unique(provider,subject) |
| user_sessions | G | user_id, session_hash unique, expires_at, idle_expires_at, revoked_at, auth_strength, last_seen_at; no token raw |
| auth_challenges | G | user_id, type, token_hash, expires_at, consumed_at; índice expiración |
| user_mfa | G | user_id unique, secret_ciphertext, nonce, key_version, enabled_at |
| mfa_recovery_codes | G | user_id, code_hash, used_at |
| tenants | G | slug unique case-normalized, legal_display_name, status, timezone, default_currency, owner_contact_user_id, suspended_at |
| tenant_members | T | user_id, status, invited_at, joined_at, unique(T,user_id) |
| role_templates | G | code unique, description, scope PLATFORM/TENANT |
| permissions | G | code unique, risk_level |
| role_template_permissions | G | role_template_id, permission_id, unique pair |
| tenant_roles | T | code, label, template_id nullable, unique(T,code) |
| tenant_role_permissions | T | role_id, permission_id, unique(T,role_id,permission_id) |
| tenant_member_roles | T | member_id, role_id, unique(T,member_id,role_id) |
| platform_admin_roles | G | user_id, role_template_id, status, granted_by; separately audited |
| tenant_invitations | T | email, role_id, token_hash, expires_at, accepted_at, invited_by |
| tenant_settings | T | tenant_id unique, logo_media_id nullable, contact phone, whatsapp_e164, colors_json allowlisted, contact_email, locale, commerce_enabled |
| stores | T | code, name, address JSON validated, timezone, status, unique(T,code) |
| tenant_domains | T/G routing | hostname_normalized unique globally, verification_state, verified_at, tls_status; P10; lookup narrowed |
| audit_logs | T or separate platform_audit_logs (G) | actor_id or service, event, object_type/id, outcome, request_id, redacted_diff, occurred_at; append-only |

Membership bootstrap uses narrow query/role for tenant selection and create transaction, never arbitrary privileged SQL. Before setting tenant context, identity service verifies active membership or resolves published public tenant. Owner role granting and invitation creation audited.

### Catálogo y media (P03–P04)
| Tabla | Clase | Columnas / constraints |
|---|---|---|
| categories | T | parent_id nullable self FK, slug, name, position, status; unique(T,slug); reject cycles |
| brands | T | name, slug unique(T,slug), status |
| units | T | code, label, decimal_precision, unique(T,code); copiar plantillas globales si se usan, no referencias ambiguas |
| attributes | T | code, label, value_type text/number/bool/option/date, unit_id nullable, filterable, required, variant_dimension; unique(T,code) |
| attribute_options | T | attribute_id, code, label, position, unique(T,attribute_id,code) |
| products | T | sku, slug, name, description, brand_id, unit_id, status, product_type SIMPLE/VARIABLE, stock_mode INFO/TRACKED/NONE, revision; unique(T,slug), active SKU unique |
| product_categories | T | product_id, category_id; unique pair |
| product_variants | T | product_id, sku, barcode nullable, option_signature stable, status, unique(T,product_id,option_signature), active SKU unique (canonical SKU registry or separate SKU policy) |
| product_skus | T | sku_normalized, product_id, variant_id nullable, unique(T,sku_normalized); central uniqueness across base and variant; sku en products/variants debe derivar o mantenerse consistente con este registro en la misma transacción |
| product_attribute_values | T | product_id, attribute_id, option_id nullable, value_text/number/bool/date nullable; exactly one typed value, FK option→attribute constraint; unique(T,product_id,attribute_id,option_id or null-normalized key) |
| variant_attribute_values | T | variant_id, attribute_id, option_id or typed value; one value per variant dimension; option belongs to attribute |
| product_prices | T | product_id, variant_id nullable, store_id nullable, currency, amount, compare_at nullable, tax_behavior, valid_from/to, active; nonneg; deterministic precedence variant/store, prevent overlapping active periods for same key |
| media_objects | T | source_scope LOCAL/SHARED (default LOCAL), bucket_kind/object_key unique parcial para LOCAL, shared_asset_id/version nullable, content_type, bytes, width, height, checksum SHA-256, status STAGED/PROCESSING/READY/NEEDS_REVIEW/FAILED/DELETED, visibility, alt_text, tags; SHARED sin key local |
| media_derivatives | T | local media_id, rendition, encoder_profile_version, object_key unique, width/height, bytes, mime, checksum, codec/quality, quality_metrics JSON, status; unique(T,media_id,rendition,encoder_profile_version) |
| shared_image_assets | G | asset_id/version (unique; asset_id identifica familia de versiones), status DRAFT/REVIEW/APPROVED/WITHDRAWN/EXPIRED, original_key private unique, SHA-256, width/height, mime/bytes, name, brand, category, gtin text nullable, presentation, variant metadata, tags, suggested_alt, approval_revision, approved_at; immutable media/version |
| shared_image_rights | G restricted | asset+version FK, source, license type, evidence_private_key, allowed_channels/territory, right_to_transform/reuse, valid_from/to, verification_actor/date, revoked_at/reason; access curators only |
| shared_image_derivatives | G restricted | asset+version FK, rendition/profile_version unique, private/public key, mime, width/height, bytes, SHA-256, codec/quality metrics and status |
| product_media | T | product_id, variant_id nullable, media_id, position, is_primary; unique association, max primary per target |
| catalogs | T | slug, title, description, theme_id nullable, state DRAFT/PUBLISHED/ARCHIVED, draft_revision, current_publication_id nullable; unique(T,slug) |
| catalog_products | T | catalog_id, product_id, position, visible, override_label nullable; unique(T,catalog_id,product_id) |
| catalog_publications | T/P | catalog_id, version, published_at, revoked_at, schema_version, locale, metadata JSON; unique(T,catalog_id,version); immutable emitted snapshot except lifecycle |
| published_catalog_items | T/P | publication_id, source_product_id, slug, display_data JSON including public prices/variants, search_vector, position; unique(T,publication_id,slug) |
| themes | T | name, color/font allowlist JSON, logo/media refs, active |
| import_jobs | T | source_media_id, idempotency_key, mapping JSON, state, counts, report_media_id, initiated_by, unique(T,idempotency_key) |
| import_rows | T | import_job_id, row_index, normalized JSON, validation_status, error_codes, operation; unique(T,import_job_id,row_index) |
| inquiries | T | catalog_id, publication_id, anonymous/contact data minimal, selected_items snapshot, channel, consent, state; only if business requests storage |
| public_slug_routes | G routing | tenant_slug, catalog_slug, tenant_id, publication_id, enabled; unique(tenant_slug,catalog_slug); narrow safe fields, synced in transaction |
| catalog_events | T | event_id unique within T, publication_id, item_id nullable, event_type, timestamp, pseudonymous visit id if consent, non-sensitive metadata |

La FK current_publication_id se agrega en P04 después de crear catalog_publications. Snapshots contain only approved fields; no supplier cost, drafts, admin data, internal tokens. Categories/attributes needed by public filters included. For unpublish or tenant suspend, atomically remove public pointer and invalidate CDN/cache, and define media visibility lifecycle.

Biblioteca (P03): CHECK de rama LOCAL (sin referencia global, key privada) vs SHARED (FK compuesta asset/version, sin key local ni bytes facturados como upload); UNIQUE parcial tenant + shared_asset_id/version para reutilización de selección; dedup local de originales por tenant/hash según content type/lease, sin compartir hash entre tenants. product_media conserva FK compuesta a media_objects; la selección SHARED es lógica y el resolver usa shared_image_derivatives, no duplica filas/binarios locales. Proyección G de búsqueda sólo aprobadas/rights vigentes con thumbnails y metadatos descriptivos; sin rights evidence, keys de originales ni permisos de CRUD para tenants. Autorización con PG y roles estrechos; validar canal, expiración, approvals al seleccionar/publicar/resolver. Índices GTIN, FTS/trigram marca/nombre, categoría, aprobación, referencias reverse para retiro. Import_rows conserva candidatos/selección y revisión en normalized/report, sin writes de productos en dry-run. Incluir referencias asset/version en snapshots para bloquear retiradas en runtime. Ver [19](19-IMAGE-OPTIMIZATION-LIBRARY.md).

### SaaS comercial y analytics (P05)
| Tabla | Clase | Columnas / constraints |
|---|---|---|
| plans | G | code unique, label, active, current_version |
| plan_versions | G | plan_id, version, price, currency, interval, effective_at; immutable |
| plan_limits | G | plan_version_id, feature_code, limit_value nullable, enabled, unique pair |
| subscriptions | T | plan_version_id, state, starts_at, period_from/to, cancel_at, external_ref nullable; one active per tenant |
| tenant_feature_overrides | T | feature_code, enabled, limit_value, reason, expires_at, actor; unique key |
| usage_counters | T | feature_code, period_start, count bigint, unique(T,feature_code,period_start), nonnegative |
| billing_invoices | T | subscription_id, invoice_no, period, amount, currency, status, fiscal_document_ref nullable (SaaS issuer; separate billing domain) |
| billing_payments | T | billing_invoice_id, provider, external_ref unique per provider as applicable, amount, currency, status |
| daily_metrics | T | day, dimension_key, catalog_id nullable, count, unique normalized key |
| support_access_grants | G/T | actor admin, tenant_id, approved_by, reason, allowed_scope, expires_at, revoked_at; no unrestricted impersonation |

Do not use store sale payment records for billing. In fiscal, SaaS invoices belong to a separately privileged SaaS fiscal identity, map references using narrow service not cross-tenant joins.

### Social (P06)
| Tabla | Clase | Columnas |
|---|---|---|
| social_accounts | T | provider, external_account_id, username, status, scopes, connected_by, expires_at, unique(T,provider,external_account_id); enforce exclusive linkage unless contract explicitly requires multiple tenants |
| social_credentials | T | social_account_id unique, token_ciphertext, key version, nonce, expiry, rotation_at |
| oauth_attempts | T/I | provider, session binding, state_hash unique, encrypted PKCE verifier if applicable, expires_at, consumed_at |
| social_templates | T | config JSON allowlist, version, active |
| social_posts | T | account_id, caption, post_type, snapshot JSON, scheduled_at UTC, timezone, state, approved_by, idempotency_key, remote_media_id, unique(T,idempotency_key) |
| social_post_media | T | post_id, media_id, position, unique(T,post_id,position) |
| social_post_products | T | post_id, product_id, snapshot |
| social_attempts | T | post_id, attempt_no, remote_container_id, response_code, redacted_error, time |
| social_insights | T | post_id, metric, value, measured_at, unique key |

### Pedidos, inventario y pagos (P07)
| Tabla | Clase | Columnas |
|---|---|---|
| customers | T | display_name, contact_email/phone normalized, tax_id optional, consent, status |
| customer_addresses | T | customer_id, address JSON, purpose, active |
| delivery_zones | T | store_id, label, fee, currency, rule_json, active |
| carts | T | guest_token_hash or customer_id, store_id, state, expires_at |
| cart_items | T | cart_id, product_id, variant_id nullable, quantity>0, unique normalized key |
| inventory | T | store_id, sku_id, on_hand, reserved, revision, unique(T,store_id,sku_id); nonnegative; reserved<=on_hand |
| inventory_movements | T | inventory_id, delta, reason, source_ref, unique idempotency reference |
| inventory_reservations | T | order_id, inventory_id, quantity, expires_at, state; unique(T,order_id,inventory_id) |
| orders | T | public_number unique(T,number), checkout_token_hash, customer_id nullable, store_id, status, payment_status denormalized, currency, subtotal, discount, tax, shipping, total, delivery snapshot, idempotency key unique(T,key) |
| order_items | T | order_id, sku_id nullable, product/name/variant snapshot, qty, unit_price, discount, tax_rate/tax_amount, line_total |
| order_status_history | T | order_id, from/to, actor, reason, timestamp |
| payment_providers | G | code, supported_modes/currencies, active |
| tenant_payment_connections | T | provider_id, merchant_id, environment, state, currency, supported_methods, validated_at, unique(T,provider_id,merchant_id,environment) |
| payment_secrets | T | connection_id unique, ciphertext, nonce, key_version |
| payment_intents | T | order_id, connection_id nullable for manual, amount, currency, state, request_ref, expires_at, idempotency_key unique(T,key) |
| payment_transactions | T | intent_id, action, provider_tx_id, status, amount, currency, response_hash, reconciled_at, unique(T,connection scope,provider_tx_id,action) |
| refunds | T | transaction_id, amount, state, reason, request_ref, provider_ref, idempotency_key |
| payment_events | I/T | provider, connection route identifier, remote_event_id, verified_at, body_hash, processing_state, received_at; unique provider/connection/event_id |
| reconciliation_runs | T | connection_id, window_start/end, status, counts, discrepancies |
| payment_discrepancies | T | reconciliation_id, intent_id nullable, external_ref, reason, state, resolved_by |

DB constraints for quantities/amounts and unique idempotency; sum child/refunds constraints enforced by transaction with parent lock; exact snapshots and currency, never trust browser. Payment transaction ties to intent and connection of same T. Checkout single store/tenant, no multi-merchant payment. Use signed opaque order-link token and visibility rules, not public IDs for private order access.

### Fiscal (P08)
| Tabla | Clase | Columnas |
|---|---|---|
| fiscal_entities | T | RNC normalized, legal_name, status, fiscal_type, address, verification_status, unique(T,RNC); exclusive onboarding verified |
| fiscal_configurations | T | fiscal_entity_id unique, environment, provider_code, emission mode, rule_version, enabled, approved_at |
| fiscal_provider_connections | T | fiscal_entity_id, provider_code, external_issuer_id, state, environment, unique(T,fiscal_entity_id,provider_code,environment) |
| fiscal_provider_secrets | T | connection_id unique, encrypted provider token/credential, nonce/key_version; NO signing private certificate |
| fiscal_sequences | T | fiscal_entity_id, environment, document_type, authorized_from/to, next_no, valid_until, state; check ranges/version and no overlap; lock row or let PSFE assign as sole authority |
| tax_rates | T/G config | code, rate numeric(7,4), effective_from/to, tax_category, source_ref, status; verified by fiscal counsel |
| tax_categories | T | code unique(T,code), description, tax treatment |
| product_taxes | T | product_id, category_id, effective_from/to; no overlap |
| fiscal_customers | T | tax_id normalized, legal_name, address, contact, validation_state, validated_at |
| fiscal_documents | T | fiscal_entity_id, environment, order_id nullable, document_type, encf nullable, issue_date, currency, amounts, status, provider_ref, rule_version, internal_idempotency_key; unique(T,fiscal_entity_id,environment,encf) when nonnull, unique(T,key) |
| fiscal_document_items | T | fiscal_document_id, source_order_item_id nullable, public item snapshot, qty, tax breakdown, total |
| fiscal_document_taxes | T | fiscal_document_id, tax_code, taxable_base, tax_amount, rate, exempt_amount |
| fiscal_document_references | T | document_id, referenced_document_id, reason_code, original_encf; same issuer |
| fiscal_artifacts | T | document_id, type XML_SIGNED/XML_RESPONSE/RI/RFCE, private_object_key, checksum, created_at, integrity_state |
| dgii_submissions | T | document_id, provider_ref/track_id, attempt_no, status, sent_at, response_code, redacted_message |
| dgii_responses | T | submission_id, normalized_state, external_state, received_at, private_artifact_id, checksum |
| fiscal_audit_logs | T | document_id, actor, action, timestamp, request_id, redacted details |
| fiscal_inbound_docs | T | issuer_rnc, receiver entity, encf, private_artifact_id, validation_state, status, unique(T,receiver_entity,issuer_rnc,encf) |
| fiscal_commercial_approvals | T | inbound_document_id, decision, actor, provider_ref, state |

States: DRAFT, QUEUED, SIGNING_OR_SUBMITTING, SENT, PENDING, ACCEPTED, ACCEPTED_CONDITIONAL, REJECTED, CONTINGENCY, NEEDS_REVIEW. Never edit issued payload; corrections via authorized process. Refund and fiscal note are separate events. Document idempotency links source event and type. Tax rules, numbering and RFCE under provider contract and certified schema version; sandbox/production never share numbering.

### Infraestructura (P01 y posteriores)
| Tabla | Clase | Columnas |
|---|---|---|
| outbox_events | I | tenant_id, event_type, aggregate_id, event_version, minimal payload JSON, idempotency_key unique, available_at, attempts, lease_until, lease_token, state, last_error_redacted |
| job_attempts | I | event_id, attempt, worker_id, started_at, finished_at, outcome |
| processed_events | I | consumer, event_id, processed_at, unique(consumer,event_id) |
| idempotency_records | T/I | scope, key, canonical_request_hash, status, response_ref, expires_at, unique scoped key |
| webhook_routes | G/I | provider, random routing key, connection_id, tenant_id, enabled, narrow lookup |
| platform_audit_logs | G | actor, action, target, request_id, reason, status, redacted_changes |
| schema_migrations | infra | SQLx-managed; not application-owned |

Job claiming uses restricted role/DB function only for queue metadata. Worker opens tenant-scoped transaction for business data. For global jobs, iterate authorized tenant list using explicit grant. No arbitrary privileged worker queries.

## Ejemplo SQL de aislamiento (guía, no script completo)
```sql
CREATE TABLE products (
  id uuid PRIMARY KEY, tenant_id uuid NOT NULL REFERENCES tenants(id),
  slug text NOT NULL, name text NOT NULL,
  UNIQUE (tenant_id, id), UNIQUE (tenant_id, slug)
);
CREATE TABLE product_variants (
  id uuid PRIMARY KEY, tenant_id uuid NOT NULL,
  product_id uuid NOT NULL, sku text NOT NULL,
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, product_id)
    REFERENCES products(tenant_id, id)
);
ALTER TABLE products ENABLE ROW LEVEL SECURITY;
ALTER TABLE products FORCE ROW LEVEL SECURITY;
CREATE POLICY product_tenant ON products
  FOR ALL TO app_runtime, app_worker
  USING (tenant_id = NULLIF(current_setting('app.tenant_id',true),'')::uuid)
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id',true),'')::uuid);
-- Aplicar policy equivalente a cada tabla T, incluida product_variants.
-- Roles runtime/worker sin superuser/BYPASSRLS y sin DDL.
-- En transacción, SQLx query parametrizada tras autorización:
SELECT set_config('app.tenant_id', $1, true);
```
Con RLS no basta el tenant_id: también se verifican rol, estado, permisos, pertenencia y publicación. Restricciones y tests cubren referencias cruzadas. Para cuentas/global routing usar vistas/funciones de scope mínimo, review de privilegios y search_path fijo; no exponer funciones SECURITY DEFINER amplias.

## Migraciones y semilla
Orden P01 roles/infra, P02 identidad, P03 productos/media, P04 public snapshots, P05 billing, P06 social, P07 commerce, P08 fiscal. Usar SQLx migrations versionadas. Crear roles vía infraestructura/migrator y asignar grants explícitos; usar datos ficticios en dev. Seed por ambiente idempotente, no contraseñas default. Revisar índices de T, unique/FK compuestas, RLS y pg_roles mediante CI y staging. Migraciones expand-contract, backup previo, sin DROP automático ni downgrade destructivo. Validar fresh DB + upgrade con datos y retry.
