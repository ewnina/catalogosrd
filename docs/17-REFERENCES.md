# 17 — Referencias técnicas y regulatorias

Fecha de consulta del blueprint: 2026-12-28 (verificar vigencia antes de implementar y lanzar). Links no son aprobaciones ni contratos; versiones y permisos pueden cambiar. Referencias oficiales y, cuando se trata de mercado, sitio del proveedor. No incluir credenciales ni descargar datos reales sin autorización.

## Desarrollo y seguridad
- Rust: https://rust-lang.org/tools/install/
- Axum middleware: https://docs.rs/axum/latest/axum/middleware/
- SQLx: https://docs.rs/sqlx/latest/sqlx/
- Next.js API/BFF: https://nextjs.org/docs/app/guides/backend-for-frontend
- PostgreSQL políticas RLS: https://www.postgresql.org/docs/current/ddl-rowsecurity.html y https://www.postgresql.org/docs/current/sql-createpolicy.html
- OWASP Multi Tenant Security: https://cheatsheetseries.owasp.org/cheatsheets/Multi_Tenant_Security_Cheat_Sheet.html
- OWASP Cheat Sheet Series: https://cheatsheetseries.owasp.org/
- Redis security: https://redis.io/docs/latest/operate/oss_and_stack/management/security/
- Redis cache-aside: https://redis.io/docs/latest/develop/use-cases/cache-aside/
- Redis rate limiter: https://redis.io/docs/latest/develop/use-cases/rate-limiter/
- Redis persistence: https://redis.io/docs/latest/operate/oss_and_stack/management/persistence/
- PCI SSC redirect/outsourcing: https://www.pcisecuritystandards.org/faqs/1439/ y https://www.pcisecuritystandards.org/faqs/1438/ (alcance confirmar con adquirente/asesor; no garantía por usar redirect).

## Infraestructura
- Railway build/Railpack: https://docs.railway.com/builds/railpack
- Railway private network: https://docs.railway.com/networking/private-networking
- Railway Redis: https://docs.railway.com/databases/redis
- Railway pre-deploy: https://docs.railway.com/deployments/pre-deploy-command
- Railway precios: https://docs.railway.com/pricing
- Cloudflare R2 buckets: https://developers.cloudflare.com/r2/buckets/public-buckets/
- R2 signed URLs: https://developers.cloudflare.com/r2/api/s3/presigned-urls/
- R2 pricing: https://developers.cloudflare.com/r2/pricing/ (verificar cambios/fecha; no tarifa fija en esta especificación).

## Instagram / Meta
- Overview/access levels: https://developers.facebook.com/documentation/instagram-platform/overview
- Unified Login: https://developers.facebook.com/documentation/instagram-platform/instagram-api-with-unified-login
- Instagram Login: https://developers.facebook.com/documentation/instagram-platform/instagram-api-with-instagram-login
- Content Publishing: https://developers.facebook.com/documentation/instagram-platform/content-publishing
- App Review: https://developers.facebook.com/documentation/resp-plat-initiatives/individual-processes/app-review
Consultar tipo de cuenta, versión, permisos, host, límites, expiración token, formatos y reglas de platform.

## Pagos RD
- AZUL developer: https://dev.azul.com.do/Pages/developer/pages/lib/index.aspx
- AZUL página de pago: https://www.azul.com.do/Pages/es/paginaPago/pagina-pagos.aspx
- AZUL afiliación: https://www.azul.com.do/Pages/es/hazte-cliente.aspx
- AZUL link: https://www.azul.com.do/Pages/es/linkdepagos.aspx
- AZUL tarifario: https://www.azul.com.do/Pages/es/tarifarioAzul.aspx
- CardNET botón: https://www.cardnet.com.do/soluciones/online/boton-de-pago
- CardNET enlaces: https://www.cardnet.com.do/soluciones/online/enlace-de-pago
- PayPal RD: https://www.paypal.com/do/business/accept-payments/checkout
- Stripe disponibilidad países: https://stripe.com/global
Pedir contratos y certificación por comercio y confirmar si plataforma multiempresa puede reutilizar integración. Los planes/precios de mercado no son cotización.

## DGII / fiscal
- Facturación electrónica: https://dgii.gov.do/cicloContribuyente/facturacion/comprobantesFiscalesElectronicosE-CF/Paginas/default.aspx
- Tipos e-CF: https://dgii.gov.do/cicloContribuyente/facturacion/comprobantesFiscalesElectronicosE-CF/Paginas/TipoyEstructurae-CF.aspx
- Proveedores autorizados: https://dgii.gov.do/cicloContribuyente/facturacion/comprobantesFiscalesElectronicosE-CF/Paginas/Proveedores-servicios-FE-autorizados.aspx
- Reglamento 587-24 (Art. 22 y otros): https://dgii.gov.do/legislacion/decretos/Documents/2024/Decreto587-24.pdf
- Trámite proveedor FE (requisitos): https://dgii.gov.do/servicios/Documents/Facturacion/TRA-Facturacion-Proveedor-Servicios-FE.pdf
- Descripción técnica: https://dgii.gov.do/cicloContribuyente/facturacion/comprobantesFiscalesElectronicosE-CF/Documentacin%20sobre%20eCF/Informe%20y%20Descripci%C3%B3n%20T%C3%A9cnica/Descripcion%20Tecnica%20Servicios%20DGII.pdf
- Facturador gratuito: https://www.dgii.gov.do/cicloContribuyente/facturacion/comprobantesFiscalesElectronicosE-CF/Paginas/facturador-gratuito.aspx
- Aviso 30/11/2026 sobre nuevos plazos: https://www.dgii.gov.do/noticias/Paginas/Nuevos-plazos-Facturacion-Electronica-colmados-pymes-otros-sectores.aspx
- Alanube developer: https://developer.alanube.com/ (API candidata, no contratada).
- Alanube contacto/sandbox: https://www.alanube.com/rd/contacto/
- Factura Dominicana precios: https://www.facturadominicana.do/planes
Consultar Ley 32-23, Ley 126-02, Ley 172-13 y reglamentos/normas vigentes desde portal DGII/INDOTEL con asesor autorizado. No certificar por inferencia; usar schemas, manual, set pruebas y reportes de proveedor concretos, y verificar autorización y firma/custodia antes de live.

## Procesamiento de imágenes
- Google WebP, compresión: https://developers.google.com/speed/webp/docs/compression
- Google WebP, formatos y propiedades: https://developers.google.com/speed/webp/
- Rust image WebPEncoder (lossless): https://docs.rs/image/latest/image/codecs/webp/struct.WebPEncoder.html
Validar versión/pin, biblioteca libwebp y wrapper, licencias y rendimiento en P03; no asumir soporte lossy del encoder image ni reducción uniforme.
