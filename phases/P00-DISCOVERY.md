# P00 — Descubrimiento, decisiones y preparación

**Entrada:** objetivos de usuario y [decisiones](../docs/00-DECISIONS.md). **Esfuerzo:** 2–4 días. No implementar app en esta fase.

## Historias y tareas
- [ ] P00-01: confirmar la entidad comercial SaaS, marca provisional, dominio, usuarios objetivo (tiendas de cualquier sector), mercado inicial RD, quién firma contratos y soporte.
- [ ] P00-02: revisar D01–D12; marcar confirmado/propuesto/bloqueante, propietario, fecha y plan de resolver. Decidir proveedor email, KMS, región, RPO/RTO y presupuesto piloto. Proponer naming sin registro DNS.
- [ ] P00-03: desglosar FR-01–14 en issues con estimación, dependencias y AT; congelar MVP catálogo P00–P05 + gate proporcional. Definir qué servicios permanecen disabled. Cotizar PSFE, consultar adquirentes y preparar App Review; no contratar sin aprobación.
- [ ] P00-04: crear repo privado GitHub si se autoriza, branch protection y convenciones commits/PR. Instalar Rust/node/git/Docker usando docs oficiales y comprobar versiones; no actualizar herramientas corporativas sin autorización.
- [ ] P00-05: crear docs/IMPLEMENTATION-STATUS.md, docs/ADR log y checklist por release. Definir datasets ficticios (tiendas A/B, attrs de ropa/alimentos, 2 users cada) y políticas de retención propuestas. 
- [ ] P00-06: diagramar onboarding y publicar catálogo de extremo a extremo; review UX y threat model; definir criterios de piloto (2 tiendas de perfiles distintos, validación con negocio).

## Entregables
Backlog con fases/AT, decisiones registradas, matriz de alcance MVP/post, inventario de riesgos y proveedores, entorno de desarrollo verificado. Documentar valores pendientes como UNKNOWN y feature flags false. No usar credenciales reales.

## Gate
Revisión de ADR, aprobación de MVP, responsable de decisiones, presupuesto/contratos pendientes claramente assignees, estrategia técnica lista. Se puede iniciar P01 sin PSFE/pagos/Meta live; no lanzar producción sin decisiones bloqueantes correspondientes. Registrar fecha, aprobación y evidencia real. Siguiente: [P01](P01-FOUNDATION.md).
