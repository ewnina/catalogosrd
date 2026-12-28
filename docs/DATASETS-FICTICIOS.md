# Datasets ficticios (P00-05)

Estado: **especificación propuesta** (2026-12-28). Aún no existen archivos de seed; se implementan en P03-01 y se reutilizan en AT-04–09, 31–36.

## Reglas
- Todo es inventado. Dominio de correo `example.test` (TLD `.test` reservado, no resuelve). Teléfonos con rango `+1809555010x` (ficticio). RNC, GTIN y datos fiscales **no son válidos ni reales**; los RNC se escriben `FICTICIO-A` / `FICTICIO-B`.
- GTIN-13 con prefijo `200` (rango de uso interno/restringido de GS1) y dígito verificador calculado, para no colisionar con productos reales.
- Contraseñas, tokens y secretos: **nunca en el repo**. Los seeds de prueba generan credenciales aleatorias por ejecución y no las imprimen en logs. Sin PAN/CVV ni documentos de identidad, ni siquiera de prueba.
- Imágenes: generadas sintéticamente o con licencia verificada y documentada en el repo; nunca descargadas de internet sin licencia (regla 14 de CLAUDE.md).
- Los seeds solo se cargan en bases desechables (`docker compose` local/CI), nunca en staging/producción con datos reales.

## Tenants

| | Tienda A | Tienda B |
|---|---|---|
| Nombre | Colmado Aurora (ficticio) | Moda Brisa (ficticio) |
| Slug | `colmado-aurora` | `moda-brisa` |
| Perfil | Alimentos y abarrotes | Ropa y calzado |
| Moneda / zona | DOP / America/Santo_Domingo | DOP / America/Santo_Domingo |
| WhatsApp | `+18095550101` | `+18095550102` |
| Fiscal | `FICTICIO-A`, e-CF deshabilitado | `FICTICIO-B`, e-CF deshabilitado |
| Plan | placeholder de P02 | placeholder de P02 |

## Usuarios (2 por tienda + plataforma)

| Usuario | Correo | Rol | Notas |
|---|---|---|---|
| a-owner | `a.owner@example.test` | owner de A | MFA activado en pruebas de step-up |
| a-editor | `a.editor@example.test` | editor de A | Sin permisos de roles/pagos/fiscal (AT-06) |
| b-owner | `b.owner@example.test` | owner de B | — |
| b-editor | `b.editor@example.test` | editor de B | — |
| platform-admin | `admin@example.test` | superadmin SaaS | Sin acceso implícito a datos de tenants (AT-13, AT-30) |
| platform-curator | `curator@example.test` | curador biblioteca global | MFA obligatorio (AT-33) |
| multi | `multi@example.test` | editor en A y viewer en B | Prueba D03: una cuenta, varios negocios |

## Catálogo — Tienda A (alimentos)

Unidades: `kg`, `lb`, `unidad`, `paquete`. Atributos: `peso_neto` (número, unidad), `marca_origen` (texto), `refrigerado` (bool), `vence` (fecha), `presentacion` (opción: lata/botella/funda/caja).

| SKU | Producto | Tipo | Atributos / variantes | GTIN | Precio DOP |
|---|---|---|---|---|---|
| A-ARZ-001 | Arroz selecto | VARIABLE | variante por `peso_neto` 1 lb / 5 lb / 10 lb | `2000000000015` (5 lb) | 45.00 / 210.50 / 395.00 |
| A-HAB-002 | Habichuelas rojas | SIMPLE | presentacion=lata, peso_neto=400 g | `2000000000022` | 62.25 |
| A-LEC-003 | Leche entera | SIMPLE | refrigerado=true, vence | `2000000000039` | 98.00 |
| A-ACE-004 | Aceite vegetal | VARIABLE | presentacion botella 1 L / 3 L | — | 210.00 / 575.00 |
| A-PLA-005 | Plátano verde | SIMPLE | unidad=lb, stock_mode=NONE | — | 18.00 |

## Catálogo — Tienda B (ropa)

Atributos: `talla` (opción XS–XL, dimensión de variante), `color` (opción, dimensión de variante), `material` (texto), `genero` (opción).

