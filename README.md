# Catalog Platform — Blueprint de desarrollo SaaS

**Versión:** 1.1 | **Fecha:** 2026-12-28 | **Idioma:** español  
**Estado:** especificación para implementar; no contiene una aplicación ejecutable ni acredita certificaciones externas.

## Objetivo
Plataforma SaaS multitenant para que tiendas de cualquier sector creen catálogos públicos, gestionen productos, publiquen promociones en redes sociales y, cuando estén habilitadas, reciban pedidos, cobren mediante su propia pasarela y emitan comprobantes electrónicos dominicanos. Una tienda puede empezar solamente con un catálogo y WhatsApp.

## Decisiones base
- Next.js 16, TypeScript, Tailwind CSS y shadcn/ui para el frontend; Rust estable, Axum, Tokio, SQLx y PostgreSQL para el backend; Redis desde P01.
- Monorepo, monolito modular y proceso worker independiente; OpenAPI como contrato. Next.js no accede directamente a PostgreSQL ni duplica reglas de negocio.
- Railway para servicios persistentes, Cloudflare para DNS/CDN/seguridad perimetral y R2 para imágenes y almacenamiento de objetos; GitHub Actions, Docker Compose local.
- Aislamiento por tenant mediante autorización en Rust, restricciones compuestas en PostgreSQL y RLS. Cada entidad fiscal y cuenta de pago pertenece a un negocio; varias sucursales pueden compartir RNC.
- Cobros de ventas directamente al comercio; suscripciones SaaS separadas. Instagram y pagos autoservicio cuando el proveedor lo permita. DGII vía proveedor autorizado inicialmente, sin guardar claves privadas de certificados en este SaaS.
- Seguridad y pruebas desde el primer sprint. Funciones comerciales dependientes de aprobación externa permanecen deshabilitadas hasta superar sus gates.

- Optimización profesional de imágenes en Rust con originales privados, WebP adaptativo y calidad medida; biblioteca privada por negocio y biblioteca compartida de activos autorizados desde P03.

## Cómo iniciar con Claude Code
1. Copiar todo el contenido de este paquete a la raíz de un repositorio nuevo (no copiar a producción).
2. Leer [CLAUDE.md](CLAUDE.md), [decisiones](docs/00-DECISIONS.md), [alcance](docs/01-PRODUCT.md) y [plan maestro](docs/15-IMPLEMENTATION-PLAN.md).
3. Resolver las decisiones bloqueantes de P00 antes de configurar servicios reales.
4. Ejecutar las fases una por una en orden; no avanzar si falla el gate de la fase.
5. Mantener un registro de cambios, pruebas y decisiones. Usar credenciales de sandbox, datos ficticios y feature flags antes de habilitar terceros.

**Prompt inicial sugerido:** «Lee CLAUDE.md y los documentos indicados por P00. Resume los criterios, revisa las decisiones bloqueantes y comienza solamente P00. No habilites producción ni desarrolles fases posteriores sin revisar el gate. Registra los artefactos y pruebas reales».

## Índice
| Documento | Contenido |
|---|---|
| [CLAUDE.md](CLAUDE.md) | Contrato de trabajo del agente |
| [00-DECISIONS](docs/00-DECISIONS.md) | ADR iniciales, supuestos y preguntas |
| [01-PRODUCT](docs/01-PRODUCT.md) | Usuarios, alcance, requisitos y límites |
| [02-ARCHITECTURE](docs/02-ARCHITECTURE.md) | Topología, repositorio, dependencias |
| [03-DATABASE](docs/03-DATABASE.md) | Modelo lógico de datos, tipos y migraciones |
| [04-SECURITY-TENANCY](docs/04-SECURITY-TENANCY.md) | RLS, seguridad y amenazas |
| [05-AUTH-RBAC](docs/05-AUTH-RBAC.md) | Sesiones, identidades y permisos |
| [06-API-CONTRACT](docs/06-API-CONTRACT.md) | REST, errores, endpoints y contrato |
| [07-UX-FRONTEND](docs/07-UX-FRONTEND.md) | Rutas, pantallas y UX |
| [08-CATALOG-MEDIA](docs/08-CATALOG-MEDIA.md) | Catálogo, atributos, Excel, R2 |
| [09-REDIS-WORKERS](docs/09-REDIS-WORKERS.md) | Caché, sesiones, outbox y jobs |
| [10-SOCIAL-PUBLISHING](docs/10-SOCIAL-PUBLISHING.md) | Meta, OAuth y marketing |
| [11-COMMERCE-PAYMENTS](docs/11-COMMERCE-PAYMENTS.md) | Pedidos, pagos y conciliación |
| [12-FISCAL-DGII](docs/12-FISCAL-DGII.md) | e-CF, proveedor, firma y certificación |
| [13-SUBSCRIPTIONS-ANALYTICS](docs/13-SUBSCRIPTIONS-ANALYTICS.md) | Planes, límites y cobros SaaS |
| [14-DEPLOYMENT-OPERATIONS](docs/14-DEPLOYMENT-OPERATIONS.md) | Railway, Cloudflare, CI, runbooks |
| [15-IMPLEMENTATION-PLAN](docs/15-IMPLEMENTATION-PLAN.md) | Cronograma, gates, fases |
| [16-TEST-STRATEGY](docs/16-TEST-STRATEGY.md) | Pruebas, criterios y checklist |
| [17-REFERENCES](docs/17-REFERENCES.md) | Fuentes oficiales y verificaciones |
| [18-TRACEABILITY](docs/18-TRACEABILITY.md) | Requisitos, fase, prueba, dependencias |
| [19-IMAGE-OPTIMIZATION-LIBRARY](docs/19-IMAGE-OPTIMIZATION-LIBRARY.md) | Compresión, calidad, biblioteca privada/compartida y onboarding |

## Fases
- [P00](phases/P00-DISCOVERY.md) Decisiones y preparación.
- [P01](phases/P01-FOUNDATION.md) Infraestructura y backend base.
- [P02](phases/P02-IDENTITY.md) Identidad, RLS y multitenancy.
- [P03](phases/P03-CATALOG.md) Productos, atributos, importación, optimización y biblioteca de imágenes.
- [P04](phases/P04-PUBLIC.md) Catálogo público, QR y WhatsApp.
- [P05](phases/P05-SAAS.md) Superadministración, planes y analítica.
- [P06](phases/P06-SOCIAL.md) Promociones, Instagram y programación.
- [P07](phases/P07-COMMERCE.md) Pedidos, inventario opcional y pagos.
- [P08](phases/P08-DGII.md) Facturación electrónica.
- [P09](phases/P09-RELEASE.md) Pruebas de producción y lanzamiento comercial.
- [P10](phases/P10-SCALE.md) Escalamiento y evolución.

**MVP de catálogo:** P00–P05 (incluye optimización y biblioteca de imágenes), con verificación de lanzamiento proporcional a ese alcance de P09. P06–P08 amplían el producto sin bloquear un catálogo básico; cada módulo requiere su propio control de salida. El MVP no es una solución fiscal certificada.
