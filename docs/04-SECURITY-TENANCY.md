# 04 — Seguridad, multitenancy y modelo de amenazas

## Frontera de confianza
Tenant = negocio. Usuario global puede pertenecer a N tenants. Validar identidad, membresía activa, tenant activo, permiso y propiedad de recurso en servidor. Tenant seleccionado por path/body es candidato no prueba. Public API sólo resuelve slug autorizado y publicación vigente. Operador fiscal/pagos no tiene scope global. Autorización deny-by-default.

## Aislamiento de datos
1. Middleware obtiene identidad de sesión validada y contexto activo; membership lookup por consulta estrecha, no acceso a todo el directorio.
2. Abre SQLx transaction, ejecuta set_config('app.tenant_id', $1, true) con UUID validado; repos reciben &mut transaction/context, no pool genérico.
3. RLS ENABLE/FORCE con USING y WITH CHECK, roles no superuser/BYPASSRLS, grants limitados, FKs compuestas y UNIQUE por tenant.
4. API pública no usa superadmin. Proyección pública immutable, acceso por puntero publicado, filtro de tenant y catálogo; no seleccionar productos viva/draft.
5. Cache keys incluyen tenant, publicación/version, parámetros canónicos y locale; Redis no autentica por clave. Nunca compartir respuestas privadas por CDN. Invalidar revocaciones.
6. R2 private upload/media prefix tenant; key construida por servidor, no confiar en prefijo recibido. URLs temporales sólo tras validar propiedad; público sólo assets aprobados. Buckets fiscal/PII y cuarentena privados.
7. Operaciones globales acotadas (slug routing, membership bootstrap, outbox claim) con funciones/roles limitados, no bypass universal. Superadmin no ejecuta consultas tenant-wide sin contexto; soporte por grant temporal auditado.
8. Test del rol desplegado y de pool reuse: A→B→missing-context, roles inválidos, cross-FK, publicación no activa, consultas sin filtro. Fail closed. Ver OWASP y PostgreSQL en docs/17.

## Amenazas y controles
| Amenaza | Control / prueba negativa |
|---|---|
| IDOR/tenant escape | scope + RLS + FK; usar UUID válido de otra tienda obtiene 404/403 sin fuga |
| Escalación | RBAC backend; no editar rol propio, owner último protegido por lock, permisos no superior |
| CSRF/session hijack | HttpOnly/Secure/SameSite=Lax, host-only, anti-CSRF token para mutaciones, Origin allowlist, rotate on login/MFA; no localStorage |
| Credential stuffing | Argon2id con parámetros calibrados y rehash, rate IP/account/tenant, respuestas genéricas, MFA, alertas |
| XSS | texto escapado, rich text sanitizado allowlist, CSP sin unsafe general, CSP nonce donde aplique, sin HTML de usuario |
| SSRF | destinos external adapters allowlist exacta, validar redirect y bloquear loopback/private/metadata; no proxy arbitrario de imágenes |
| SQL injection | parámetros, sort/filter allowlist, paginación límites; no SQL desde Excel |
| CORS/proxy | same-origin, no wildcard credentials, strip headers de identidad, validate forwarded host desde proxy confiable |
| Upload | tamaño mime real y magic bytes, límite de pixels, rechazar svg activo/ejecutables, cuarentena, malware policy, reencode/eliminar EXIF, no zip bombs |
| Webhook fraud/replay | verificar firma y timestamp según proveedor usando cuerpo original; dedup ID, asociación a cuenta, amount/currency; si no firma consultar por canal verificado |
| Pago duplicado | idempotencia durable, request hash, locks y reconciliación; nunca confiar en redirect |
| Fiscal | PSFE autorizado firma; número/estado durable, sin regeneración silenciosa, XML/XSD, evidencia y auditoría |
| Secrets exposure | KMS/envelope AEAD (p.ej. AES-GCM), nonce único, versionado, scope de decrypt, rotación; redacción/tracing; no secret keys en R2/log/Redis salvo token de sesión externa breve protegido |
| DoS | límites por edge/IP/tenant, request timeout y body, pool y rate concurrente, queues con cuotas; no depender sólo de CDN |
| Supply chain | lockfiles, cargo audit/deny, npm audit, SBOM, escaneo contenedor y dependabot; vulnerabilidades evaluadas |
| Abuso interno | MFA, least privilege, support grant limitado, auditoría append-only, alertas de cambios |
| Pérdida de datos | backups cifrados, restore drill, separar ambientes, RPO/RTO verificados |
| Privacidad | minimización, consentimiento donde aplique, expiración, solicitudes de acceso/borrado con retención legal, no PII en analytics |

## Bibliotecas y codecs (FR-15)
Separar G curada de T privada: ninguna consulta de biblioteca global lee uploads privados ni hash ajeno; ninguna credencial tenant administra G. Roles limitados para curador, proyección aprobada y worker; MFA/auditoría en cambios de derechos y retiros, evidencia privada. Validar permiso vigente y canal en PG, no confiar en cache ni IDs/URLs; retiro invalida snapshots/resolución y CDN. Prevenir decompression bombs, formatos activos, EXIF/GPS público, overflow y consumo CPU/memoria con límites de pixels/bytes/tiempo, pool acotado y prueba de decoder/binding; original privado inmutable y salida reencodificada. No permitir scraping ni URL arbitraria; sin permiso comprobado no hay global. Ver docs/19.

## Política operativa
- Roles: app_runtime, app_worker, db_migrator, restricted_bootstrap, audit_writer; secrets por ambiente, KMS no comparte keys prod/dev. Operador humano con MFA, acceso mínimo temporal.
- Rate inicial configurable: login 5 por 15 min/cuenta + IP y límite global; catálogo 120/min/IP como punto de partida, admin 60/min/user/tenant, uploads 10/min; no bloquear usuarios por NAT sin estrategia de abuso; Redis script atómico; login fail closed si control no disponible, catálogo protegido en edge con fallback acotado.
- Protección de sesiones: rotar tras privilegios, revocar al cambiar password, suspender tenant revoca acceso sin esperar TTL. Step-up reciente para secretos, owner/roles, pagos/fiscal; feature flags no sustituyen permisos.
- Separar webhooks de CSRF navegador; signature/auth provider. Los endpoints GET/HEAD públicos son lectura sin side effects críticos.
- Incident response: contener, revocar claves/tokens, bloquear publicación/pagos, preservar evidencia, evaluar notificaciones legales, restaurar y post-mortem. No usar logs de tarjeta ni documentos sin redacción.
- Datos sensibles: sólo recolectar necesarios. Fiscal/contratos y backups con calendario de retención aprobado; borrar/anonimizar no sujeto a obligación; exportación segura por tenant; revisión de términos y Ley 172-13 con asesor.

## Gate
P02: pruebas de tenant isolation y auth, roles y RLS verificadas; P03: uploads/Excel; P06–P08: OAuth, payment, fiscal contract tests; P09: threat-model actualizado, pruebas negras, escaneo, backup restore y remediación. No declarar cumplimiento PCI/DGII por diseño; confirmar requisitos con proveedor/asesor.
