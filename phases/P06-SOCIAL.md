# P06 — Marketing, promociones e Instagram

**Entrada:** P03–P05 green. **FR08; AT15–17,25,28.** 6–12 días + aprobación externa. Leer docs/03,06,08–10,14.

## Implementación
- [ ] P06-01: verify official Meta setup (Unified Login recommended at date; validate Business Portfolio, available scopes and host), create developer app only with authorization, sandbox account and callback, privacy/data deletion and App Review plan. No third-party live permission by default.
- [ ] P06-02: migrations connections/encrypted tokens/attempts/templates/posts/media/snapshots/results; validated templates render approved JPEG and caption, product snapshot, download and copy, no AI required.
- [ ] P06-03: OAuth via state linked to tenant/session + one-use, callback validation/token exchange and account selection/permissions, masked metadata, disconnect/re-auth, no storing password; per account limits and flag.
- [ ] P06-04: editor draft preview, approve, immediate/schedule with TZ; worker outbox and Meta adapter container/publish/status; remote idempotency/reconcile ambiguous, cancel race safe.
- [ ] P06-05: insights optional after approval, audit/status, webhook if applicable, documented app review screencast path and test instructions.
- [ ] P06-06: tests sandbox and mock, separate route allowlist; no live unless explicit consent/permissions. Release R2 delta P09.
- [ ] Validar rights de cada asset/version para descarga externa y publicación Meta, además de permiso vigente al generar y nuevamente antes de enviar; retiro bloquea nuevos jobs, notificar sobre publicaciones ya externas. JPEG compatible y preview; no prometer recuperación de copias externas.

## Gate
AT15 render preview and download valid; AT16 state replay/cross tenant/disconnect/expiry; AT17 schedule/429/timeout no blind retry, job dedup; AT28 evidence Meta app review/advanced access and consent before live. If external approval pending: release download-only and keep real publishing disabled; mark blocked not verified. Siguiente [P07](P07-COMMERCE.md).
