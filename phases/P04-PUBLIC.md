# P04 — Publicación, catálogos públicos, QR y WhatsApp

**Entrada:** P03 green. **FR05/06/13; AT10–12,29.** 5–9 días. Leer docs/03,06–09,14.

## Implementación
- [ ] P04-01: public snapshot tables, G safe slug routing, publish with revision and immutable data, active pointer, validation and outbox; unpublish/suspend revoke, history and optimistic conflict. Limit public fields; visibility and offer dates in business TZ.
- [ ] P04-02: GET public API routes resolved by normalized slug; query filters snapshot full text/search, pagination, price visibility and variants. No fallback draft/pool without tenant. Private preview only. 
- [ ] P04-03: Redis cache-aside versioned keys; invalidation on publish/unpublish/suspend and R2 CDNs; verify unpublished pointer in DB; bounded fallback/timeout, observability and retry purge.
- [ ] P04-04: storefront SSR responsive, category filters/search, product detail/variant, theme brand, not found/expired, OG/canonical/sitemap published-only, images versioned. Accessibility keyboard/contrast.
- [ ] P04-05: QR to stable public URL, URL share, WhatsApp sanitized business E.164 number, encoded message products/qty/price indicative, do not include buyer data in URL; optional inquiry storage/consent, manual contact if no WhatsApp.
- [ ] P04-06: pilot end-to-end two tenants, public visitor no login, no commerce or DGII if flags off, public API rate, purchase request not paid order yet. 
- [ ] P04-07: srcset/sizes con derivados aprobados; incluir asset/version/policy revision en referencias snapshot, bloquear revocación/expiración en PG, placeholder, outbox purge/delete y aviso a afectados; AT36 con caché caliente y Redis caído.

## Gate
AT10 draft & cross-tenant leak denied, publish version, unpublish old route immediately API/within declared cache purge bound; AT11 mobile search/QR/WhatsApp; AT12 Redis outage fallback no security bypass; AT29 test responsive. Demo share actual staging URL for test shop only. Siguiente [P05](P05-SAAS.md).
