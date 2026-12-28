# 05 — Identidad, autenticación y permisos

## Modelo escogido
Un servicio de identidad dentro del backend Rust; email/password local (hash Argon2id), verificación email y recovery vía tokens de un solo uso, TOTP MFA para owner/admin y superadmin, recuperación segura. OIDC opcional para login futuro, nunca confundirlo con OAuth de canales Meta. Usar librerías mantenidas; no diseñar criptografía propia. Decidir proveedor de correo en P00 y usar sink local. No Auth.js ni autoridad de sesión duplicada en frontend.

Sesión opaca aleatoria de 256 bits generada por CSPRNG; cookie host-only `__Host-session` Secure, HttpOnly, SameSite=Lax, Path=/, sin Domain en prod. Persistir SHA-256/HMAC del token aleatorio (no raw) y expiraciones/revocación en PostgreSQL; Redis cache auxiliar de metadatos con TTL breve. En el MVP, validar revocación y autorización vigente contra PostgreSQL en cada request protegido; nunca confiar en un resultado cacheado para omitir controles. Si la cache no está, consultar DB; si autoridad no disponible, negar ruta protegida. Para operaciones sensibles exigir además step-up; revocar/invalidate tras cambio/suspensión. Local usa configuración explícita HTTPS o cookie de dev distinta. No tokens en localStorage ni URLs.

TTL propuesta ajustable: sesión idle 30 min, absoluta 12 h admin, 7 días comprador sólo si se implementa login comprador; MFA step-up 10 min. No extender absoluta por refresh. Rate limits docs/04. CSRF: token ligado a sesión para métodos mutadores y comprobación Origin/Referer según política; login/logout/reset también protegidos (preauth token/origen). OAuth state de un uso, PKCE si proveedor lo admite, redirect exacto.

## Flujos
- Signup: validar email, normalizar según política sin asumir alias, password mínimo 12 máximo razonable sin truncar silencioso, bloquear passwords comprometidas si servicio aprobado, hash calibrado, challenge hash y exp 30 min; mensaje indistinguible de email existente; verificar via token una vez.
- Login: respuesta genérica, rate IP + cuenta, hash y TOTP si requerido, rotate sesión tras MFA; no escalar session preauth; listar tenants autorizados. Tenant se selecciona vía API y se revalida cada request, no confiar en cookie libre.
- Crear negocio: slug reservado/único normalizado, registrar tenant + owner member + rol default + configuración de entitlement básico provisional (se materializa en subscription de P05) en una transacción bootstrap estrecha; audit; si falla empresa no activa.
- Invitar: owner/admin con permiso, token ligado a email+tenant+rol, TTL 48h, aceptación tras email verificado, replay negado; rol asignado no supera lo permitido.
- Cambiar tenant: verificar membresía y estado; frontend puede tener varias pestañas; cada ruta lleva slug/ID y valida; evitar estado global inconsistente; nunca sobrescribir contexto de pool.
- Reset password/MFA: challenge hash one-use con TTL 15–30 min, rate, revocar sesiones, alertas; recovery codes hashed y consumidos bajo transacción; support recuperación manual documentada si pierde todo.
- Logout/logout-all: revocación durable + invalidación Redis; cookie expirada even on failure UI no claim; endpoints sin cache.
- Suspensión/removal: acceso y catálogo público deshabilitados según regla, jobs detenidos/reconciliación permitida, preservar datos legales; owner final no se elimina sin transferencia verificada.

## Matriz RBAC inicial
A=permitido; L=scope limitado; —=no. Permisos granulares prevalecen; todos restringidos por tenant.
| Permiso | Owner | Admin tienda | Editor | Comercial | Fiscal | Superadmin SaaS |
|---|---|---|---|---|---|---|
| tenant.manage | A | L | — | — | — | L (estado plataforma) |
| members.manage | A | L | — | — | — | — |
| catalog.read/write/publish | A | A | A | L lectura | — | — |
| media.upload | A | A | A | — | — | — |
| media.library.use | A | A | A | — | — | — |
| platform.library.manage | — | — | — | — | — | L (curador explícito, MFA) |
| social.connect / disconnect | A | L | — | — | — | — |
| social.draft | A | A | A | — | — | — |
| social.publish | A | A | L si explícito | — | — | — |
| orders.manage | A | A | — | A | L lectura | — |
| payments.configure | A | L step-up | — | — | — | — |
| payments.reconcile | A | A | — | A | L | — |
| payments.refund | A | L step-up | — | L sólo si explícito | — | — |
| fiscal.configure | A | L step-up | — | — | A step-up | — |
| fiscal.issue / query | A | L | — | — | A | — |
| subscription.manage | A | L | — | — | — | L plataforma |
| audit.read | A | L | — | — | L fiscal | L plataforma |
| platform.manage | — | — | — | — | — | A |
| support.scope.grant | A | — | — | — | — | L (solicita, no unilateral) |

Owner no puede ser removido como último activo; separar roles globales; permisos de administración no implican acceso a secretos sin step-up. Los secretos se muestran enmascarados, no se devuelven. Visitantes: sólo GET publicados y crear consultas/pedido invitado si habilitado, con rate y consent.
## Pruebas
Expired/revoked, session fixation, CSRF, cross-tenant ID, invita email distinto, replay token, owner last, role escalation, MFA step-up, Redis unavailable, replay OAuth, admin sin permiso tenant. Evidencia P02.

media.library.use permite buscar biblioteca privada propia y proyección global vigente, seleccionar y quitar referencias propias con permisos de edición; no acceder a originales globales, evidencia o tenant ajeno. platform.library.manage permite curar/retirar exclusivamente G con MFA y auditoría; no concede acceso a archivos T. Implementar desde P03 y mostrar en panel P05.
