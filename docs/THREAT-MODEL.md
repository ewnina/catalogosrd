# Threat model (P00-06)

Estado: **borrador v0.1** (2026-12-28), elaborado sobre la especificación; no hay código que auditar. Extiende `docs/04-SECURITY-TENANCY.md`. Se revisa en P02, P03, P06–P08 y P09 (`docs/04`, sección Gate). No declara cumplimiento PCI ni DGII (requieren confirmación con proveedor/asesor).

## 1. Activos
| Activo | Sensibilidad | Dónde |
|---|---|---|
| Aislamiento entre tenants | Crítico | PG (RLS, FKs), API, caché, R2 |
| Credenciales y sesiones de usuarios | Crítico | PG, Redis (caché) |
| Secretos de integración (tokens Meta, claves pasarela/PSFE) | Crítico | PG cifrado/KMS |
| Datos fiscales y de pagos | Crítico | PG, R2 privado |
| Originales de imagen privados, evidencia de licencias | Alto | R2 privado |
| Catálogo en borrador, costos, datos de admin | Alto | PG |
| Integridad de la publicación (qué ve el público) | Alto | Snapshots, puntero, caché/CDN |
| Disponibilidad del catálogo público | Medio-alto | Edge, web, API |
| PII de usuarios/visitantes | Alto | PG |

## 2. Actores de amenaza
Visitante anónimo malicioso · usuario autenticado de un tenant hostil (A atacando B) · editor con rol limitado escalando · ex-miembro con sesión viva · curador/superadmin/soporte abusando acceso · tercero con webhook falsificado · dependencia/supply chain comprometida · bot/scraper · error operativo propio.
Fuera de alcance de v0.1: atacante con acceso al host de Railway/Cloudflare/KMS (se cubre con operación y proveedores).

## 3. Diagrama de flujo de datos y fronteras

```mermaid
flowchart LR
  subgraph Internet[Zona no confiable]
    U[Navegador]:::u
    EXT[Meta / Pasarelas / PSFE]:::u
  end
  subgraph Edge[Frontera 1: Cloudflare WAF/CDN]
    CDN[CDN + WAF]
  end
  subgraph App[Frontera 2: red privada]
    WEB[Next.js BFF]
    API[API Rust]
    WRK[Worker]
  end
  subgraph Data[Frontera 3: datos]
    PG[(PostgreSQL + RLS)]
    RD[(Redis)]
    R2[(R2 público / privado)]
    KMS[KMS]
  end
  U --> CDN --> WEB --> API
  EXT -->|webhook firmado| CDN
  API --> PG
  API --> RD
  API --> R2
  WRK --> PG
  WRK --> R2
  WRK --> EXT
  API --> KMS
  classDef u fill:#fdd,stroke:#a00
```
F1: internet→edge (anónimo). F2: BFF→API (la API no confía en encabezados de identidad del BFF más allá de la sesión validada). F3: API/worker→datos (rol de runtime sin bypass; contexto de tenant por transacción).

## 4. Amenazas por frontera (STRIDE) y controles

Estado de control: "Especificado" = descrito en docs, sin implementación. Todo está **no implementado ni probado** a la fecha. *Nuevo* = no figuraba explícitamente en `docs/04` y se propone añadirlo.

