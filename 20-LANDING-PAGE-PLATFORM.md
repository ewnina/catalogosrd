# 20 — Landing page de la plataforma principal (SaaS de catálogos)

**Versión:** 1.0 · **Fecha:** 2026-12-30  
**Destino:** `docs/20-LANDING-PAGE-PLATFORM.md`  
**Fase propuesta:** P04 (experiencia pública) + P05 (planes y lanzamiento comercial); maqueta desde P01.  
**Relación:** Blueprint v1.1, CLAUDE.md, docs/01-PRODUCT.md, 02-ARCHITECTURE.md, 04-SECURITY-TENANCY.md, 07-UX-FRONTEND.md, 13-SUBSCRIPTIONS-ANALYTICS.md, 15-IMPLEMENTATION-PLAN.md y 19-IMAGE-OPTIMIZATION-LIBRARY.md.

> Esta especificación corresponde a la página corporativa del SaaS, no a la tienda de un comercio ni al panel de administración. Debe desarrollarse como una experiencia propia. Shopify es una referencia de modelo de negocio, no de interfaz a copiar.

## 1. Propósito y objetivos

Construir una landing pública, profesional, moderna, rápida y mobile-first cuyo objetivo principal sea convertir visitantes interesados en registros de nuevos comercios.

- Explicar en pocos segundos qué hace la plataforma.
- Mostrar que funciona para supermercados, ferreterías, boutiques, restaurantes y cualquier negocio con un catálogo de productos o servicios.
- Demostrar el valor de importar productos, buscar imágenes reutilizables, publicar catálogos y compartirlos por WhatsApp o QR.
- Permitir conocer los planes, visitar un catálogo de demostración y comenzar el registro.
- Preparar el posicionamiento futuro como plataforma de comercio electrónico modular con redes sociales, pagos y facturación electrónica dominicana.
- Comunicar sólo prestaciones realmente disponibles. El MVP es una plataforma de catálogos digitales; Instagram automático, comercio y DGII pasan por sus fases y gates independientes.

**Conversión principal:** inicio de registro; secundarias: visita demo, consulta de planes y contacto comercial. No prometer venta garantizada, ahorro porcentual, disponibilidad contractual o resultados no comprobados.

## 2. Identidad y arquitectura

Nombre comercial, logotipo, dominio, textos legales, soporte y precios definitivos pendientes de confirmación (P00). Usar una configuración central de marca: nombre provisional "MiCatálogo" sólo para desarrollo/demo; no asumir titularidad ni disponibilidad del dominio. Ejemplos ilustrativos (el dominio no está verificado):

| Superficie | URL | Función |
|---|---|---|
| Sitio corporativo | `https://micatalogo.com/` | Landing principal |
| Planes | `https://micatalogo.com/planes` | Planes disponibles y comparación |
| Ayuda legal | `/ayuda`, `/privacidad`, `/terminos` | Contenido aprobado antes de producción |
| Auth / onboarding | `/login`, `/register`, `/app` | Acceso y creación del negocio en la web existente |
| Catálogo demo | `/t/demo-supermercado/catalogo` | Tenant ficticio, read-only |
| Tienda de cliente (MVP documentado) | `/t/supermercado-central` | Publicación del tenant |
| Tienda de cliente (propuesta de evolución) | `supermercado-central.micatalogo.com` | Subdominio automático; sujeto a ADR y configuración DNS/TLS |

Mantener inicialmente same-origin, una sola aplicación Next.js, cookies host-only y API Rust privada detrás de BFF. Si se aprueba `app.micatalogo.com` o subdominios por tenant desde MVP, documentar ADR, allowlist de hosts, wildcard DNS/TLS, canonical URLs, CSRF, sesión y redirects antes de exponerlos. Ningún hostname no validado identifica a un tenant. No publicar API/Redis/PostgreSQL al Internet para cumplir esta landing. No crear una aplicación por tienda. No cambiar las rutas existentes sin migración/decisión explícita.

## 3. Stack y reglas de implementación

