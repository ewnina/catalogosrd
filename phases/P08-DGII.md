# P08 — DGII y facturación electrónica por entidad fiscal

**Entrada:** P07 green para operación orden; PSFE en evaluación desde P00. **FR11/12; AT22–24,28.** 8–15 días + certificación. Leer docs/03,04,06,09,11–14,17.

## Implementación
- [ ] P08-01: validar RNC/PSFE vigente listado oficial, contrato API multiempresa por RNC/documento, firma y retención (no custodiar claves privadas/certificados), confirmar D09/D11/D12 con asesor; PSFE sandbox y set certification official. Direct provider interface sólo futuro regulado.
- [ ] P08-02: migrations fiscal entities/config/provider secrets/sequences/tax/customers/documents/artifacts/submissions/responses/audit/inbound; RLS per issuer+tenant, stable unique source/ref/environment/encf, numbers exact, immutability.
- [ ] P08-03: onboarding fiscal per RNC, multiple store association, validate identity/provider rights and allowed types/env, masked credential stepup, eCF status UI; feature off by default; SaaS issuer separate.
- [ ] P08-04: fiscal event/domain calculation and snapshot from operation permitted; tax classification and type, precision, rounding per docs verified. E31/E32/RFCE threshold and E34; other types required by PSFE/cert, receiver/approval as applicable. Single numbering authority, no Redis source of sequence.
- [ ] P08-05: provider adapter submit/status/artifacts, outbox retry policy, provider refs/track IDs, dedup/raw verified callback or poll, pending/conditional/rejected/contingency. Ambiguous timeout reconcile first. No fake XML/QR or submit prod.
- [ ] P08-06: RI/QR and signed XML private R2 with checksum, download authorization, evidence audit/retention/export, credit note references/amount and refund separate. Use XSD and exact specs, tests official set.
- [ ] P08-07: certify issuer/provider per expectations and document official scope, contingency/restore, receive and respond authorized when needed, train operators. Activate production only approved and per issuer with explicit confirmation. R4 gate P09.
## Gate
AT22 unsupported provider/env blocks, no key custody; AT23 official fixtures including E32 boundary/RFCE, E31 buyer, E34 reference, decimal and duplicate numbering/retry; AT24 actual provider state & artifact, download scope; AT28 documentation authorization, legal and PII retention, contingency. If approval pending keep disabled and manual external invoice by authorized channel. Siguiente [P09](P09-RELEASE.md).
