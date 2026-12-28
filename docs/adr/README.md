# ADR log

Registro de decisiones de arquitectura. Fuente inicial: tabla de `docs/00-DECISIONS.md` (2026-12-28). Cada ADR cambia de estado solo con la decisión del responsable de producto y fecha; no se marca Accepted por inferencia.

Estados: **Accepted** (confirmado por el usuario) · **Proposed** (propuesto, pendiente de revisión en el gate de P00) · **Superseded** · **Rejected**.

## Índice
| ADR | Decisión | Estado | Fecha | Revisión / verificación pendiente |
|---|---|---|---|---|
| ADR-01 | SaaS genérico multitenant, no exclusivo de supermercados | Accepted | 2026-12-28 | — |
| ADR-02 | Rust y Redis desde el inicio | Accepted | 2026-12-28 | — |
| ADR-03 | Next.js 16, Axum/Tokio, SQLx, PostgreSQL, Redis, Cloudflare R2, Railway | Proposed | — | Usuario delegó la elección técnica; fijar versiones en P01; región Railway = D05 |
| ADR-04 | Monolito modular Rust (API/worker/migrator), monorepo | Proposed | — | Confirmar en P01-01 |
| ADR-05 | Tablas compartidas con `tenant_id` y RLS; roles restringidos; tenant = negocio | Proposed | — | Tests AT-04/05 obligatorios (P02) |
| ADR-06 | Un Next.js público con BFF same-origin; Rust privado; callbacks por allowlist | Proposed | — | P01-04 |
| ADR-07 | Sesión opaca revocable (cookies Secure/HttpOnly/SameSite); PG autoridad, Redis caché/rate | Proposed | — | AT-03 (P02) |
| ADR-08 | URL pública por slug; dominios propios en fase futura | Proposed | — | P10 |
| ADR-09 | Catálogo reutiliza productos mediante snapshot publicado | Proposed | — | AT-10 (P04) |
| ADR-10 | Contacto por WhatsApp/enlaces; luego checkout autónomo por tenant | Proposed | — | P04 / P07 |
| ADR-11 | Cada comercio recibe sus ventas; el SaaS cobra aparte | Proposed | — | Validar contratos (D07) |
| ADR-12 | Meta por cuenta profesional y OAuth; publicación condicionada a App Review | Proposed | — | P06; App Review |
| ADR-13 | DGII vía PSFE autorizado; adaptador directo posterior; sin custodia de certificados | Proposed | — | D11, asesor legal; P08 |
| ADR-14 | PG durable/outbox; Redis caché y señalización; R2 público/privado separados | Proposed | — | P01, P03 |
| ADR-15 | DOP, America/Santo_Domingo, UTC en almacenamiento, i18n es-DO | Proposed | — | — |
| ADR-16 | MVP de publicación independiente de commerce y DGII | Proposed | — | Se confirma al aprobar el MVP (docs/BACKLOG.md §1) |
| ADR-17 | Optimización de imágenes en Rust, originales privados inmutables, WebP adaptativo/lossless, pipeline acotado | Proposed | — | Umbrales y algoritmo se validan en P03 (AT-31/32) |
| ADR-18 | Biblioteca privada por tenant + compartida curada; selección GTIN/nombre; referencias sin copia | Proposed | — | D13 (derechos y fuentes) |

## ADR candidatos (aún no redactados)
| Candidato | Surge de | Fase |
|---|---|---|
| Versiones fijadas de Rust/Node/Next.js y compatibilidad de Node 24 | P01-01 | P01 |
| Proveedor de correo transaccional | D04 | P02 |
| Proveedor KMS / cifrado envelope | D07 | P02–P06 |
| Región Railway, RPO/RTO, presupuesto | D05 | P09 |
| Modo de stock (informativo vs reservado) | D10 | P07 |
| Política e-CF, impuestos y redondeos | D11 | P08 |

## Cómo añadir un ADR
1. Copiar `0000-template.md` a `NNNN-titulo-corto.md` (siguiente número libre, ADR-19 en adelante).
2. Rellenar contexto, decisión, alternativas y consecuencias; enlazar fase, FR y AT afectados.
3. Añadir la fila al índice y actualizar `docs/00-DECISIONS.md` si corresponde.
4. Un ADR nunca se borra: se marca Superseded con enlace al sustituto.
5. Contradicciones con documentación de proveedor o requisitos legales confirmados: parar y pedir decisión (CLAUDE.md regla 12).
