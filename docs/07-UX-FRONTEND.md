# 07 — UX/UI, frontend y navegación

## Áreas y rutas Next.js
| Área | Rutas propuestas / vistas |
|---|---|
| Marketing | /, /planes, /ayuda, /privacidad, /terminos |
| Auth | /login, /register, /verify, /forgot, /reset, /mfa |
| Selector | /app, pantalla elegir/crear negocio |
| Tenant | /app/[tenant]/dashboard, /settings/profile, /settings/stores, /settings/members, /settings/roles, /settings/subscription |
| Productos | /app/[tenant]/products, /new, /[product]/edit, /categories, /brands, /attributes, /imports, /media (Mi biblioteca / Compartida) |
| Catálogos | /app/[tenant]/catalogs, /[catalog]/edit, preview autenticado, publish history |
| Social | /app/[tenant]/social/accounts, /posts, /templates, /calendar |
| Comercio | /app/[tenant]/orders, /orders/[id], /payments, /reconciliation, /inventory, /delivery |
| Fiscal | /app/[tenant]/fiscal/setup, /documents, /documents/[id], /sequences, /taxes |
| Superadmin | /platform/tenants, /plans, /metrics, /audit, /support, /image-library |
| Público | /t/[tenantSlug], /t/[tenantSlug]/[catalogSlug], /t/[tenantSlug]/[catalogSlug]/p/[slug], /t/[tenantSlug]/order/[token] |

Reservar paths incompatibles (p, order, api, app, admin, platform), slug case-normalized. Middleware Next sólo navegación UX; backend siempre autoridad. Renderizar páginas públicas SSR desde API interna; caching por versión de publicación, query canónica, no cache en sesión/preview/orden. Puede iniciar sin JS para consulta básica; metadata, canonical, sitemap published-only, robots noindex para admin/draft. No publicar datos privado a HTML/JSON.

## Diseño
Sistema limpio, modular, accesible, mobile first. Tema por negocio permite logo, colores primario/acento, estilo tipográfico de lista controlada; no CSS/JS arbitrario. Componentes consistentes, español de RD, moneda DOP, formatos regionales. Sidebar admin, breadcrumb y tenant switch visible; evitamos duplicación de encabezados. Contraste AA, foco visible, navegación teclado, labels, alt text, estados anunciados y error recovery.

### Pantallas principales
- Onboarding: pasos negocio, marca, contacto, primer catálogo; progreso real; skip features opcionales; CTA vista previa.
- Dashboard: publicaciones activas, productos, consultas, límite plan y estado integraciones; filtros fechas; no números decorativos.
- Grid productos: selección, acciones CRUD, filtros por columna texto/enum/rango, categoría, búsqueda, sort, paginación server-side, columnas ocultables persistidas por usuario+tenant (localStorage preferencias sin datos sensibles o API); exportar filtro autorizado. Bulk actions con confirmación, no afectar otras tiendas.
- Producto: ficha, precios, categorías, atributos configurables, variantes y media drag reorder accesible; validación inline y guardado con revision. Precios/stock mostrados por variante; ocultar precio opcional.
- Importación: descargar plantilla, subir, mapping, dry-run, tabla errores por fila, confirmar válidas según política, reporte. Mostrar id del job, progreso, retry controlado.
- Editor catálogo: selección de productos, ordenar, tema, filtros visibles, preview desktop/mobile, confirmar publish y version history; estado publish en progreso. Unpublish refleja retiro, no prometer instantáneo CDN si purge falló.
- Público: portada, logo y contacto, categoría/filtros, búsqueda, cards imagen + precio si visible, variante, detalle y compartir, CTA WhatsApp o checkout habilitado; URLs canónicas. Empty states, no resultados, offline graceful y expirados.
- Promociones: account account-state, template, items, caption, vista previa exporta JPEG, aprobación/revisión, schedule timezone y calendario, estado remoto/errores. Botón publicar sólo cuenta autorizada + flag.
- Pagos: métodos on/off, estado sandbox/production, masked merchant details, step-up, verify y retry; página de orden muestra estado verificado. No campo PAN/CVV ni iframe propio.
- Fiscal: wizard RNC y PSFE, estado certificación, tipo e-CF, document list, estados aceptado condicional/rechazado, descarga privada, reconsulta, nota; no botón emitir real en sandbox. Mostrar entorno prominentemente.
- Superadmin: lista de negocios y estado, planes versionados, uso y alertas, soporte expirable auditado. No acceso a contenido de tiendas sin grant.

- Biblioteca de imágenes: grid con miniaturas, pestañas Mi biblioteca / Compartida, filtros código de barras/GTIN, nombre, marca, categoría, presentación y tags; fuente y estado visible, selección confirmada por producto/variante, carga privada alternativa, progreso/errores/reintento, alt text local. Onboarding y Excel presentan sugerencias en preview (sin asociar automáticamente), no alterar precios/stock; si no hay imagen, placeholder. Curador tiene flujo metadata/derechos/preview/approve/withdraw y auditoría. Retiro muestra aviso/reemplazo al editor. Responsive srcset/sizes, dimensiones, lazy-loading y detalle sin original; ver docs/19.

## Frontend implementation
- TypeScript strict; reusable features, generated API client, React Hook Form/Zod para UX (server Rust validate again); TanStack Query opcional para tablas; URL filters/share.
- Error boundary y loading skeleton; abort request stale; evitar duplicadas mutations; idempotency-key durable por operación; nunca optimistic para pagos/fiscal/publish irreversible.
- Helmet/metadata CSP por Next; content sanitize y external links safe; carga por signed PUT, progreso, finalize, no SVG activo.
- Accessibility tests, Playwright Chrome/mobile, axe; navegación sin mouse y contraste con tema custom. Evaluar imágenes optimizadas R2/CDN, width/height. Responsive 360/768/1440 px.
- Traducciones centralizadas, messages error_code→es; backend no expone stack ni raw provider error. Moneda string decimal (usar librería decimal si cálculo de presentación; no calcular final en React).
