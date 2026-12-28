# Flujos de extremo a extremo y revisión UX (P00-06)

Estado: **borrador** (2026-12-28). Diagramas derivados de `docs/01` (flujos 1 y 2), `docs/02`, `docs/05`, `docs/08`. La revisión UX de abajo es una revisión de documento hecha por el asistente; **no sustituye** la validación con personas del negocio (ver `docs/PILOT-CRITERIA.md`).

## 1. Onboarding: del registro al catálogo publicado (R1)

```mermaid
flowchart TD
  A[Visita landing] --> B[Registro: email + contraseña]
  B --> C[Correo de verificación]
  C -->|token expirado o usado| C2[Reenviar, respuesta genérica]
  C --> D[Cuenta verificada]
  D --> E[Crear negocio: nombre, slug, perfil]
  E -->|slug ocupado| E2[Sugerir alternativas]
  E --> F[Aceptar términos y privacidad]
  F --> G[Branding: logo y colores]
  G --> H{¿Cómo cargar productos?}
  H -->|Manual| I[Formulario de producto]
  H -->|Excel| J[Plantilla, subida, mapeo, dry-run]
  H -->|Biblioteca| K[Buscar por GTIN/nombre, seleccionar imágenes]
  J --> J2[Vista previa sin escritura, errores por fila]
  J2 -->|confirmar| L
  K -->|confirmación explícita| L
  I --> L[Productos con imágenes optimizadas]
  L --> M[Crear catálogo y seleccionar productos]
  M --> N[Vista previa privada]
  N --> O[Publicar versión]
  O --> P[URL pública + QR + enlace WhatsApp]
  P --> Q[Ver consultas y visitas]
```

Puntos de control (el servidor decide, no el cliente): límite de plan en cada creación (FR-07), permiso por rol, derechos de la imagen elegida, tenant tomado de la sesión.

## 2. Publicar y despublicar

```mermaid
sequenceDiagram
  actor E as Editor
  participant W as Next.js (BFF)
  participant A as API Rust
  participant DB as PostgreSQL
  participant O as Outbox/Worker
  participant R as Redis/CDN
  E->>W: Publicar catálogo (revisión N)
  W->>A: POST publish (sesión, CSRF)
  A->>DB: Tx: validar permiso, plan, revisión; crear snapshot inmutable; mover puntero activo; escribir outbox
  DB-->>A: commit
  A-->>W: publicada (versión V)
  O->>R: invalidar claves tenant/versión; purgar CDN (reintento)
  Note over A,DB: Despublicar/suspender: quita el puntero en la misma Tx; la API pública verifica el puntero en PG, aunque la caché sea vieja
```

## 3. Visitante: consultar y contactar por WhatsApp

```mermaid
flowchart LR
  V[Visitante sin cuenta] --> S[Catálogo público por slug]
  S --> F[Buscar y filtrar]
  F --> D[Detalle y variante]
  D --> L[Agregar a selección]
  L --> M[Generar mensaje WhatsApp codificado]
  M --> W[wa.me con número E.164 del negocio]
  S -->|publicación revocada o suspendida| X[Página no encontrada / no disponible]
```
El mensaje contiene productos, cantidades y precio indicativo; no incluye datos del visitante ni se guarda salvo consentimiento (P04-05).

## Revisión UX de documento (hallazgos)

| # | Hallazgo | Riesgo | Propuesta | Dónde se resuelve |
|---|---|---|---|---|
| U1 | El flujo exige términos y perfil antes de ver valor | Abandono | Permitir crear negocio y ver un catálogo vacío guiado; mostrar progreso | P02-05 |
| U2 | Tres vías de carga de productos compiten | Confusión | Una pantalla con vía recomendada según perfil; Excel solo con plantilla descargable | P03-03/05 |
| U3 | Dry-run de Excel con muchos errores | Frustración | Errores por fila y columna, descargables, con ejemplo de corrección | P03-05 |
| U4 | Publicar es irreversible a ojos del usuario | Publicar por error | Vista previa obligatoria, confirmación y despublicar visible | P04-01/04 |
| U5 | Imagen retirada por derechos aparece como placeholder | Catálogo "roto" | Aviso al negocio afectado y acción para sustituir | P04-07 |
| U6 | Límite de plan alcanzado a mitad de importación | Datos a medias | Mostrar el límite en el dry-run, antes de confirmar | P05-02 |
| U7 | Verificación de correo requiere salir del flujo | Pérdida de contexto | Mensaje claro, reenvío, y volver al paso en que quedó | P02-05 |
| U8 | Móvil primero (docs/01) en una tienda con administración sobre todo desde celular | Formularios largos | Probar flujo completo en 360 px; tablas con vista de tarjetas | AT-29 |
| U9 | Estados de carga/error de imágenes (procesando, rechazada) | Incertidumbre | Estados visibles y accionables, sin esperar al worker en silencio | P03-04 |

Pendiente: revisión por una persona de producto/UX con prototipo; textos en es-DO; AT-29 en 360/768/1440.
