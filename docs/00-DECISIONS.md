# 00 — Decisiones, ADR y preguntas abiertas

Estado: base acordada en conversación + propuestas identificadas. Fecha 2026-12-28.

| ADR | Decisión de diseño | Estado / razón |
|---|---|---|
| ADR-01 | SaaS genérico multitenant, no supermercado exclusivo | Confirmado por usuario |
| ADR-02 | Rust y Redis desde inicio | Confirmado |
| ADR-03 | Next.js 16, Axum/Tokio, SQLx, PostgreSQL, Redis, Cloudflare R2, Railway | Propuesta consolidada; usuario defirió elección técnica |
| ADR-04 | Monolito modular Rust, binarios API/worker/migrator; monorepo | Propuesto para limitar complejidad |
| ADR-05 | Tablas compartidas con tenant_id y RLS; roles restringidos; tenant es negocio | Propuesto; tests obligatorios |
| ADR-06 | Un Next.js público, BFF same-origin; Rust privado; rutas de callback allowlist por BFF | Propuesto; evita CORS público y duplicación reglas |
| ADR-07 | Sesión opaca revocable, cookies Secure/HttpOnly/SameSite; PostgreSQL autoridad, Redis caché/rate | Propuesto; no JWT persistido en navegador |
| ADR-08 | URL por slug; dominios propios en fase futura | Propuesto, menor complejidad |
| ADR-09 | Catálogo reutiliza productos mediante snapshot publicado | Propuesto; evita datos borrador filtrados |
| ADR-10 | Contacto por WhatsApp y enlaces, luego checkout autónomo por tenant | Propuesto según conversación |
| ADR-11 | Cada comercio contrata/recibe sus ventas; SaaS cobra aparte | Alineado con objetivo, validar contratos |
| ADR-12 | Meta por cuenta profesional y OAuth; publicación condicionada al App Review | Alineado; no acceso sin aprobación |
| ADR-13 | DGII por PSFE autorizado inicialmente; adaptador directo posterior, no custodia de certificados | Propuesto por riesgo regulatorio |
| ADR-14 | PostgreSQL durable/outbox; Redis caché y señalización; R2 buckets privados y públicos separados | Propuesto |
| ADR-15 | Moneda DOP, zona America/Santo_Domingo por default; UTC almacenamiento; i18n es-DO | Propuesto; internacionalización futura |
| ADR-16 | MVP de publicación independiente de commerce y DGII | Propuesto para lanzar antes; módulos externos por gate |
| ADR-17 | Optimización de imágenes en Rust con originales privados inmutables, WebP adaptativo/lossless donde corresponde y pipeline limitado | Requisito usuario; algoritmo y umbrales propuestos para validar P03 |
| ADR-18 | Biblioteca privada tenant y biblioteca compartida curada, selección por GTIN/nombre/variante y referencias sin copia binaria | Requisito usuario; derechos de reutilización y alcance de uso obligatorios |

## Preguntas bloqueantes de P00
| ID | Pregunta / propuesta | Impacto |
|---|---|---|
| D01 | Marca, dominio, propietario legal y RNC de la empresa SaaS, correo soporte | DNS, privacidad, contratos |
| D02 | ¿Personas físicas y empresas? Propuesta ambos, onboarding mínimo y validación fiscal al activar DGII | Identidad y cumplimiento |
| D03 | ¿Una cuenta puede administrar varios negocios y varias sucursales? Sí, una membresía por negocio | Modelo tenant |
| D04 | Autenticación: inicio local verificado y TOTP admin, OAuth social de login opcional; proveedor de correo transaccional a seleccionar | Activación e identidad |
| D05 | Elegir región Railway, presupuesto, objetivos RPO/RTO y retención; prever región única inicial | Operaciones |
| D06 | Política de cobro: catálogo gratuito y suscripción por límites; precios/límites de ejemplo no definitivos; cobro manual inicialmente | Comercial |
| D07 | Proveedores concretos y acuerdos: Meta app, AZUL/CardNET, PSFE (cotizar Alanube/alternativas), email y KMS | Gates P06–P08 y P09 |
| D08 | ¿Quién responde a reembolsos, reclamos, incidentes y soporte? Propietario tienda para ventas; SaaS para suscripción y servicio | Contratos |
| D09 | Conservación de documentos fiscales, información personal, consentimiento analytics y términos de uso; confirmar con asesor legal/contable | P05/P08/P09 |
| D10 | ¿Stock solo informativo o venta reservada? Propuesta catálogo stock opcional, checkout solo si modo de disponibilidad definido | P07 |
| D11 | Política de emisión e-CF, impuestos/exenciones, redondeos y retenciones según operación, proveedor y normativa vigente | P08 bloqueante |
| D12 | Facturación propia del SaaS: entidad fiscal y flujo B2B/B2C independientes de tiendas | P08/P09 |
| D13 | Confirmar fuentes de imágenes compartidas y permisos de reutilización (web/externo), responsable curador, cuotas y retención; corpus y umbral de calidad | P03 diseño; derechos y presupuesto antes de publicar activos reales R1 |

Decisiones D01, D04, D05, D09 se deben confirmar antes de producción; D07/D11 bloquean cada respectiva integración en producción. Se permite avanzar con mocks/local y configuración configurable, sin inventar credenciales, tarifas, impuestos ni autorizaciones. No es obligatorio elegir precios o proveedor fiscal antes de implementar catálogo.
