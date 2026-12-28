# Criterios de piloto (P00-06)

Estado: **propuesta** (2026-12-28). Todos los umbrales numéricos son puntos de partida a confirmar con producto; ninguno proviene de mediciones. Aplica al piloto de R1 (`docs/BACKLOG.md`, P05-06).

## Participantes
- **2 negocios de perfiles distintos** (propuesta: alimentos y ropa, como los datasets de `docs/DATASETS-FICTICIOS.md`). Identidad: UNKNOWN. Cada uno con autorización escrita para participar.
- Antes de usar datos reales de un negocio: consentimiento, términos y privacidad aprobados (D09) y acuerdo de qué se publica. Mientras tanto, tiendas ficticias.
- Responsable del piloto y canal de soporte: UNKNOWN (D08).

## Entrada al piloto
- [ ] P02–P05 en gate verde con evidencia en `docs/IMPLEMENTATION-STATUS.md`
- [ ] Ambiente UAT/staging separado de producción; sin pagos, Meta live ni e-CF (flags `false`)
- [ ] Mini-gate P09 de R1 en curso o aprobado según la decisión de producto
- [ ] Derechos de imágenes: solo fixtures o activos con licencia verificada (D13)
- [ ] Consentimiento y política de retención aprobados para los datos del piloto (D09)

## Criterios de éxito (propuestos)
| Área | Criterio | Cómo se mide | AT / evidencia |
|---|---|---|---|
| Onboarding | Un dueño sin ayuda llega de registro a catálogo publicado | Sesión observada con cronómetro y notas; umbral de tiempo a fijar con producto | AT-03, 10; observación |
| Carga de productos | Importan su lista real/representativa por Excel y/o biblioteca sin intervención del equipo | Dry-run → confirmación; errores resueltos con la guía | AT-08, 35 |
| Público | Catálogo usable en móvil real; búsqueda y WhatsApp funcionan | Prueba en dispositivos reales del negocio | AT-11, 29 |
| Aislamiento | Ningún dato de un negocio visible al otro ni en público | Pruebas negativas A/B repetidas en UAT | AT-04, 05, 10 |
| Imágenes | Calidad visual aceptada por el negocio; originales intactos | Revisión visual con el negocio + métricas del corpus | AT-31 |
| Límites de plan | Los límites se aplican y no borran datos al bajar de plan | Casos concurrentes y downgrade | AT-13 |
| Fiabilidad | Sin errores 5xx sostenidos; objetivos de docs/01 medidos, no asumidos | Dashboards en staging | AT-26 |
| Satisfacción | Cada negocio confirma si publicaría su catálogo y lo que falta | Entrevista estructurada con registro escrito | Informe del piloto |
| Seguridad | Sin hallazgos críticos/altos abiertos en el alcance | Escaneos y revisión del threat model | docs/THREAT-MODEL.md |

## Criterios de parada
Fuga entre tenants · pérdida de datos · publicación de contenido sin consentimiento · incidente de seguridad no contenido · retirada de consentimiento de un participante. Ante cualquiera: suspender el piloto, preservar evidencia, aplicar respuesta a incidentes (docs/04) y reportar.

## Salida del piloto
Informe con: resultados contra la tabla (con evidencia, no impresiones), defectos y su estado, cambios de alcance propuestos, decisión go/no-go para R1 por el responsable de producto (fecha y firma: UNKNOWN). El piloto no equivale a lanzamiento en producción.

## Pendiente
Identificar los dos negocios, fijar umbrales numéricos, responsable de soporte y fechas (dependen de P00-01 y D08).