| SKU | Producto | Tipo | Variantes | GTIN | Precio DOP |
|---|---|---|---|---|---|
| B-CAM-001 | Camisa lino | VARIABLE | talla S/M/L × color blanco/azul (6 variantes) | `2000000000046` (S-blanco) | 1,250.00 |
| B-PAN-002 | Pantalón chino | VARIABLE | talla 30/32/34 × color beige/negro | — | 1,890.00 |
| B-VES-003 | Vestido floral | VARIABLE | talla XS–L (4 variantes) | `2000000000053` | 2,400.00 |
| B-SAN-004 | Sandalia cuero | VARIABLE | talla 38–41 | — | 1,100.00 |
| B-GOR-005 | Gorra básica | SIMPLE | — | `2000000000060` | 450.00 |

Cobertura de pruebas: tipos de atributo (texto/número/bool/opción/fecha), productos simples y variables, precios decimales con redondeo, GTIN presente/ausente, un producto sin imagen.

## Catálogos de ejemplo
- A: `catalogo-semana` (todos los productos), `catalogo-lacteos` (solo A-LEC-003) → un mismo producto en dos catálogos (AT-10).
- B: `coleccion-verano` (B-CAM, B-VES, B-SAN) y `basicos` (B-PAN, B-GOR).

## Casos adversariales compartidos
| Caso | Propósito | AT |
|---|---|---|
| SKU `COMUN-001` existe en A y en B | Unicidad por tenant, sin fuga de existencia entre tenants | 04, 07 |
| B intenta slug `colmado-aurora` | Slug único global, mensaje sin revelar al dueño | 04 |
| UUIDs de A usados con sesión de B (get/update/delete) | 404/403 sin metadatos | 04, 05 |
| FK compuesta cruzada (variante de A en producto de B) | Rechazo por BD | 05 |
| GTIN `2000000000015` en A y en la biblioteca global | Match por GTIN → sugerencia, no asociación automática | 34, 35 |
| Dos candidatos con el mismo nombre en biblioteca | Match ambiguo sin autoasociar | 34 |

## Fixtures de importación Excel (AT-08, AT-35)
Se **generan por script**, no se versionan binarios. Formatos `.xlsx` propios.
| Fixture | Contenido |
|---|---|
| `import-100-validas` | 100 filas ficticias de A válidas; reimport no duplica |
| `import-mixto` | 100 filas: válidas, SKU duplicado, precio negativo/no numérico, atributo desconocido, encabezado faltante |
| `import-formulas` | Celdas con fórmulas y referencias externas → rechazadas/neutralizadas |
| `import-multihoja` | Varias hojas; solo la hoja indicada se procesa |
| `import-zipbomb` | Archivo comprimido con expansión excesiva → rechazo por límites |
| `import-grande` | Excede límite de filas/bytes → rechazo |
Los archivos hostiles se generan en tiempo de prueba dentro del límite de recursos del runner y no se almacenan.

## Corpus de imágenes (AT-31, AT-32; doc 19)
Generado/ficticio, con licencia documentada junto al corpus: foto de producto con fondo, gráfico/logo con alfa, imagen con orientación EXIF rotada, imagen con GPS ficticio en EXIF (debe eliminarse en derivados), imagen pequeña (sin upscale), perfil de color no sRGB, archivo con extensión engañosa, imagen con dimensiones excesivas (límite de píxeles). El umbral SSIM ≥ 0.98 y la revisión visual del corpus se definen y miden en P03-08; este documento no los da por cumplidos.

## Biblioteca compartida ficticia
Cuatro activos con estados DRAFT, APPROVED vigente, WITHDRAWN y EXPIRED para probar que solo el aprobado vigente es resoluble (AT-33, AT-36). Licencias ficticias marcadas como tales; **no** son evidencia de derechos reales (D13).

## Pendiente
- Implementar seeds y generadores en P03-01 / P03-05 / P03-08.
- Validar con el responsable de producto que los perfiles (alimentos/ropa) representan los dos negocios piloto (P00-06).
