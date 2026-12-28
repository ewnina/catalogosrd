# P07 — Pedidos, inventario y pagos por comercio

**Entrada:** P04/P05 green; P06 independent. **FR09/10; AT18–21,25,28.** 10–18 días + contratos. Leer docs/03,04,06,09,11,14.

## Implementación
- [ ] P07-01: decidir merchant model and store stock mode, delivery zones/pickup; validate AZUL/CardNET onboarding/certification and conditions, sandbox docs, PCI scope. No multi-tenant cart/custody.
- [ ] P07-02: migrations carts/customers/order/snapshot/inventory/movements/reservations; quotes/check prices/variants/tax and canonical currency; state ops, opaque guest order token, idempotency plus DB lock for reserve, release expire and movements exactly-once.
- [ ] P07-03: checkout UX/quote/pending order/tracking, admin order queue and delivery, payments manual transfer/contra entrega with evidence and audit; payment_state separate.
- [ ] P07-04: payment providers/connection creds masked+stepup/state; per-order links from allowlisted provider, manual verify unless official API supports. Adapter trait with mock provider, configure test/prod.
- [ ] P07-05: implement hosted AZUL and/or CardNET sandbox with exact docs, signed request/return/webhook, raw query/body verified, merchant/intent/amount/currency correlation, dedup/order lock, outbox. No PAN/CVV in platform.
- [ ] P07-06: refunds/void if supported, amounts constrained, reconciliation report and discrepancies, callback opaque routes, timeout/late capture/ambiguous state handling. Store provider ref & audit; emit source event for P08 not fake fiscal.
- [ ] P07-07: integration E2E per merchant, payment sandbox proofs, user instructions affiliation and enable state, legal contract scope. R3 gate P09.
## Gate
AT18 price tamper and wrong tenant fails, AT19 stock concurrency/expiry/late paid, AT20 wrong signature and merchant cross, duplicate/replay/order no double, AT21 reconciliation/refund/timeout; AT28 provider cert and PCI review before live. If provider external approval pending, release manual/link only if behavior verified and disclose; keep direct card disabled. Siguiente [P08](P08-DGII.md).