- Next.js 16 App Router + TypeScript strict, en `apps/web`.
- Tailwind CSS y componentes shadcn/ui ya definidos en el blueprint; usar los tokens existentes si fueron creados en P01.
- Server Components por defecto; Client Components sólo para navegación móvil, controles accesibles, eventos y formularios que lo requieran.
- Rust Axum/Tokio para autenticación, planes, límites, registro de leads si se habilita y demás operaciones de dominio. Cliente TypeScript generado de OpenAPI; no acceder a PostgreSQL ni Redis desde la landing.
- PostgreSQL autoridad de disponibilidad de planes/features; datos de marketing estáticos versionados en código cuando no dependan del negocio; API para datos dinámicos. Redis sólo caché descartable donde justifique.
- Cloudflare CDN/R2 para medios públicos aprobados. Procesamiento de imágenes según docs/19; para demo y marketing usar medios propios, generados originalmente o con licencia comercial comprobable. No usar imágenes de otros tenants sin autorización ni depender de URLs de stock arbitrarias en producción.
- Lint, typecheck, tests y build con scripts vigentes del repositorio. Inspeccionar dependencias y versiones antes de agregar paquetes; no instalar otra librería de diseño o animación sin necesidad.

## 4. Dirección visual original

**Concepto:** comercio local digital, tecnología accesible y confiable; editorial, ligera, con producto real como protagonista. Apariencia de SaaS premium sin reproducir la interfaz de Shopify.

### 4.1 Tokens propuestos (adaptar al design system existente)

| Token | Valor provisional | Uso |
|---|---|---|
| ink | #142B2B | Titulares, texto fuerte |
| brand | #0B6F61 | CTA primario, acentos |
| brand-hover | #07584D | Hover y active |
| canvas | #F7FAF8 | Secciones alternas |
| surface | #FFFFFF | Superficies |
| muted | #526763 | Texto secundario |
| line | #DCE5E1 | Bordes y separadores |
| accent | #EAF5D8 | Fondo suave para imágenes/tag informativo |
| danger | #B42318 | Errores, no utilizar como decoración |

- Tipografía: Inter, Manrope o equivalente local con licencia; una familia principal y pesos 400/500/600/700. No bajar fuentes externas cada visita. No usar texto diminuto ni gris con contraste insuficiente.
- Títulos: H1 52–64 px desktop, 34–40 px móvil; H2 36–44/28–32 px. Body 16–18 px, interlineado 1.55–1.65.
- Ancho contenido máximo 1200 px, padding 24–32 px en escritorio y 16–20 en móvil; spacing 8 px; secciones con 72–104 px vertical desktop, 48–64 en móvil. Bordes 12–20 px moderados, sombras mínimas con contraste.
- Composición: hero 46/54 desktop, secciones con contrastes intencionales, mucho espacio negativo, rejilla clara. No convertir toda la página en tarjetas, badges, gradientes, titulares repetitivos o paneles decorativos.
- CTA primario sólido, secundario outline/text link; objetivos táctiles >=44 px. Iconos Lucide consistentes, sólo donde mejoran lectura.
- Fotografías realistas de productos y contexto de negocios, sin marcas ajenas, con recortes controlados y fondo coherente. Mezclar una captura auténtica de catálogo demo de la propia plataforma con una imagen editorial; si no existe app, usar maqueta original declarada "Vista ilustrativa", no captura falsa de una aplicación funcional.
- Animación discreta (150–220 ms para hover/focus); no parallax pesado ni carrusel automático. Respetar prefers-reduced-motion.

### 4.2 Wireframe desktop (orden y jerarquía)

