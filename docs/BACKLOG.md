# BACKLOG — Historias por FR, estimación, dependencias y AT (P00-03)

Estado: **borrador para aprobación del responsable de producto** (2026-12-28). Nada aquí está implementado.
Fuentes: `docs/01-PRODUCT.md`, `docs/15-IMPLEMENTATION-PLAN.md`, `docs/16-TEST-STRATEGY.md`, `docs/18-TRACEABILITY.md`, `phases/P01–P10`.

**Convenciones**
- Estimación en días laborables netos, rango mín–máx, para un desarrollador con asistentes de código. Es orientativa, no compromiso; el rango por fase sale de `docs/15`, el reparto por historia es una propuesta inicial a revisar al cerrar cada fase.
- Estados: TODO / DOING / BLOCKED / VERIFIED. Todo está en TODO salvo indicación. Un check sin evidencia es no completado.
- Sin remoto GitHub todavía: cada fila es el borrador de un issue (ID = título del issue). Se crearán como issues cuando se autorice el repo remoto.
- AT = caso de aceptación de `docs/16`. Dep. = dependencias distintas de "fase anterior en gate verde".

## 1. Matriz de alcance

| Release | Fases | Alcance | En MVP |
|---|---|---|---|
| R1 Beta catálogo | P00–P05 + mini-gate P09 | FR-01–07, FR-13, FR-15 | **Sí** |
| R2 Marketing | P06 | FR-08 (descarga manual primero; Meta live solo con App Review) | No |
| R3 Comercio | P07 | FR-09, FR-10 | No |
| R4 Fiscal | P08 | FR-11, FR-12 (facturación) | No |
| R5 Escala | P10 | FR-14 | No |

Servicios que permanecen **disabled** (feature flag `false`) en R1: publicación Meta, pagos AZUL/CardNET, checkout/pedidos, e-CF/PSFE, cobro automático de suscripción, dominios propios. Ninguno exige credenciales reales para avanzar; se desarrollan con mock/sandbox.

## 2. Resumen por FR

| FR | Tema | Fase | Estimación fase (días) | AT | Release |
|---|---|---|---|---|---|
| FR-01 | Identidad | P02 | 7–12 (compartido con FR-02) | 03, 06, 30 | R1 |
| FR-02 | Negocio, miembros, tenant | P02 | incl. arriba | 04, 05, 06 | R1 |
| FR-03 | Catálogo genérico | P03 | 10–18 (compartido FR-03/04/05/15) | 07 | R1 |
| FR-04 | Medios y Excel | P03 | incl. arriba | 08, 09 | R1 |
| FR-05 | Versiones y publicación | P03–P04 | P04 5–9 | 10, 12 | R1 |
| FR-06 | Público, QR, WhatsApp | P04 | incl. arriba | 10, 11, 29 | R1 |
| FR-07 | Planes, límites, analytics | P05 | 5–9 | 13, 14, 30 | R1 |
| FR-08 | Promociones e Instagram | P06 | 6–12 + aprobación Meta | 15, 16, 17, 28 | R2 |
| FR-09 | Pedidos y stock | P07 | 10–18 + contratos | 18, 19 | R3 |
| FR-10 | Pagos por comercio | P07 | incl. arriba | 20, 21, 28 | R3 |
| FR-11 | DGII / e-CF | P08 | 8–15 + certificación | 22, 23, 24, 28 | R4 |
| FR-12 | Facturación SaaS | P05 (manual) / P08 / P10 | — | 13, 21, 24 | R1 manual; R4/R5 |
| FR-13 | Seguridad y operación | P01–P09 | P01 4–7; P09 5–9 | 01, 02, 04, 05, 12, 25–30 | transversal |
| FR-14 | Escala | P10 | continuo | 26, 27, 28 | R5 |
| FR-15 | Optimización y biblioteca de imágenes | P03–P05, P09 | +2–4 dentro del MVP | 31–36 | R1 |

Total MVP (P00–P05): 33–59 días según `docs/15`. Suma de las historias P01–P05 de abajo: 31–55; el resto corresponde a P00 (2–4) y holgura de integración por FR-15 (tomado de `docs/15`).

## 3. Historias — MVP (R1)

### P00 — Descubrimiento (2–4 d)
| ID | Historia | FR | Est. | Dep. | AT / evidencia | Estado |
|---|---|---|---|---|---|---|
| P00-01 | Confirmar entidad, marca, dominio, firmante, soporte | — | — | Responsable de producto (D01) | Respuesta registrada | BLOCKED |
| P00-02 | Revisar D01–D13 con propietario y fecha | — | — | P00-01 | Tabla en IMPLEMENTATION-STATUS | DOING |
| P00-03 | Este backlog + congelar MVP | — | 0.5 | Aprobación de producto | Este documento aprobado | DOING |
| P00-04 | Repo remoto, branch protection, convenciones | FR-13 | 0.5 | Autorización para repo remoto; instalar `gh` | Versiones de herramientas ejecutadas | DOING |
| P00-05 | Status, ADR log, datasets ficticios, retención | FR-13 | 0.5 | — | `docs/adr/`, datasets, política de retención | DOING |
| P00-06 | Diagramas, threat model, criterios de piloto | FR-13 | 1 | P00-02 | Revisión UX y threat model | TODO |

