# Instrucciones para Claude Code y agentes de desarrollo

## Antes de escribir código
Lee README.md, docs/00-DECISIONS.md, docs/02-ARCHITECTURE.md, docs/04-SECURITY-TENANCY.md, docs/15-IMPLEMENTATION-PLAN.md y la fase activa en phases/. Revisa los archivos de la fase y el contrato API/datos afectados. Si existe código, inspecciónalo antes de modificarlo. No supongas que las fases anteriores están completas: exige evidencia.

## Reglas obligatorias
1. Backend Rust estable, Axum, Tokio, SQLx, PostgreSQL, Redis. Next.js 16/TypeScript. Versiones compatibles y lockfiles fijados en P01; no inventes versiones o APIs. Usa Cargo workspace y OpenAPI.
2. Toda regla de negocio y autorización reside en Rust. El BFF de Next.js no es un segundo backend de dominio. No agregar Prisma ni acceso directo a la DB desde Next.
3. Toda consulta de datos de negocio tiene contexto de tenant validado por el servidor, RLS y FKs compuestas. Nunca confiar en tenantId, precio, rol, membresía o estados enviados por cliente. Toda ruta protegida comprueba permiso y pertenencia. SQLx sin concatenación de SQL no confiable.
4. Separar credenciales de runtime, migraciones, bootstrap, operadores y workers; no usar superusuario ni BYPASSRLS para API. Transaction-local tenant context, mismo pool/transaction; no SET de sesión. El superadministrador no es un bypass genérico.
5. Redis privado y autenticado. Namespaces por tenant; caché descartable; PostgreSQL fuente de verdad y outbox durable. Idempotencia y deduplicación. No depender de Redis para numeración fiscal, dinero, stock o jobs críticos.
6. No hardcodear credenciales, tokens, PAN/CVV, certificados ni PII en código, pruebas, logs, tickets o commits. .env.example solo placeholders. Secretos por ambiente; cifrado autenticado/envelope keys con proveedor KMS aprobado. No introducir secretos NEXT_PUBLIC.
7. Pagos: checkout alojado; cada comercio recibe sus fondos; facturación SaaS separada; no cobrar dinero real en pruebas. Validar respuesta según contrato oficial, monto, moneda, comerciante, referencia y estado; webhooks idempotentes. No almacenar datos de tarjeta.
8. DGII: no generar e-NCF reales fuera del ambiente autorizado; no inventar XML, tasas, reglas ni endpoints. No custodiar certificados de tenant en este SaaS mientras no exista modelo legal aprobado; usar proveedor autorizado. Validar sus contratos y XSD.
9. Meta/publicaciones: OAuth autorizado por negocio, cuenta profesional, tokens cifrados y consentimiento; publicar solo contenido preparado/consentido. Sin scraping ni automatización de login. Sin publicar en cuentas reales fuera de gate y autorización explícita.
10. Escribir pruebas de seguridad negativas antes de marcar una fase lista. Usar fixtures ficticios. Tests de integración con PostgreSQL y Redis reales desechables; mocks/sandboxes de terceros.
11. No avanzar de fase sin informar entregables y evidencia de gate. No afirmar que pruebas no ejecutadas pasaron. No hacer deploy productivo, cambios de cobro o DNS sin autorización; nunca borrar datos reales.
12. Si la especificación contradice docs de proveedor o requisitos legales confirmados, parar en ese punto, documentar y solicitar decisión; no improvisar.

13. Imágenes (MVP): seguir docs/19-IMAGE-OPTIMIZATION-LIBRARY.md. Original inmutable privado; derivados adaptativos versionados (lossless para gráficos apropiados, perceptual con métricas y revisión para fotos); no prometer identidad matemática de los lossy. Limitar recursos de decodificación/encoding y probar píxeles/alfa/calidad, preservar originales.
14. Biblioteca privada por tenant y compartida curada por plataforma. Nunca compartir uploads privados automáticamente; derechos de reutilización y canal comprobados, referencias tenant-owned, revocación global y RLS. GTIN/nombre sólo sugieren correspondencias; selección/importación explícita y dry-run sin escritura. No scraping ni copias sin licencia.

## Flujo por tarea
- Leer requisitos identificados; crear plan pequeño y revisar migraciones necesarias.
- Añadir tests, implementar una vertical funcional y actualizar OpenAPI, README, .env.example y ADR.
- Ejecutar formato, lint, tests unitarios/integración, build y pruebas de autorización.
- Documentar en docs/IMPLEMENTATION-STATUS.md (crear en P00): fase, fecha, versiones, comandos y resultado real, riesgos, decisiones, links a PR, tareas pendientes.
- Commit/PR descriptivo, no incluir archivos .env, dumps, datos, builds ni certificados.
- Si un gate depende de acceso externo, dejar mock/deshabilitado y reflejar el bloqueo sin fingir estado listo.

## Comandos objetivo (definir scripts reales en P01)
Rust: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo audit; cargo deny check.
Frontend: npm ci; npm run lint; npm run typecheck; npm test; npm run build; npm run test:e2e.
DB: migraciones SQLx con runner dedicado; preparar metadata de queries si se utilizan macros offline; validar migraciones desde DB vacía y upgrade.
Docker: docker compose up -d postgres redis; usar servicios test desechables, nunca base productiva.
GitHub Actions ejecuta estas comprobaciones; staging y producción requieren credenciales separadas.
Los scripts y rutas son contratos esperados, no resultados ejecutados en este paquete.

## Definition of Done
Requisito cubierto, aceptación comprobada, autorización y aislamiento comprobados, logs sin secretos, migración reversible operacionalmente o plan forward-fix, accesibilidad/UX revisadas, documentación y contratos actualizados, rollback/contingencia definida, ninguna vulnerabilidad crítica/alta sin tratamiento aprobado. Gate regulatorio documentado. Ver docs/16-TEST-STRATEGY.md.