```text
┌───────────────────────────────────────────────────────────────┐
│ Logo   Funciones   Cómo funciona   Planes   Ayuda   Ingresar  CTA│
├───────────────────────────────────────────────────────────────┤
│ H1: Tu negocio, en línea.     │ Imagen/captura propia:        │
│ Catálogo en minutos.          │ catálogo en desktop y móvil   │
│ Texto + CTA Crear / Ver demo  │                                │
├───────────────────────────────────────────────────────────────┤
│           Un catálogo para cualquier negocio                   │
│ supermercado     ferretería     moda     restaurante           │
├───────────────────────────────────────────────────────────────┤
│                    Cómo funciona                               │
│ Crea tu tienda         Carga productos           Comparte     │
├───────────────────────────────────────────────────────────────┤
│ Importación Excel + biblioteca global y privada (demo visual)  │
├───────────────────────────────────────────────────────────────┤
│ Funciones esenciales: catálogo + QR/WhatsApp + administración   │
├───────────────────────────────────────────────────────────────┤
│ Evolución opcional: Instagram, pedidos y facturación            │
├───────────────────────────────────────────────────────────────┤
│ Planes y comparación / solicitar información si no aprobados   │
├───────────────────────────────────────────────────────────────┤
│ Preguntas frecuentes                                           │
├───────────────────────────────────────────────────────────────┤
│ CTA final                                               Footer│
└───────────────────────────────────────────────────────────────┘
```

En móvil: header compacto, hero texto/CTAs seguido del visual, categorías en grid de 2 o una columna según ancho, comparación de planes apilada, sin scroll horizontal. No esconder información principal o depender de hover.

## 5. Secciones y copy en español

Revisar redacción cuando la marca definitiva esté aprobada. Implementar contenido en config localizable (`es-DO`, soporte i18n futuro). La versión de lanzamiento debe describir el alcance habilitado, no usar promesas de la maqueta antes de que R1 supere su gate.

### 5.1 Header

Logo + navegación: Funciones (`#funciones`), Cómo funciona (`#como-funciona`), Planes (`#planes` o `/planes`), Ayuda (`/ayuda` si existe).
- CTA secundario «Iniciar sesión» -> /login.
- CTA primario «Crear mi catálogo» -> /register (onboarding después de verificación).
- Si la inscripción pública no ha sido habilitada, usar «Solicitar acceso» y enlazar a un canal real configurado. En dev/staging autorizado se permiten cuentas ficticias; no dar falso éxito al visitante.
- Menú móvil accesible con cierre por Escape, foco restaurado, links reales y sin navegación duplicada.
- Sticky header compacto opcional, sin impedir acceso a anclas ni cubrir contenido al hacer zoom.

### 5.2 Hero

H1: **Tu negocio, listo para mostrarse al mundo.**

Texto: «Crea un catálogo digital con tu propia imagen, organiza tus productos y compártelo con tus clientes por WhatsApp, enlaces o códigos QR. Gestiona todo desde un solo lugar.»

CTA principal: **Crear mi catálogo**  
CTA secundario: **Ver catálogo de ejemplo**

Apoyo: «Para supermercados, tiendas, ferreterías y negocios de cualquier sector.»  
Visual: catálogo ficticio de supermercado en un móvil y vista desktop/administración propia, con 3–4 productos claramente legibles (sin marcas reales ni métricas comerciales inventadas). Incluir texto alternativo si informativo y tamaños responsive. No usar una foto genérica de un equipo con laptops como protagonista.

### 5.3 Negocios a los que sirve

H2: «Un catálogo que se adapta a tu negocio»

Cuatro sectores representativos; otros negocios también pueden utilizarlo. Mostrar fotos realistas/habilitadas y qué pueden organizar:
- Supermercados: alimentos, bebidas, presentaciones y promociones.
- Ferreterías: herramientas, materiales, medidas y especificaciones.
- Moda: variantes, colores, tallas y colecciones.
- Restaurantes: menús y opciones disponibles.

Si no existen demos por industria, no mostrar botones «Ver tienda» sin destino. Un solo demo aprobado basta para R1.

### 5.4 Cómo funciona (`#como-funciona`)

H2: «Publica tu catálogo en tres pasos»

1. **Crea tu negocio.** Registra tu cuenta, configura el nombre, logotipo y contacto.
2. **Agrega tus productos.** Carga desde Excel o agrega fichas, precios e imágenes desde la biblioteca autorizada.
3. **Publica y comparte.** Revisa el catálogo y envía su enlace o código QR a los clientes.

CTA: «Comenzar» -> ruta de registro habilitada. No prometer duración exacta («en 5 minutos») sin pruebas de usuarios.

