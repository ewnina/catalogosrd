# 13 — Suscripción SaaS, límites y métricas

## Planes propuestos (no precios pactados)
| Plan inicial | Catálogos | Productos | Usuarios | Social / commerce / fiscal |
|---|---:|---:|---:|---|
| Free | 1 | 50 | 1 | catálogo, QR y WhatsApp |
| Business | 5 | 1.000 | 3 | habilitables por flag y contratos |
| Pro | 20 | 5.000 | 10 | habilitables, reportes avanzados |
Precio y cuota almacenamiento/documentos a validar en P00/P05; no incluir facturas fiscales ilimitadas sin contrato PSFE. Proveedor fiscal/per RNC paga tienda o bolsa SaaS según acuerdo; evitar costo fijo por tenant inactivo. Límites de fotos, bytes, catálogos publicados, variantes, importaciones, publicaciones/mes y asientos activos versionados. 
Plan version immutable; plan entitlement + tenant overrides aprobados, fecha expiración y audit. El backend valida en cada acción de creación/publicación/integración (no sólo UI), usa contador durable y transacción/lock para evitar carrera. Redis acelera read; no autoridad final. Downgrade propone bloquear nuevas altas y permitir exportación/lectura y despublicación; política explícita para contenido existente, nunca eliminar productos/comprobantes automáticamente. Feature flag por entorno/tenant/capability no concede permiso de usuario ni reemplaza cert.
Subscription states TRIALING/ACTIVE/PAST_DUE/PAUSED/CANCELED/EXPIRED, grace configurable y visible. Suspensión por plataforma afecta catálogo y nuevos pedidos, no destruye registros fiscales y permite export autorizado; operaciones en vuelo se concilian. P05 superadmin crea/cambia plan manualmente y registra pago admin con referencia; auto billing P10 sólo tras acuerdos. No cobrar tarjeta ni almacenar PAN; invoices del SaaS separate from orders de tiendas; si factura electrónica propia, usar emisor SaaS separado. 
Suscripción recurring futura: proveedor validado disponibilidad RD y contrato recurring, webhook idempotente, renovación, failed/retry, cancel, prorate sólo política aprobada, invoice y conciliación. No crear pago por cada refresh UI.

## Métricas
- Eventos de vistas catálogo/detalle, click WhatsApp, inquiries, publish, checkout starts/pedidos cuando habilitados. Recopilar mínimos, consentimiento/legal D09, sin emails/IP raw/identificadores de compradores en métricas. Dedup event_id por ventana. Evitar métricas de personas como conteo exacto si anónimo.
- Procesar event batches/outbox a daily_metrics por tenant/día zona local; incr atómico e idempotencia; Redis counters temporales sólo si reconciliable. Filtros date from/to, catalog, tipo. Totales del SaaS agregados, no exponer catálogo/pagos/compradores individuales. 
- Dashboard dueño: published count, view count, clicks, engagement aproximado, order/pago si activo, cuota y status integraciones.
- Dashboard superadmin: tenants activos, plan distribution, MRR interno sólo suscripciones reales/estado, churn, consumo, errores y queue age. No mezclar GMV con ingresos de SaaS. No usar ingresos proyectados como reales.
## Pruebas
Quota concurrente cross-tenant, plan expiry/downgrade, feature disabled, suspensión revoca rutas y jobs, idempotent billing/metrics, privacidad, agregados y filtro rol. Gate P05: negocio prueba upgrade/downgrade manual y export, estadísticas no fugan otro tenant.
