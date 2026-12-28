# 15 — Plan maestro de implementación por fases

**Proyecto:** SaaS multitenant de catálogos digitales, Rust + Redis, social, e-commerce y DGII.
**Enfoque:** seguridad desde P01. Fases verticales, dependencias y gates. Esta es una estimación inicial para un desarrollador experimentado con apoyo de asistentes de código; no compromiso de fecha ni certificaciones. Revisar al cierre de cada etapa. Activaciones de terceros dependen de aprobaciones externas, sin duración garantizada.

| Fase | Objetivo | Dependencias | Esfuerzo orientativo | Gate / salida |
|---|---|---|---|---|
| P00 | Definir requisitos, ADR y entorno | — | 2–4 días | decisiones bloqueantes asignadas, backlog |
| P01 | Monorepo, API/web/worker, PG, Redis, CI, local | P00 | 4–7 días | build/tests green, health, local reproducible |
| P02 | Auth, RBAC, multitenant/RLS | P01 | 7–12 días | cross-tenant, sessions, onboarding comprobados |
| P03 | Productos, atributos, variantes, optimización y biblioteca de imágenes, Excel | P02 | 10–18 días | CRUD/import, calidad validada, R2 seguro, selección compartida con licencia |
| P04 | Catálogo público, versionado, QR, WhatsApp, SEO | P03 | 5–9 días | tienda publica catálogo en móvil, no draft leak |
| P05 | Superadmin/planes, límites, analytics, soporte | P02–P04 | 5–9 días | plan/quota, aislamiento, piloto catálogo |
| P06 | Promociones e Instagram | P03–P05 | 6–12 días + aprobación | download + sandbox; live sólo Meta permitido |
| P07 | Pedidos, pagos, inventario, conciliación | P04–P05 | 10–18 días + contratos | sandbox payment/stock no dup; live sólo certificado |
| P08 | Fiscal PSFE / DGII | P07 y acuerdos | 8–15 días + certificación | escenarios e-CF y evidencia regulatoria |
| P09 | Hardening release, UAT, operación, lanzamiento | por alcance liberado | 5–9 días | go/no-go con seguridad, restore y smoke |
| P10 | Evaluación y escalamiento | P09, métricas | continuo | ADR y tests antes de expandir |

**MVP catálogo:** P00–P05 (33–59 días laborables estimados, incluidos 2–4 días adicionales para FR-15), más gate P09 recortado al alcance disponible. P06 puede iniciarse en sandbox antes de comercio si no se anticipa activar live. P07 y P08 no son requisitos de lanzamiento del catálogo; requieren gates de release adicionales. Desarrollo completo P00–P09 estimado 62–113 días laborables más esperas de Meta, bancos, fiscal, validaciones legales y operación. Son horas/días netos orientativos, revisar según equipo, no promesa. Seguridad no se negocia para adelantar fecha.

## Secuencia de releases
- R1 Beta catálogo: P00–P05 (incluye FR-15 y verificación AT-31–36) + P09 mini-gate (RLS, backup restore, WAF/edge, privacidad, soportes) y negocios piloto.
- R2 Marketing: P06 + release gate delta. Inicialmente descarga manual si Meta restringido; programar/publicar sólo aprobado.
- R3 Comercio: P07 + release gate delta. Activar manual/link antes de bancaria cuando corresponda, no custodiar fondos.
- R4 Fiscal: P08 + release gate delta. Emitir sólo en entidades certificadas/autorizadas; tienda no activa usa vía independiente.
- R5 Escala: P10 cuando métricas lo justifican.
P09 hardening es transversal: no se hace únicamente al final. Cada release tiene UAT y aprobado. Producción sólo con autorización del usuario responsable.

## Definition of Ready
Fase anterior green/decisión de scope, user stories FR y acceptance ID, contrato API/datos, riesgos/secretos y dependencias identificados, entorno fixture/sandbox, rollback. Si credenciales/contratos no listos usar mock/disabled, contemplar dependencia y no cerrar gate live.
## Definition of Done
Código versionado, pruebas reales y resultados guardados, migraciones fresh/upgrade, autorización y negativos tenant, no secretos, documentación actualizada, OpenAPI consistente, UX responsive y accesible, logs/metrics, rollback/restore, gate aprobado por responsable. Un check sin evidencia es no completado.
## Responsabilidades
Producto: dueño del SaaS valida alcance, modelo, costos, permisos. Dev: Rust, Next, SQL, tests y docs. QA/staging: repetir gates con datos ficticios y casos negativos independientes. Seguridad/operaciones: scopes, secrets, restore, incident response. Legal/contable: DGII, PCI, privacidad y contratos. Proveedores: sandbox/certificación y condiciones. Aunque una persona cumpla varios roles, approvals documentados antes de live.

## Backlog y estado
Registrar cada historia con fase/ID, estado TODO/DOING/BLOCKED/VERIFIED, esfuerzo, criterio y PR; issues GitHub. Crear docs/IMPLEMENTATION-STATUS.md desde P00, completar tras cada fase sin marcar trabajos aún no ejecutados. Roadmap detallado en [README](../README.md) y phases/Pxx. 