### 5.5 Diferenciador: biblioteca e importación de imágenes

H2: «Menos tiempo cargando productos. Más tiempo atendiendo clientes.»

Texto: «Importa productos desde Excel, encuentra imágenes disponibles por nombre o código de barras y selecciona la fotografía correcta. Tus propias imágenes pueden reutilizarse dentro de tu negocio.»

Visual: comparación antes/después usando el mismo asset permitido (archivo original conservado privado; mostrar sólo derivados aprobados), búsqueda de producto ficticio con miniaturas y una selección en preview de importación. Señalar "Ejemplo" si la presentación no es aplicación real.
- Biblioteca privada del negocio.
- Biblioteca compartida de imágenes reutilizables con permiso.
- Optimización adaptativa para una experiencia rápida; originales preservados.
- Búsqueda por marca, categoría, GTIN y presentación; coincidencias sólo sugeridas, confirmación por el usuario.
- No anunciar un catálogo global de millones de imágenes, compresión 100% sin pérdida en lossy o porcentajes de ahorro no medidos.

### 5.6 Funciones MVP (`#funciones`)

H2: «Todo lo esencial para presentar tus productos en línea»

| Función | Beneficio | Fase |
|---|---|---|
| Catálogo digital | Publica productos y colecciones bajo la identidad de tu negocio | P03/P04 |
| Gestión e importación de productos | Agrega variantes, precios y productos a partir de Excel | P03 |
| Biblioteca de imágenes | Reutiliza fotos propias y selecciona imágenes compartidas autorizadas | P03 |
| Identidad de tu negocio | Configura marca, contacto, colores y URL de tienda según modelo aprobado | P02/P04 |
| WhatsApp y códigos QR | Facilita que visitantes compartan el catálogo y consulten productos | P04 |
| Administración y planes | Gestiona colaboradores, límites y estadísticas disponibles | P02/P05 |

Composición de 2–3 bloques visuales y lista breve; no seis tarjetas iguales si una vista más clara funciona. Describir funciones activas según `publicFeatures`, omitir detalles de arquitectura Rust/Redis en la venta: el cliente compra valor, no tecnología.

### 5.7 Evolución comercial (sólo si producto decide mostrar roadmap)

H2: «Crece cuando tu negocio esté listo»

Tres módulos opcionales con etiqueta única "Próximamente" cuando no estén habilitados. No confundir con prestaciones de R1.
- Promociones e Instagram (P06): elaborar contenido y, tras autorización de Meta, conectar cuentas profesionales propias.
- Comercio electrónico y pagos (P07): pedidos y métodos de pago propios de cada tienda, sujetos a proveedor y aprobación.
- Facturación electrónica (P08): conexión mediante proveedor autorizado e integración con DGII cuando el emisor esté habilitado.

Si no hay fecha o proveedor aprobado, no mostrar logos de Meta, DGII, AZUL, CardNET ni sellos de certificación; no indicar cumplimiento garantizado, no activar botones de conexión. Cuando el gate pase, actualizar fuentes/versiones de disponibilidad antes de cambiar el texto. Sección puede ocultarse en R1 para una landing más enfocada.

### 5.8 Planes (`#planes`)

H2: «Elige un plan que acompañe tu negocio»

Los siguientes son nombres/estructura comercial propuestos, no planes aprobados ni disponibilidad/precios reales. Validar con docs/13 y P05.

| Plan propuesto | Cliente objetivo | Diferenciadores candidatos |
|---|---|---|
| Esencial | negocio que inicia | catálogo, contacto, gestión e importación según límites |
| Profesional | negocio en crecimiento | más productos/catálogos/almacenamiento, usuarios y estadísticas según plan |
| Empresarial | operaciones de mayor volumen | límites y soporte pactados, capacidades posteriores habilitadas |

