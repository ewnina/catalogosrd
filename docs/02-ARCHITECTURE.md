# 02 — Arquitectura del sistema

## Diagrama lógico
```mermaid
flowchart TD
 Visitor[Clientes y usuarios] --> Edge[Cloudflare DNS/CDN/WAF]
 Edge --> Web[Next.js 16 - público + admin + BFF]
 Web -->|Red privada| API[Rust Axum API]
 API --> PG[(PostgreSQL)]
 API --> RC[(Redis privado)]
 API --> R2[(R2 medios)]
 API --> Outbox[Outbox en PostgreSQL]
 Worker[Rust Worker] --> Outbox
 Worker --> PG
 Worker --> RC
 Worker --> R2
 Worker --> Meta[Meta API]
 Worker --> Pay[Pasarelas]
 Worker --> Fiscal[PSFE autorizado]
 Fiscal --> DGII[DGII]
 Meta -->|Webhook| Edge
 Pay -->|Callback/webhook| Edge
 Fiscal -->|Webhook si soportado| Edge
```

## Componentes
| Componente | Función / límites |
|---|---|
| web | Next.js App Router, render SSR/ISR controlado, BFF same-origin, cookies y proxy allowlist. Server Components llaman API interna directamente; no reglas de negocio |
| api | Rust Axum/Tokio, HTTP REST JSON, middleware de seguridad/auth, context tenant, servicios de dominio, repositorios SQLx, integración síncrona sólo de baja latencia |
| worker | Binario Rust mismo workspace, jobs durables/outbox; adopta identidad y scope explícitos, sin bypass RLS de datos comerciales |
| migrator | Binario/CLI separado con rol de migración; singleton antes de despliegue y lock; no credenciales DDL en API/worker |
| postgres | Fuente de verdad, RLS, constraints, transacciones, auditoría y receipts |
| redis | Caché, rate limits, señales de jobs, sesiones cacheadas; no única copia crítica |
| R2 | Buckets separados por sensibilidad, prefijos y acceso; medios públicos aprobados, privados y fiscal |
| external adapters | Meta, pagos, PSFE, correo, KMS desde servicios de aplicación. Circuit breaker, reintentos y timeouts |
| edge | DNS, HTTPS, WAF y CDN; no confiar en encabezados de identidad de clientes |

## Red/rutas y confianza
- Dirección pública única para web y URLs de callback. API, Redis, PostgreSQL y worker sin endpoint público. Next.js escucha en PORT; Rust en interfaz que alcance red privada (validar IPv4/IPv6 Railway).
- /api/v1/* vía proxy explícito y rutas allowlist; Next elimina X-User-ID, X-Tenant-ID, X-Role de terceros; Rust valida sesión/host/tenant y origen. Reenvía Cookie y Set-Cookie según contrato; no cachea responses autenticadas. Limita body y métodos; webhooks pasan bytes exactos, cabeceras necesarias y query original, sin parseo/reserialización antes de verificar.
- Rechazar hosts no registrados y SSRF; BFF sólo destino API fijo, nunca URL arbitraria; cookies host-only, rutas OAuth callbacks exactas; no secretos NEXT_PUBLIC.
- Proveedor externo tiene endpoint fijo de webhook público vía BFF y firma verificada por Rust. Redirección del cliente no prueba pago. CSP/CSRF, ver docs/04 y docs/05.
- Separar staging/prod por entorno Railway, credenciales, R2, callbacks y cuentas sandbox. Un DNS interno por servicio; no conectar DB desde build.

## Proyecto objetivo (propuesto)
```text
catalog-platform/
  CLAUDE.md
  README.md
  docs/                    # este paquete
  phases/
  apps/
    web/                   # package.json, package-lock, src/app, src/features, lib/api
    backend/
      Cargo.toml           # workspace
      Cargo.lock
      crates/
        domain/            # tipos, reglas puras y traits
        application/       # casos de uso, puertos, contextos, DTO
        infrastructure/    # repos SQLx, Redis, R2, adapters, crypto
        api/               # Axum, main, middleware, endpoints/OpenAPI
        worker/            # polling, handlers, main
        migrator/          # CLI migration
      migrations/
      tests/
      .sqlx/               # metadata si usa query! offline
  packages/api-client/      # generado de OpenAPI; no editar a mano
  infrastructure/
    docker/
    railway/
  scripts/
  .github/workflows/
  docker-compose.yml
  .env.example
```
Dentro de domain/application/infrastructure, crear submódulos por negocio: identity, tenancy, catalog, media, subscriptions, analytics, social, commerce, payments, fiscal, audit. No replicar entidades en múltiples crates. Dependencias domain <- application <- infrastructure; API/worker componen dependencias vía traits. Evitar ciclos y abstracciones sin uso. OpenAPI exportada desde API (Utoipa o equivalente validado), generar TS y revisar diff.
- Rust crates candidatos: axum, tokio, tower, tower-http, sqlx, redis, serde, tracing, thiserror, uuid, rust_decimal, reqwest, argon2, image, aws-sdk-s3, utoipa. Seleccionar versiones estables compatibles y features mínimas. Rust edition 2024 si validada por todos; pin toolchain y lockfile. Next.js 16 con Node LTS soportado; fijar package-lock y Node version.
- Local: Docker Compose PostgreSQL/Redis y almacenamiento S3 compatible sólo para dev (o R2 sandbox), correo de prueba. API y worker pueden ejecutarse con cargo, web npm run dev. No necesita Docker para escribir código, sí recomendado para reproducibilidad.
- IDs UUID aleatorios; timestamps UTC; números monetarios DECIMAL, TS string decimal en contratos. Operación una moneda. Pagos proveedor convierte a entero minor unit en adaptador según contrato.

## Consistencia, errores y evolución
Transacción para cambios de dominio y outbox; side-effects externos después de commit. Consumer at-least-once, idempotencia, reconciliación. Cache invalidada después del commit y con TTL. Proveedores no incluidos en transacción SQL. Operaciones sensibles separan state machines.
Escalar lecturas vía CDN/cache y réplicas sólo cuando la medición lo justifique. API stateless salvo sesiones persistentes; worker independiente; no microservicios ni Kafka en MVP. No HA asumida; gate prod requiere RPO/RTO verificados y decidir HA de dependencias críticas.
