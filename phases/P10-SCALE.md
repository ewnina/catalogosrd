# P10 — Escalabilidad y evolución

**Entrada:** release en operación con métricas y feedback. **FR14.** Sin plazo fijo. No anticipar microservicios por moda.

## Backlog graduado
- [ ] Analizar p95, error rates, cache hit, DB slow queries, queue lag, budget y churn; establecer SLO revisados. Crear ADR por cambio, medir antes/después; no escalar por cálculo teórico.
- [ ] Mejorar índices PG, query plans, pooling, media CDN, cache stampede y worker concurrency per tenant; Redis dedicado auth/cache si presión; PostgreSQL HA/PITR, Redis HA según RPO/RTO probado.
- [ ] Multi-store avanzado, inventario POS/ERP con external IDs y sync idempotente, reservas y reconciliación; no duplicar fuente de verdad.
- [ ] Dominios personalizados: ownership DNS verify, TLS, host canonical/slug mapping, revoke, tenant isolation cache key, soporte. Branding white-label only permitted assets.
- [ ] Suscripción automática y billing SaaS (PSFE issuer propio si aplica), plan versioning, proration acordado, invoice/reconcile; proveedores locales aprobados.
- [ ] Otros canales Meta Facebook/WhatsApp Business con permisos y modelos adecuados; scheduler/plantillas más avanzadas y métricas, no envío spam ni automatización fuera políticas.
- [ ] Tipos e-CF y recepción/aprobación según cert; evaluar integración directa DGII y modelo firma autorizado, obtener PSFE autorización y asesoría legal antes de habilitar.
- [ ] PWA o app móvil, internacionalización/multimoneda, un API contract; revisar market-specific tax/payments y privacidad.
- [ ] Considerar separar worker/media o módulos cuando métricas indiquen acoplamiento/carga/equipo, preservar tenant context, outbox, contrato y consistency; migración por pruebas.
- [ ] Marketplace multi-merchant/split payments sólo nuevo proyecto/ADR con procesador y revisión regulatoria; no usar cuentas del SaaS para custodiar ventas por defecto.

Cada ampliación requiere requisitos, test contract/tenant, seguridad, presupuesto, rollout reversible y gate P09 delta. Medir retorno operativo y necesidades, no repetir fases sin evidencia.
