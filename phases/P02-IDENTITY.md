# P02 — Autenticación, multitenancy y permisos

**Entrada:** P01 green. **FR01/02/13; AT03–06/30.** 7–12 días. Leer docs/03–07.

## Implementación
- [ ] P02-01: migraciones users, sessions/challenges, MFA, tenants/members/roles/invites/settings/stores/audit. RLS for every T, composite FK/unique, restricted bootstrap. Verify pg_roles and policies.
- [ ] P02-02: signup/verify/reset/login Argon2id, generic responses, mail sink, token hashes, CSPRNG session, persist PG/cache Redis, idle+absolute TTL, revoke, MFA enroll/recover. Origin/CSRF, headers, rate atomic. No passwords/logs or secrets UI.
- [ ] P02-03: tenant create owner and primary membership + default store/plan placeholder transaction; slug reserve, tenant selector resolve, active checks each endpoint. Roles templates granular, invite/accept/remove, last owner and grant restrictions.
- [ ] P02-04: middleware extract session and tenant, RBAC guard, RLS transaction helper/repository boundary; tests against runtime role. Platform admins own role, support grant no bypass; audit append-only redacted.
- [ ] P02-05: UX auth, verification, login MFA, recovery, tenant dashboard/settings/profile/branding placeholders, member/roles tables. Error codes i18n.
- [ ] P02-06: OpenAPI and client updated, E2E two tenants, unauthorized redirects UX not security, suspend tenant and sessions immediate.
Definir permisos media.library.use y platform.library.manage separados desde P02, su implementación funcional en P03; preparar onboarding con selección de imágenes opcional sin acceso a otra tienda.

## Gate / evidencia
AT03 session issues/revoked; AT04 attempt get/update/delete other UUID direct API; AT05 missing_context A→B pool reuse and cross FK; AT06 editor cannot grant role, invite replay, last owner, CSRF, MFA; AT30 redacted audit and support grant. Inspect pg_roles in actual deployed role; no bypass. 
Demo: owner A creates store and invites editor; owner B cannot read any tenant A data. Gate green required before catalog. Siguiente [P03](P03-CATALOG.md).