Reglas:
- No inventar montos DOP/USD, número de productos, días gratis, comisiones, ahorros ni cobros anuales. Si aún no hay planes oficiales, mostrar únicamente texto «Consulta nuestros planes» y CTA real de contacto/acceso.
- Una vez aprobados, obtener los planes públicos y su versión del backend. Mostrar moneda, periodicidad, impuestos/condiciones bien identificados y límites reales; no filtrar IDs internos, reglas privadas ni datos de clientes.
- Si catálogo público de planes no está disponible, mostrar estado «Información de planes no disponible» + canal de ayuda si configurado; no inventar precios de fallback.
- No crear checkout o suscripción de pago desde landing hasta la verificación de P05/P08 según scope. La selección del plan se valida por autoridad backend durante onboarding.

### 5.9 Preguntas frecuentes (`#preguntas`)

Usar accordion accesible (teclado, `aria-expanded`/panel asociado), sin FAQ schema engañoso ni contenido oculto para SEO.

- **¿Necesito conocimientos técnicos?** No se requiere programar: puedes administrar tus productos y publicar tu catálogo desde el panel cuando esté habilitado.
- **¿Puedo utilizarlo para cualquier tipo de negocio?** Está diseñado para distintos sectores con categorías, atributos y variantes configurables.
- **¿Puedo importar mis productos?** Sí, con una plantilla de Excel y revisión de los datos antes de confirmar la importación, cuando el módulo esté disponible.
- **¿Las imágenes de mi negocio son públicas para otras tiendas?** No. La biblioteca privada pertenece a tu negocio; las imágenes compartidas proceden de una colección autorizada.
- **¿Puedo recibir pagos en línea?** El MVP permite mostrar y compartir productos. La gestión de pedidos y las pasarelas se habilitarán en una fase posterior y cada integración estará sujeta a disponibilidad.
- **¿Puedo utilizar un dominio propio?** La URL de tu catálogo se asigna durante la configuración. Los dominios personalizados dependen del despliegue y el plan habilitado.
- **¿La plataforma emite comprobantes electrónicos ante DGII?** Es una integración posterior, sujeta a un proveedor y emisor autorizados y a las verificaciones correspondientes.

Actualizar FAQ automáticamente mediante la misma fuente de disponibilidad o manualmente por release revisada; no afirmar prestaciones que todavía no existan.

### 5.10 CTA final y footer

H2: «Tu próximo cliente puede encontrarte en línea.»

Texto: «Empieza a organizar tus productos y comparte tu negocio con una presentación profesional.»  
Botón: «Crear mi catálogo» (o «Solicitar acceso» mientras aplique).  
Footer: nombre/logotipo, descripción breve, links Funciones/Planes/Ayuda, privacidad/términos, contacto oficial configurado, copyright dinámico. Links de redes propios sólo si existen. Sin clientes ficticios, ratings, testimonios, contadores decorativos o sellos de terceros sin evidencia y autorización. No usar links internos muertos ni href="#".

## 6. Estructura de componentes (orientativa)

Respetar estructuras y convenciones reales ya creadas. No reemplazar root layout, layouts de tenant ni código de auth sin revisar dependencias.

```text
apps/web/src/
  app/
    (marketing)/
      layout.tsx              # chrome corporativo, sin sidebar admin
      page.tsx                # /
      planes/page.tsx         # /planes, cuando aprobado
      ayuda/page.tsx          # contenido/canales reales
      privacidad/page.tsx     # texto legal aprobado
      terminos/page.tsx       # texto legal aprobado
    (auth)/                   # rutas ya existentes, no duplicar
    ...                       # catálogo y administración existentes
  features/marketing/
    components/
      marketing-header.tsx
      hero-section.tsx
      business-types.tsx
      how-it-works.tsx
      image-library-section.tsx
      capabilities-section.tsx
      roadmap-section.tsx
      pricing-section.tsx
      faq-section.tsx
      final-cta.tsx
      marketing-footer.tsx
    content/
      landing.es-DO.ts       # copy e IDs, no secretos
    lib/
      public-config.ts       # marca/dominio, CTA y flags; runtime validado
      public-plans.ts        # cliente a API si existe
      metadata.ts            # helper sólo si reutilizado
    tests/
  components/ui/             # componentes accesibles existentes
  lib/api/                   # cliente generado / integración BFF existente

apps/web/public/marketing/   # assets estáticos autorizados
```

