# P09 — Hardening, pruebas de producción y lanzamiento

**Entrada:** según release (R1 P00–05, R2 añade P06, R3 P07, R4 P08). **FR13; AT25–30 + todos previos aplicables.** 5–9 días para conjunto; gate delta por release. Leer docs/04,09,14–18.

## Implementación/checklist
- [ ] P09-01: freeze scope y flags, revisar FR/AT y known risks; ejecutar migraciones desde vacía y upgrade, API contracts, E2E A/B, negative auth y RLS actual user, no secrets.
- [ ] P09-02: threat model/secure review con OWASP, dependency/secret/containers scans, pentest autorizado staging, resolver críticos/altos; revisar legal privacy/terms/PCI scope/fiscal contracts per feature, no prometer compliance.
- [ ] P09-03: carga sintética, medir baseline p95/99, DB pool, Redis eviction/rate, queue lag, product imports/media sizes; tuning based on data, cost budget alerts; prove no cross tenant visibility.
- [ ] P09-04: DR backup/restore a entorno aislado y verify R2 docs checksum/data ownership, reanudar idempotent pending y reconcile external; verificar RPO/RTO y decidir HA especialmente commerce/fiscal; incident runbooks y alert routing.
- [ ] P09-05: deploy UAT, real approved sandbox only, smoke mobile/desktop no prod transactions, user acceptance with demo stores, release notes, support procedures, operational checks.
- [ ] P09-06: approval for PROD, configure env and private network, DNS/WAF/HTTPS, no PG/Redis public, separate buckets/keys/callbacks, migrate expand/health, rollback compatible; smoke with safe test data. No paid actions without approval.
- [ ] P09-07: verify rollout and monitoring 24–48h, issues triage/postmortem. Publish only enabled scope; lock optional flags until external security and commercial gate. 
- [ ] Gate adicional R1 FR-15: AT31–36, corpus y visual review, calidad/compresión/CPU/R2 medidos, aislamiento, onboarding piloto, derechos autorizados, retiro multi-tenant y ventana de purge CDN probada, backup restore de originales/derivados/rights. Aprobar cuotas y retención; no inventar métricas ni licencias.

## Go / no-go
All relevant AT pass with report/date; no critical/untreated high risks; runtime RLS checked; restore measured, not assumed; App Review/issuer/payment evidence if applicable; consent/privacy and owner signoff. If fail, rollback or keep feature off. Record approval, version and artifact digest, not just checklist. P10 only after telemetry. 