| ID | Frontera | Amenaza | S/T/R/I/D/E | Control especificado | Fase | AT |
|---|---|---|---|---|---|---|
| T01 | F2/F3 | IDOR: usar UUID de otro tenant | I,E | Scope por sesión, RLS FORCE, FKs compuestas, 404 sin metadatos | P02 | 04, 05 |
| T02 | F3 | Reutilización de conexión con contexto de tenant previo | I,E | `set_config(...,true)` por transacción, pool reuse A→B→sin contexto falla cerrado | P02 | 05 |
| T03 | F2 | BFF acepta `X-Tenant-ID`/`X-User-ID` de cliente | S,E | Eliminar encabezados de identidad; Rust valida sesión | P01/P02 | 04 |
| T04 | F1 | Credential stuffing / fuerza bruta | S | Argon2id, rate por IP/cuenta, respuestas genéricas, MFA, fail closed | P02 | 03 |
| T05 | F1 | Fijación/robo de sesión, CSRF | S,T | Cookies HttpOnly/Secure/SameSite, token CSRF, Origin allowlist, rotación | P02 | 06 |
| T06 | F1/F2 | Escalada de rol, último owner | E | RBAC en servidor, lock del último owner, step-up | P02 | 06 |
| T07 | F1 | Ex-miembro o tenant suspendido con sesión viva | E | Revocación al cambiar membresía/suspender, sin esperar TTL | P02/P05 | 03, 13 |
| T08 | F1 | Draft o dato de otro tenant visible en público | I | Proyección inmutable, puntero activo, sin consultas sobre filas vivas | P04 | 10 |
| T09 | F1 | Publicación revocada sigue visible por caché/CDN | I | Verificar puntero en PG; purga con reintento; TTL acotado | P04 | 10, 12, 36 |
| T10 | F3 | Redis caído → bypass de auth o rate | S,E | Auth falla cerrado; catálogo con fallback acotado y rate en edge | P01/P04 | 12 |
| T11 | F1 | XSS por contenido de producto/negocio | T,I | Escapado, sanitizar rich text, CSP | P03/P04 | 29 |
| T12 | F1 | Subida maliciosa (bomba de descompresión, SVG activo, polyglot, EXIF/GPS) | D,I | Magic bytes, límites de píxeles/bytes/tiempo, reencode, quitar EXIF, cuarentena | P03 | 09, 32 |
| T13 | F1 | Excel hostil (fórmulas, zip bomb, hojas enormes) | D,T | Límites, rechazo de fórmulas/externos, sin SQL desde Excel | P03 | 08 |
| T14 | F1 | **Inyección de fórmulas en exportaciones** (celdas que empiezan con `=`, `+`, `-`, `@` al exportar datos del tenant) | T | *Nuevo*: neutralizar al exportar CSV/XLSX (P05-04) | P05 | añadir a AT-08/13 |
| T15 | F3 | Fuga de biblioteca privada por hash/dedup entre tenants | I | Dedup solo dentro del ámbito; G aislada de T; no exponer existencia ajena | P03 | 33 |
| T16 | F3 | Derecho de imagen retirado pero aún resoluble | I | Validar permiso vigente en PG por resolución; purga con reintento | P04 | 36 |
| T17 | F1 | Curador/superadmin abusa de acceso | E,R | MFA, auditoría append-only, grants de soporte temporales; sin bypass tenant-wide | P02/P05 | 30, 33 |
| T18 | F1 | SSRF vía imagen por URL o adapters | I | Sin URL arbitraria; allowlist exacta, bloquear red privada/metadata | P03/P06 | 09 |
| T19 | F1 | Open redirect / callbacks OAuth no allowlisted | S | Rutas exactas allowlist, `state` ligado a sesión y de un solo uso | P06 | 16 |
| T20 | F1 | Webhook falsificado o repetido (Meta, pago, PSFE) | S,T | Firma/timestamp sobre cuerpo original, dedup, correlación de cuenta/monto/moneda | P06–P08 | 16, 20 |
| T21 | F3 | Pago o e-CF duplicado por reintento/restauración | T | Idempotencia durable, locks, reconciliación; no repetir efectos tras restore | P07/P08 | 20, 21, 23, 27 |
| T22 | F3 | Fuga de secretos en logs, trazas, Redis o R2 | I | Redacción, KMS/AEAD, `NEXT_PUBLIC` sin secretos, escaneo de secretos en CI | P01+ | 02, 30 |
| T23 | F1 | **Enumeración de slugs/emails** (registro, recuperación, slug ocupado) | I | Respuestas genéricas en auth; el slug ocupado revela solo lo mínimo; rate | P02 | 03, 04 |
| T24 | F1 | **Manipulación del enlace WhatsApp** (inyección en mensaje, número alterado) | T,S | Número E.164 validado en servidor; mensaje codificado; sin PII | P04 | 11 |
| T25 | F1 | **Inflado de analytics y spam de consultas** | T,D | Dedup durable, rate público, sin PII cruda | P05 | 14 |
| T26 | F1 | DoS (edge, importaciones, imágenes, jobs) | D | Límites por IP/tenant, timeouts, cuotas de cola, pool acotado | P01/P09 | 26 |
| T27 | F3 | Pérdida o corrupción de datos | D | Backups cifrados, restore drill, RPO/RTO medidos | P09 | 27 |
| T28 | — | Cadena de suministro | T | Lockfiles, `cargo audit/deny`, `npm audit`, SBOM, escaneo de contenedor | P01/P09 | 02 |
| T29 | F2 | Token de verificación/reset filtrado (referrer, logs, correo reenviado) | S | Hash del token en BD, un solo uso, expiración corta, sin token en logs | P02 | 03 |
| T30 | F1 | **Condición de carrera en cuotas de plan** (dos creaciones concurrentes superan el límite) | T | Contador atómico en PG | P05 | 13 |

## 5. Brechas de especificación detectadas
Elementos marcados *Nuevo* arriba: T14 (inyección de fórmulas al exportar), T23, T24, T25 y T30 existen parcialmente en los AT pero no como amenazas explícitas en `docs/04`. Propuesta: añadirlas a `docs/04` y a `docs/16` cuando producto apruebe este documento; no se modifican esos archivos sin tu autorización.

## 6. Riesgos residuales y supuestos
- Sin código, todo control es hipótesis. Ninguna fila es VERIFIED.
- Rate limits y TTL son valores iniciales a calibrar (docs/04).
- Seguridad de Railway, Cloudflare, KMS y proveedores depende de sus controles y contratos.
- Pentest independiente antes de producción es obligatorio (docs/16); no puede sustituirse por este documento.

## 7. Revisión
| Campo | Valor |
|---|---|
| Autor | Asistente (borrador) |
| Revisado por | UNKNOWN |
| Fecha de revisión | UNKNOWN |
| Próxima revisión | Fin de P02 (aislamiento y auth) |