Next.js `public/` pertenece a la raíz de `apps/web`, no a `src`. Mantener una única definición de ruta '/' y verificar que los route groups no colisionen. No imponer estos archivos si el repositorio ya tiene equivalentes. Si se monta una página SEO de planes, reutilizar pricing-section en vez de duplicar datos.

## 7. Configuración, estados y conexión a backend

### 7.1 Contrato de contenido público (propuesta, no API implementada)

```ts
type PublicMarketingConfig = {
  brandName: string;
  canonicalOrigin: string;
  registrationEnabled: boolean;
  demoUrl?: string;
  contactUrl?: string;
  publicFeatures: {
    catalogs: boolean;
    imageLibrary: boolean;
    excelImport: boolean;
    whatsapp: boolean;
    socialPublishing: boolean;
    commerce: boolean;
    fiscalIntegration: boolean;
  };
};
```

- Cargar configuración server-side, validada y sin secretos. No confiar en flags cliente para controlar autorización. Los flags de publicidad deben reflejar gates realmente aprobados, no permisos por tenant. Los entitlements se validan en Rust.
- Validar origins/URLs permitidas, rutas relativas y HTTPS para externos aprobados. Nunca permitir que query strings determinen redirects a cualquier dominio.
- Planes: si contrato público ya existe, reutilizarlo. Si falta, proponer endpoint de sólo lectura (por ejemplo `GET /api/v1/public/plans`, via BFF); inventario de API Rust/OpenAPI debe aprobarlo. No inventar respuesta de servidor real. El landing inicial puede funcionar con configuración de marketing validada y CTA a contacto sin endpoint.
- Si el backend/API falla, el contenido estático sigue disponible, ocultar precios/CTAs no verificables; mostrar ayuda. No requerir DB/Redis disponibles durante build.
- Demo: tenant de semilla autorizado y ficticio, publicación read-only; no formularios de cobro real, datos personales, mensajes enviados a terceros ni URLs de un negocio productivo. Ocultarlo si no está publicado.

### 7.2 Registro y flujo de conversión

```text
Landing -> /register -> verify email -> /app (crear negocio)
        -> nombre / slug / logo / contacto -> primer catálogo
        -> agregar/importar productos -> preview -> publicar
        -> compartir URL o QR
```

Usar rutas reales del módulo identity/onboarding. No crear autenticación independiente en marketing. Preservar UTM sólo si política de privacidad y consentimiento correspondiente lo permite; no usar tokens de acceso ni datos personales en URL. No anunciar un registro exitoso hasta respuesta real del sistema.

Contacto opcional: preferir canal oficial configurado; si se requiere formulario, campos mínimos (nombre, email, negocio, opcional mensaje), consentimiento/información de privacidad según política aprobada, validación en Rust, CSRF si aplica, rate limiting, antiabuso, idempotency, estado enviando/error/éxito, retención y soporte. No guardar PII en localStorage ni mandar a servicios externos sin aprobación. No inventar correo ni WhatsApp.

## 8. SEO, metadatos y analítica

- Title propuesto: «{Marca} | Crea tu catálogo digital y comparte tu negocio».
- Description propuesta: «Organiza productos, crea catálogos digitales personalizados y comparte tu tienda con tus clientes. Para negocios de cualquier sector.»
- Metadata App Router en servidor; canonical absoluto en dominio aprobado, Open Graph (imagen propia 1200x630), Twitter card, favicon, robots y sitemap con rutas reales e indexables.
- Sólo un H1 descriptivo, jerarquía H2/H3, HTML semántico, enlaces rastreables. FAQ visible y veraz.
- Schema.org Organization y WebSite con datos reales aprobados; SoftwareApplication sólo si sus propiedades son exactas. No incluir reviews, ratings, precios o FAQ rich results inventados.
- Staging/demo privados o noindex según propósito, admin y drafts no indexables. No generar sitemap de tenants desde la landing; usar la publicación activa y cache/invalidación del storefront.
- Analytics mínimos sin información personal: landing_view, signup_cta_click (placement), demo_click, plans_view, contact_click, signup_completed (evento confirmado por backend). Deduplicar y definir evento único/conversión. No medir con scripts de publicidad o cookies no esenciales sin consentimiento cuando aplique. No inventar KPIs ni mostrar métricas internas al público.