### P01 — Fundamentos (4–7 d) · FR-13 · AT-01, 02, 25
| ID | Historia | Est. | Dep. | AT |
|---|---|---|---|---|
| P01-01 | Monorepo, Cargo workspace, versiones fijadas, lockfiles | 0.5–1 | ADR de versiones (Node 24 vs requisito de Next.js 16) | 02 |
| P01-02 | Docker Compose Postgres/Redis, roles DB, migraciones de infraestructura | 0.5–1 | P01-01 | 01 |
| P01-03 | API Axum: config tipada, pools, Problem Details, request-id, logs con redacción, health | 1–1.5 | P01-02 | 01 |
| P01-04 | Next.js skeleton, BFF allowlist, OpenAPI base y cliente TS | 0.5–1 | P01-03 | 01 |
| P01-05 | Worker con lease/outbox y utilidades Redis (cache/rate) | 0.5–1 | P01-02 | 25 |
| P01-06 | Dockerfiles non-root, GitHub Actions, escaneo de secretos/dependencias | 0.5–1 | P01-01 | 02 |
| P01-07 | Documentación de arranque, comandos y reset de datos de prueba | 0.5 | P01-01..06 | 01, 02 |

### P02 — Identidad, multitenancy, RBAC (7–12 d) · FR-01, 02, 13 · AT-03–06, 30
| ID | Historia | Est. | Dep. | AT |
|---|---|---|---|---|
| P02-01 | Migraciones identidad/tenant con RLS, FKs compuestas, bootstrap acotado | 1–2 | P01 | 05 |
| P02-02 | Signup, verificación, reset, login Argon2id, sesión revocable, MFA, CSRF, rate limit | 2–3 | P02-01; proveedor de correo (D04) o sink de correo | 03, 06 |
| P02-03 | Crear negocio, slug, selector de tenant, roles, invitaciones, último owner protegido | 1–2 | P02-01 | 04, 06 |
| P02-04 | Middleware sesión+tenant, guard RBAC, helper transacción RLS, auditoría append-only | 1–2 | P02-02, 03 | 04, 05, 30 |
| P02-05 | UX auth, dashboard, miembros y roles | 1–2 | P02-02..04 | 03, 06 |
| P02-06 | OpenAPI/cliente, E2E con dos tenants, suspensión inmediata | 1 | P02-05 | 04 |

Permisos `media.library.use` y `platform.library.manage` se definen aquí (implementación funcional en P03).

### P03 — Catálogo, medios, Excel, biblioteca (10–18 d) · FR-03, 04, 05, 15 · AT-07–09, 31–35
| ID | Historia | Est. | Dep. | AT |
|---|---|---|---|---|
| P03-01 | Migraciones catálogo, atributos, variantes, precios; semillas ficticias | 1–2 | P02 | 07 |
| P03-02 | Servicios y API de productos: revisión, SKU único, precio decimal | 1–2 | P03-01 | 07 |
| P03-03 | UI tabla genérica, formulario de producto, registro de atributos | 1–2 | P03-02 | 07 |
| P03-04 | Subida a R2/S3 dev, original inmutable, procesamiento acotado | 1.5–2.5 | P03-01; credenciales dev de almacenamiento | 09, 31, 32 |
| P03-05 | Importación Excel: mapeo, dry-run, confirmación idempotente | 1–2 | P03-02 | 08 |
| P03-06 | CRUD de catálogos y orden de ítems, borrador/preview | 1–1.5 | P03-02 | 07 |
| P03-07 | Docs API, pruebas negativas, limpieza de assets, upgrade de migración | 0.5 | P03-01..06 | 07–09 |
| P03-08 | Pipeline de imágenes con corpus, límites y evidencia de calidad (doc 19) | 1.5–2.5 | P03-04; corpus de pruebas ficticio | 31, 32 |
| P03-09 | Biblioteca privada y compartida, panel curador, derechos, referencias | 1–2 | P03-04; **D13** (fuentes y derechos) | 33, 34 |
| P03-10 | Búsqueda/selección GTIN, onboarding, candidatos en dry-run con confirmación explícita | 0.5–1 | P03-05, 09 | 34, 35 |

