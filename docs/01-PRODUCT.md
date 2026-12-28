# 01 — Requisitos de producto y alcance

## Objetivo y actores
- Dueño/administrador del negocio: configura su marca, usuarios, catálogo, canales y métodos comerciales.
- Editor: administra contenido/productos/catálogos, sin acceso a credenciales, pagos o fiscal por defecto.
- Operador comercial: gestiona pedidos, disponibilidad, cobros manuales y soporte.
- Operador fiscal: configura facturación y maneja e-CF autorizado, sin permisos de plataforma.
- Superadmin SaaS: gestión de cuentas, planes, métricas agregadas, bloqueos y soporte auditado.
- Comprador/visitante: consulta catálogos sin cuenta, compara y contacta, luego puede comprar como invitado.
- Worker: identidad técnica de servicio con scope mínimo.

## Requisitos trazables
| ID | Requisito | Fase |
|---|---|---|
| FR-01 | Signup, verificación, recuperación, MFA sensible, sesión revocable | P02 |
| FR-02 | Crear negocio, slug único, perfil y marca, sucursales, miembros/roles, tenant selector | P02 |
| FR-03 | CRUD categorías jerárquicas, marcas, unidades, productos, variantes, atributos tipados, precios/moneda, visibilidad y estado stock informativo | P03 |
| FR-04 | Imágenes ordenadas, alt text, carga, restricciones, optimización, Excel dry-run/confirmación | P03 |
| FR-05 | N catálogos por negocio, producto reutilizable, selección/sort, vigencia, borrador, publicar versión, despublicar | P03–P04 |
| FR-06 | Catálogo público responsive, buscador, filtros, detalle, compartir, QR, WhatsApp con mensaje/solicitud | P04 |
| FR-07 | Superadmin, planes, límites/feature flags, estado suscripción, estadísticas de visitas | P05 |
| FR-08 | Crear/descargar pieza promocional, plantilla, selección de productos, Instagram OAuth/autorización, publicación inmediata y programada, historial | P06 |
| FR-09 | Carrito/solicitud, pedido invitado, estados, cotización, delivery/recogida opcional, disponibilidad y reserva transaccional si stock controlado | P07 |
| FR-10 | Transferencia, contra entrega, enlace por pedido, checkout alojado; integración AZUL/CardNET aprobada; pagos/reembolsos, conciliación | P07 |
| FR-11 | Perfil fiscal por RNC, e-CF mediante PSFE, E31/E32/E34 según certificación, RFCE, estado, XML/RI, notas, auditoría | P08 |
| FR-12 | Cobro suscripción SaaS separado; planes manuales inicialmente, renovación y facturación cuando legalmente habilitadas | P05/P08 |
| FR-13 | Soporte, auditoría, incidentes, backups, métricas, privacidad, accesibilidad | P01–P09 |
| FR-14 | Multi-sucursal avanzada, dominios, otros canales, suscripciones automáticas/expansión | P10 |
| FR-15 | Original privado preservado, optimización adaptativa con calidad medible, biblioteca privada y compartida autorizada, búsqueda/selección por GTIN y metadatos, sugerencias Excel confirmadas y retiro de licencias | P03–P05 |

## MVP comercial (P00–P05)
Catálogo digital multiempresa, slug público, branding, categorías, SKU, atributos de múltiples industrias, varias imágenes optimizadas, biblioteca de imágenes privada y compartida con selección para onboarding, importación Excel, productos en varios catálogos, publicación versionada, QR y WhatsApp, límites de plan y superadmin. No requiere cuentas comprador, pago online ni DGII automática. Descarga de promociones puede entregarse antes de conexión social. Gate de lanzamiento P09 adaptado al alcance. Tiendas son responsables de facturación por medio autorizado mientras e-CF integrado esté deshabilitado.

## Expansión comercial
- P06: contenido y publicación Meta solo para cuentas profesionales, aprobación externa.
- P07: pedidos e inventario opcional, pagos descentralizados. No custodiar fondos, no carrito entre negocios.
- P08: facturación fiscal del comercio y SaaS con entidad y referencias separadas. Feature flag por RNC habilitado.
- P10: marketplace cross-store, split payments, POS ERP, multi-moneda y domains no son parte de MVP; requieren ADR.

## Flujos completos
1. Registro -> verificar email -> crear negocio -> aceptar condiciones -> seleccionar perfil -> cargar logo/products -> crear catálogo -> preview -> publicar -> compartir URL/QR -> ver consultas.
2. Visitante -> catálogo publicado -> búsqueda -> detalle -> agregar selección -> generar WhatsApp con mensaje no sensible o, si checkout activo, pedido formal -> seguimiento por token corto/identidad verificable.
3. Editor -> plantilla -> datos de snapshot -> vista previa -> aprobar post -> programar/enviar -> estado confirmado por proveedor -> ID remoto; error retry o acción manual.
4. Comercio -> activar pasarela -> afiliación/certificación -> sandbox -> aprobar test -> habilitar -> orden y checkout -> proveedor confirma -> pago validado -> despachar -> conciliar.
5. Operador fiscal -> habilitación PSFE y contribuyente -> perfil fiscal y reglas -> operación emitible -> documento -> envío -> resultado -> RI/QR/XML -> notas relacionadas.

## No funcionales: objetivos iniciales, no benchmarks medidos
- p95 API lectura cacheada <250 ms y escritura CRUD <500 ms desde misma región bajo carga de prueba; integraciones y red externa fuera de métrica.
- Carga piloto: dataset 50 tenants × 1.000 productos, 10 catálogos/tenant, 100 RPS públicos durante 15 min y 10 RPS admin, 1% errores máximo para tráfico válido; ajustar tras medición en staging.
- UX móvil first; WCAG 2.2 AA como objetivo; imágenes lazy, evitar datos privados y reducir JS.
- Disponibilidad objetivo inicial 99.5% mensual (no SLA contractual); RPO/RTO propuestos 24 h/4 h catálogo, pagos/fiscal requieren objetivo más estricto y respaldo continuo/recuperación verificada antes de habilitar.
- Seguridad: ausencia de bypass tenant; monitoreo continuo, backups comprobados, fail closed en autenticación, no prometer cero riesgo.
- Internacionalización: es-DO, USD como posible moneda futura; en MVP precio/orden una moneda por operación, DOP por defecto, zona horaria del negocio.
- Retención configurable con política aprobada, no borrar documentación fiscal por baja del negocio.

- Calidad de imágenes y rendimiento: criterios iniciales y corpus de pruebas en [19](19-IMAGE-OPTIMIZATION-LIBRARY.md); activos originales conservados y reducción medida sin promesas universales.
