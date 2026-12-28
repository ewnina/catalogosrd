# P05 — Plataforma SaaS, planes, suscripciones y analytics

**Entrada:** P02–P04 green. **FR07/12/13; AT13/14/30.** 5–9 días. Leer docs/03,04,06,13,14.

## Implementación
- [ ] P05-01: migrations plans/versions/limits/subscriptions/usage/overrides/billing separate/audit and daily metrics; migrate placeholder plan from P02. Semilla configurable proposals.
- [ ] P05-02: entitlement service DB atomic counters and per action check, feature flags per tenant+env, tests concurrent, downgrade/grace policy non-destructive. 
- [ ] P05-03: superadmin platform dashboard (separate claims), tenant state management, subscription manual change/invoice/payment reference, support temporary grant+owner approval, block account/public route/jobs while preserve data.
- [ ] P05-04: Tenant plan/usage dashboard, upgrade request, export own data; no card auto charge until agreement; show feature unavailable.
- [ ] P05-05: minimum event collection and consent per policy, aggregate daily by tenant and catalog, durable idempotency, metric definitions, no raw PII. Owner dashboard and aggregated SaaS metrics.
- [ ] P05-06: acceptance and pilot onboarding with 2 fictitious tenants or authorized test shops, support feedback, record user stories and performance baseline.
- [ ] P05-07: integrar panel curador global y estado rights/expiración, cuotas bytes propios vs referencias, uso de biblioteca y piloto onboarding/import con 2 tiendas; AT33–35; no acceso implícito a contenido T.

## Gate
AT13 concurrent limits, inactive tenant blocks access, downgrade retains; AT14 dedup/aggregate scope; AT30 support grant expires/audit. R1 catalogue MVP functional. To launch R1 execute [P09](P09-RELEASE.md) catalogue scope now (security, privacy, backup/restore, prod approval). Continue P06 without assuming launch done. Siguiente [P06](P06-SOCIAL.md).