## 9. Performance, seguridad y accesibilidad

### 9.1 Rendimiento
- Render estático/servidor para contenido marketing y fallback seguro para datos públicos volátiles. No hydrate toda la landing, ni cargar SDKs de analytics, pagos o redes antes de requerirlos.
- Imagen hero con dimensiones y preload/prioridad apropiada a la versión instalada de Next; resto lazy loading; Next image o img con `srcset`, `sizes`, alt, width/height, responsive R2/CDN aprobado sin reoptimizar innecesariamente. No servir original privado. SVG sólo iconos internos confiables; fotos WebP/PNG/JPEG derivados, licencias registradas.
- Fuentes locales/subset, sin videos autoplay, paquetes pesados, carousels o trackers innecesarios.
- Objetivos de laboratorio iniciales no certificados: Lighthouse móvil Performance >=90 y Accessibility >=95 (medir tres ejecuciones y mediana); LCP <=2.5 s, CLS <=0.1; INP <=200 ms como objetivo de datos reales cuando se disponga. Registrar dispositivo/red/versión/ambiente; Lighthouse no sustituye pruebas de campo/accesibilidad. Objetivo inicial de hero <=300 KB para móvil si el corpus supera calidad visual; inicial <1 MB transferido mobile en condiciones de prueba y sin forzar degradación. Revisar con evidencia.
- CDN sólo assets/marketing públicos; nunca respuestas auth, formularios, admin, token o tenant privado. TTL/purge explícitos para planes y flags al cambiar la disponibilidad.

### 9.2 Seguridad
- HTTPS, WAF/rate control, CSP compatible con implementación (sin unsafe-inline indiscriminado), HSTS después de validar dominio/subdominios, Referrer-Policy, frame-ancestors/headers según estándar del proyecto.
- Sin secretos en bundle, `NEXT_PUBLIC_*`, logs, screenshots, HTML o metadata. Restricciones de media origins; sin carga de URLs arbitrarias, SSRF ni HTML activo de usuarios.
- BFF destino API configurado y fijo; allowlist, revalidar host, cookies host-only y CSRF de acuerdo con docs/04/05. No usar query, hostname o headers de cliente para inferir permisos.
- Separar marketing, tenant routes y auth. No consultar datos privados para alimentar hero, fotos, estadísticas o testimonios.

### 9.3 Accesibilidad
WCAG 2.2 AA como objetivo: contraste 4.5:1 texto normal (3:1 grande), keyboard/tab order, focus visible, skip link, labels asociados, alt útil, aria-live en estados, dialogs/accordion con foco. Verificar 200% zoom, 320/360/768/1024/1440 px, touch, reduce-motion y lector de pantalla. Nada esencial sólo por color, movimiento o hover.

## 10. Plan de tareas para Claude Code

| ID | Tarea | Dependencia / salida |
|---|---|---|
| LP-01 | Revisar blueprint, rutas, marca provisional, scope y flags. Crear plan pequeño y comprobar repo | P00/P01; sin inventar decisiones |
| LP-02 | Implementar layout marketing y tokens originales, header/footer y accesibilidad | P01 |
| LP-03 | Hero + sectores + pasos + catálogo demo visual autorizado | P03/P04 para demo real |
| LP-04 | Biblioteca y optimización/Excel, beneficios, FAQ, roadmap condicional | P03/P04; copy verificado |
| LP-05 | Conectar auth, registro y demo reales; fallback a solicitud de acceso configurada | P02/P04 |
| LP-06 | Planes públicos reales o consulta comercial; activar únicamente según P05 | P05 |
| LP-07 | Metadata, sitemap, imágenes, analytics permitida y seguridad | P04/P05 |
| LP-08 | Tests unitarios, integration/e2e, responsive y revisión visual escritorio/móvil | P04/P05 |
| LP-09 | Gate R1 landing: QA/UAT, precios/legal aprobados, URLs, DR/monitoring aplicables, autorización despliegue | P09 mini-gate |