### P04 — Publicación pública (5–9 d) · FR-05, 06, 13 · AT-10–12, 29, 36
| ID | Historia | Est. | Dep. | AT |
|---|---|---|---|---|
| P04-01 | Snapshots públicos, puntero activo, publicar/despublicar, outbox | 1–1.5 | P03 | 10 |
| P04-02 | API pública por slug con filtros y búsqueda | 0.5–1 | P04-01 | 10 |
| P04-03 | Caché Redis versionada, invalidación y fallback acotado | 1–1.5 | P04-02 | 12 |
| P04-04 | Storefront SSR responsive, SEO, accesibilidad | 1–2 | P04-02 | 11, 29 |
| P04-05 | QR, compartir, WhatsApp con mensaje sin PII | 0.5–1 | P04-04 | 11 |
| P04-06 | Piloto E2E con dos tenants y límite de tasa pública | 0.5–1 | P04-01..05 | 10, 11 |
| P04-07 | srcset/derivados aprobados, bloqueo por revocación en PG, purga | 0.5–1 | P04-01, P03-09 | 36 |

### P05 — SaaS, planes, analytics (5–9 d) · FR-07, 12 (manual), 13 · AT-13, 14, 30, 33–35
| ID | Historia | Est. | Dep. | AT |
|---|---|---|---|---|
| P05-01 | Migraciones planes/límites/suscripciones/uso | 0.5–1 | P02 | 13 |
| P05-02 | Servicio de entitlements atómico y feature flags | 1–1.5 | P05-01 | 13 |
| P05-03 | Panel superadmin, estados de tenant, soporte temporal con auditoría | 1–2 | P05-02 | 13, 30 |
| P05-04 | Dashboard de plan y uso del tenant, exportación propia | 0.5–1 | P05-02 | 13 |
| P05-05 | Eventos con consentimiento, agregados diarios, dedup | 1–1.5 | P04; política de consentimiento (D09) | 14 |
| P05-06 | Aceptación y onboarding piloto con 2 tiendas ficticias/autorizadas | 0.5–1 | P05-01..05; criterios de piloto (P00-06) | 13, 14 |
| P05-07 | Panel curador global, cuotas, piloto de importación | 0.5–1 | P03-09, P05-03 | 33, 35 |

### P09 mini-gate R1 (según `docs/15`, 5–9 d transversales) · FR-13 · AT-25–30, 31–36
Historias P09-01..07 de `phases/P09-RELEASE.md` recortadas al alcance catálogo: migraciones desde vacío y upgrade, RLS con rol real, pentest autorizado en staging, carga, restore aislado, UAT, aprobación de PROD. **Bloqueado por D01, D04, D05, D09** (confirmar antes de producción).

## 4. Historias — post-MVP (nivel épica; estimación por historia pendiente de refinar)

| Fase | Release | Historias | Estimación de fase | Bloqueos externos |
|---|---|---|---|---|
| P06 | R2 | P06-01..06 + validación de derechos | 6–12 d | App Review de Meta (D07); sandbox/mock hasta entonces |
| P07 | R3 | P07-01..07 | 10–18 d | Afiliación AZUL/CardNET por comercio, alcance PCI, D06/D08/D10 |
| P08 | R4 | P08-01..07 | 8–15 d | PSFE autorizado, D11, D12, asesor legal (D09); no custodiar certificados |
| P10 | R5 | 10 líneas de `phases/P10-SCALE.md` | continuo | Métricas de R1+; un ADR por cambio |

## 5. Acciones de proveedores (sin contratar nada sin aprobación)

| Acción | Origen | Estado | Nota |
|---|---|---|---|
| Cotizar PSFE (Alanube y alternativas) | P00-03, D07 | TODO | Solo cotización |
| Consultar adquirentes AZUL/CardNET | P00-03, D07 | TODO | Solo consulta |
| Preparar material de App Review de Meta | P00-03, D07 | TODO | Sin crear app ni usar cuentas reales |
| Elegir proveedor de correo transaccional | D04 | TODO | Sink local mientras tanto |
| Elegir proveedor KMS | D07 | TODO | — |
| Región Railway, presupuesto, RPO/RTO | D05 | TODO | UNKNOWN |

## 6. Riesgos del backlog
- Las estimaciones por historia son una distribución propia de los rangos de fase, sin medición previa.
- P03 es la fase más grande y con más incertidumbre (calidad de imágenes, derechos D13).
- D01/D04/D05/D09 no bloquean P01–P05 pero sí el lanzamiento de R1.
- Node 24 debe validarse contra Next.js 16 antes de fijar versiones en P01-01.

## 7. Aprobación del MVP (gate de P00)
| Campo | Valor |
|---|---|
| Aprobado por | UNKNOWN |
| Fecha | UNKNOWN |
| Evidencia | UNKNOWN |
