# 08 — Productos, variantes, catálogos y almacenamiento

## Motor genérico
Producto tiene SKU central por tenant, nombre, slug, marca opcional, categorías múltiples, unidad, estado draft/active/archived, precios opcionales y visibility. Atributo tipado (text, number, bool, option, date), filterable y variant_dimension. Variante combinación única y canónica ordenando IDs de dimensión; SKU y precio por variante opcional según regla. Rechazar combinaciones duplicadas. No cargar tablas específicas de industria. Ejemplos:
- Ferretería: material opción, diámetro número/mm, unidad; variante medida.
- Ropa: talla/color options, variante por combinación.
- Alimentos: presentación/peso, precio por unidad/kg/lb, stock informativo, impuestos configurados.
- Electrónica: almacenamiento GB, RAM, marca y modelo.
- Restaurante: ingredientes/alérgenos texto, menú y horarios; no afirmar ausencia alérgenos sin datos del comercio.
Definir validación typed, reglas de obligatoriedad por categoría/tenant vía versión; limitar máximo propuesto 20 atributos y 100 variantes/SKU por producto; ajustar límites de planes. Precios vigentes por tenant/moneda/store/variant con precedencia determinista; no recalcular fiscal desde catálogo.

## Publicación
Borrador y publicación son estados distintos. Previsualizar versión draft autorizada. Al publicar, verificar tenant/plan/media/validación, congelar payload público (categorías, temas, imágenes READY, precios visibles, variantes, propiedades), generar snapshot e índice de búsqueda en PostgreSQL y asignar pointer current_publication en transacción; usar revisión para no publicar borrador cambiado. Fuente de verdad de público es snapshot; si producto archivado/tenant suspendido/asset revocado se retira/invalida inmediatamente en API y se purga cache/CDN. Actualizar precio/stock puede requerir republicar; mostrar disponibilidad sujeta a confirmación, checkout siempre verifica estado vivo. Invalidation outbox y TTL corto; si purge falla, alertar y reintentar. En R1 no cachear HTML ni punteros de publicación en CDN; consultar puntero activo en API y cachear sólo snapshots versionados y medios aprobados. Los archivos ya descargados o copiados fuera de la plataforma no se pueden revocar; documentar política de retirada de medios. Publicación read-only, historial y rollback mediante nueva publicación del snapshot histórico previa validación de permisos/disponibilidad.
Public URLs: /t/slug/catalog, /p/product-slug. Catálogo general /t/slug enumera activos. QR de URL estable (no token), compatible con impresión; generar SVG interno seguro o PNG, no user-supplied SVG.
Búsqueda: PostgreSQL FTS español/unaccent si disponible, trigram opcional, filtros tipados por publication, indexes y plan query; sin motor externo inicial; paginación. Price filter excluye ocultos. SEO: robots y sitemap sólo publicados, OpenGraph con imagen aprobada, datos estructurados honestos, sin datos PII.

## Medios Cloudflare R2
Buckets por ambiente:
- catalog-staging-private: uploads sin verificar, previews privadas.
- catalog-public-media: derivados aprobados y publicados, dominio CDN propio; nada privado.
- catalog-private-media: originales no públicos, import/report, auditoría permitida.
- fiscal-private: XML/RI/reports/evidence, acceso mínimo y política conservación.
Object keys server-generated (privados/locales de negocio) `tenants/<uuid>/media/<uuid>/<version>/<variant>` (UUID reales). No listar bucket a cliente. Presigned PUT con expiración breve (5–10 min), content-type y política; tratar URL como bearer. Comprobar tamaño real, checksum/metadatos HEAD y descargar/controlar contenido después de upload antes de validación. Limit app 10 MB/imagen, dimensiones máximas 25 MP, formatos iniciales JPEG/PNG/WebP, rechazar SVG/HTML ejecutable y archivos no válidos. Cuarentena + procesamiento seguro (image crate con límites, reencode sin EXIF, scanner si disponible, worker no exec arbitrary). Conservar original privado inmutable SHA-256; pipeline adaptativo WebP 320/640/1024 y opcional 1600, lossless para gráficos/transparencia según evaluación, JPEG 1080 para Meta en P06; medir calidad a misma resolución, no upscale/crop destructivo, aplicar orientación y color. Consultar [19](19-IMAGE-OPTIMIZATION-LIBRARY.md) para algoritmo, biblioteca, revocación y tests. Al publicar copiar derivados permitidos a público, key versionada para cache busting. Eliminar/revocar por lifecycle controlado; no poner datos privados ahí; verificar que URI R2 oficial no expone previews.
No utilizar r2.dev como dominio de producción; dominio custom CDN, cache-control por key versionada. Private artifacts signed GET breve, no indexar ni exponer UUID como autorización. Cloudflare R2 presign sobre dominio S3 API, no dominio CDN, y PUT directo con CORS allowlist y aprobación, nunca POST HTML multipart incompatible. Sources docs/17.

## Excel
Formato .xlsx (opcional CSV UTF-8), template Productos columnas SKU, Nombre, Categoría, Marca, Unidad, Precio, Moneda, Visibilidad, CódigoBarras, opcional atributo prefijado. Hojas Variantes, Atributos y CatalogItems optativas con referencias por SKU/código. Máximo inicial 5k filas /10 MB /n hojas y límites unzip; validar macros/fórmulas, fórmulas no evaluadas, rechazar enlaces externos/embebidos; exportar texto evitando CSV injection (=,+,-,@), escapar. Rust crate calamine o candidato validado; nunca ejecutar Excel. Dry run:
1) Crear job idempotente y cargar archivo privado; fingerprint sha256; mapping; version.
2) Parsear streaming/límites, normalizar trim, DOP decimal, categorías/atributos existentes o alta propuesta autorizada; detectar SKU duplicados/faltantes, campos inválidos, producto de otro tenant no accesible.
3) Mostrar counts creates/updates/invalid, preview y reporte por fila; no writes de dominio.
4) Confirmar explícitamente hash/mapping y estrategia UPSERT_BY_SKU o CREATE_ONLY; rechazar estado/cambio plan; aplicar chunks transaccionales con resultado durable por fila. Política: inválidas no se escriben; usuarios pueden seleccionar importar sólo válidas; nunca borrado implícito. Reintento idempotente por job+row con revision/conflict check.
5) Reporte privado y métricas, limpiar temporal según retención. Pruebas tamaño, fórmula, encabezado, multi-sheet, tenant, abort, duplicado y reimport.

## Biblioteca y alta rápida (MVP)
Mi biblioteca privada T y Biblioteca compartida G curada: búsqueda GTIN/código, nombre, marca, presentación, categoría, selección confirmada por producto/variante y referencias sin duplicar bytes. En Excel dry-run proponer candidatos por fila sin escribir asociaciones; confirmar explícitamente asset/version, revisión y política de imágenes existentes; revalidar rights al importar y al publicar. No copiar precio, stock o SKU del comercio, ni compartir uploads privados automáticamente. Reutilizar derivados autorizados versionados y retirar globalmente si rights revocados. Ver [19](19-IMAGE-OPTIMIZATION-LIBRARY.md).
