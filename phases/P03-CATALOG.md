# P03 — Catálogo genérico, productos, variantes y medios

**Entrada:** P02 green. **FR03/04/05/15; AT07–09,31–35.** 10–18 días. Leer docs/03,04,06–09,19.

## Implementación
- [ ] P03-01: migrations categorías/brands/units/attributes/options/products/variants/SKU registry/prices/media/catalog drafts; typed validation, default currencies and constraints, RLS+FK; seed fictitious supermarket and clothing.
- [ ] P03-02: services/repositories/API products with pagination filters and revision, category cycle prevention, SKU uniqueness across variants, attribute types, combination signature, price precedence, decimal representation, status archive not destructive.
- [ ] P03-03: UI generic reusable data table with server filters and pagination, column visibility preference per tenant-user, editable product form, category/brand/attribute registry, image sort.
- [ ] P03-04: R2 or dev S3, separate private staging/public approved, presign PUT, complete size/mime/checksum, process worker limit pixels, preserve SHA-256 original, adaptive WebP/lossless, objective quality checks and manual corpus review; no public original or URL remote fetch. Rate + quota placeholder.
- [ ] P03-05: Import Excel template, upload, mapping, dry-run, row-level normalized/errors, preview, confirm fingerprint/idempotency and strategy, chunks/report, detect formulas/malicious archives; no write in preview.
- [ ] P03-06: catalog CRUD and items reusable through pivot, drag reorder accessible, theme config allowlist, draft revision/preview. No public endpoint until P04.
- [ ] P03-07: API docs generated, tests negative, asset cleanup job and quotas hooks, migration upgrade with existing data.
- [ ] P03-08: bounded Rust image pipeline profiles and benchmark corpus, color/orientation/alpha, responsive renditions, resource/budget limits, outbox idempotency and quality evidence per docs/19.
- [ ] P03-09: G shared_image_assets/rights/derivatives and approved projection, T logical media references, private library search, curador MFA UI mínima y API, verified licenses, version/withdraw events, global ref reuse without copying.
- [ ] P03-10: search/selection by GTIN/name/brand/presentation, product and variant picker, onboarding and Excel dry-run candidate matching + explicit confirmation, recheck rights, no overwrite by default; test two tenants and 100 rows.

## Gate
AT07 type/duplicate/cross-FK/revision concurrent; AT08 dry-run 100% readonly, mixed invalid/valid, safe reimport, report; AT09 malicious upload, oversized/format, other tenant complete/get, approved ready media. Demo one product with variants reused in two drafts and bulk xlsx imports 100 fixture rows. AT31–35: ver docs/19/16; retiro global en publicación se completa y prueba en P04. No secret/PII in processed documents. Siguiente [P04](P04-PUBLIC.md).