No ampliar fases comerciales, alterar esquema tenant o abrir pasarelas por necesidad de marketing. Estimar esta vertical con repositorio real durante P01/P04; no modificar la estimación maestra sin decisión del responsable.

## 11. Criterios de aceptación

| ID | Resultado observable |
|---|---|
| LP-AT01 | '/' muestra marca, propuesta, CTA, demo si habilitado y funciones reales sin login; el catálogo de tenant conserva su ruta y diseño |
| LP-AT02 | Header/anclas/footer navegan correctamente, mobile menu teclado/Escape, links accesibles; no hay destinos falsos |
| LP-AT03 | CTA abre registro/onboarding vigente; deshabilitado muestra contacto oficial o informa limitada disponibilidad, sin falsa confirmación |
| LP-AT04 | Demo corresponde a datos ficticios autorizados, no compra ni contacto a terceros; sin mezcla de tenants ni archivos privados |
| LP-AT05 | Comparación de planes coincide con datos publicados del backend o estado de consulta legítimo; no montos/tarifas no aprobados |
| LP-AT06 | Features P06/P07/P08 no aparecen como activas hasta verificar sus gates; no logos/acreditaciones o claims falsos |
| LP-AT07 | Texto, imágenes y espacios legibles en 320/360/768/1024/1440 px, sin overflow horizontal, tap targets y contraste correctos |
| LP-AT08 | Metadata, canonical, Open Graph, robots/sitemap correctos para ambiente; una H1; admin/drafts noindex |
| LP-AT09 | Assets con permiso, optimizados y sin EXIF/PII público, hero sin salto, imágenes bajo demanda; resultados performance registrados |
| LP-AT10 | Error de red/planes no afecta contenido estático ni permite acciones engañosas; no datos privados/secretos en HTML/bundle/red |
| LP-AT11 | Lint, typecheck y build clean; Playwright desktop/mobile, axe y navegación teclado; evidencia de CI y revisiones visuales reales |
| LP-AT12 | Eventos de conversión mínimos/deduplicados según consentimiento; no PII; registro completado sólo desde evento confirmado |

Antes de marcar DONE, ejecutar scripts existentes de lint/typecheck/tests/build y pruebas Playwright contra staging/local sintético, inspeccionar página en móvil y desktop, comprobar todos los links visibles; documentar resultados, imágenes/licencias, riesgos y release en `docs/IMPLEMENTATION-STATUS.md`. No afirmar pruebas pasadas si no se ejecutaron. No desplegar producción ni registrar dominios sin autorización.

## 12. Instrucción de inicio para Claude Code

> Lee CLAUDE.md y los documentos relacionados del blueprint. Implementa únicamente la landing page de la plataforma principal usando Next.js 16, TypeScript, Tailwind y el design system de la aplicación. Sigue este documento, crea un diseño original y responsive que transmita confianza, protagonismo visual del catálogo y valor de la biblioteca de imágenes/importación Excel. Conserva rutas, reglas de negocio Rust y seguridad multi-tenant. Usa marca provisional configurable y assets originales/autorizados. Distingue MVP disponible de módulos futuros; no inventes precios, clientes, testimonios, métricas, certificaciones ni integraciones. Implementa CTAs con destinos reales según el entorno, pruebas y revisión visual. Entrega lista de archivos, comandos/resultados, pendientes y evidencia. No avances a otras fases ni publiques producción sin autorización.

## 13. Decisiones pendientes

1. Marca comercial, logo y dominio definitivo.
2. Confirmar URL de tiendas (slug actual o subdominio mediante ADR).
3. Planes comerciales, límites, moneda, precios y política de registro/acceso.
4. Demo de productos ficticios y licencia de assets. 
5. Textos legales y canales de contacto oficialmente aprobados.
6. Si se muestra roadmap comercial y si se habilita captación de leads.
7. Analítica, política de consentimiento y retención.

Estas decisiones no bloquean una maqueta local ni el diseño de la landing en P01, pero sí los datos comerciales, dominios, formularios y publicidad real correspondientes antes de lanzamiento público.
