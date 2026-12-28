# Política de retención — PROPUESTA (P00-05)

Estado: **propuesta técnica no aprobada** (2026-12-28). Depende de **D09** (asesor legal/contable) y D05. Ningún plazo legal fue verificado: donde la ley o el contrato mandan, el valor es `UNKNOWN` y no se implementa borrado automático hasta tener aprobación. Referencias: `docs/01` (NFR), `docs/04` (privacidad, Ley 172-13 a confirmar con asesor), `docs/12` (fiscal), `docs/14` (backups), `docs/19` (imágenes).

## Principios
1. Minimizar: no recolectar lo innecesario; sin PII cruda en analytics ni logs.
2. No borrar documentación fiscal por baja del negocio (docs/01).
3. Baja de tenant: desactivar primero, conservar, exportar al titular; anonimizar o borrar solo lo no sujeto a obligación y tras el plazo aprobado.
4. Borrado de datos reales requiere autorización explícita (CLAUDE.md regla 11). Los datasets ficticios sí se pueden purgar libremente.
5. Cada job de purga es idempotente, auditado y con modo dry-run; se prueba en datos ficticios antes.
6. Los backups heredan la retención: un borrado lógico se refleja en backups al expirar su ciclo; no se promete borrado inmediato en backups.

## Matriz propuesta
| Categoría | Ejemplos | Propuesta | Aprobación |
|---|---|---|---|
| Documentos fiscales (e-CF, XML, RI, notas) | P08 | Plazo legal `UNKNOWN`; nunca borrar por baja del negocio | Asesor legal/contable (D09, D11) |
| Registros de pagos y conciliación | P07 | Plazo `UNKNOWN`; sin PAN/CVV nunca almacenados | Asesor (D09) |
| Auditoría append-only | cambios de roles, accesos de soporte | Plazo `UNKNOWN`; proponer ≥ vigencia de la sesión de soporte + ventana de investigación | Producto + asesor |
| Cuentas de usuario | email, hash de contraseña, MFA | Mientras la cuenta esté activa; tras baja, anonimizar salvo vínculo a registros con obligación | Asesor (Ley 172-13) |
| Sesiones y tokens de verificación/reset | P02 | Idle y absolute TTL configurables; tokens de un solo uso expiran en horas; purga de expirados | Técnica (valores en P02) |
| Catálogo del tenant (productos, catálogos, versiones publicadas) | P03/P04 | Mientras el tenant exista; despublicar no borra; archivar no destruye | Producto |
| Originales de imagen (privados, inmutables) | P03 | Mientras el tenant los use; tras baja, plazo `UNKNOWN`; EXIF/GPS no se distribuye | Producto + D13 |
| Derivados de imagen | P03 | Se regeneran desde el original; purga al retirarse derechos o referencia | Técnica |
| Biblioteca compartida: evidencia de licencia | D13 | Mientras exista el activo + plazo `UNKNOWN`; retiro de derechos → bloqueo inmediato en PG y purga medida (AT-36) | D13 |
| Archivos temporales de importación Excel y reportes | P03-05 | Propuesta: purgar tras ventana corta (p. ej. 30 días); valor a fijar en P03 | Técnica |
| Objetos públicos temporales para Meta | P06 | Limpieza tras publicación según doc 10; ventana a fijar en P06 | Técnica |
| Eventos analytics crudos | P05-05 | Mínimos, sin PII; propuesta: conservar crudos poco tiempo y agregados diarios más; valores a fijar en P05 y requieren consentimiento donde aplique | Producto + asesor (D09) |
| Consultas/solicitudes de visitantes (WhatsApp, si se guardan) | P04-05 | Opcionales, con consentimiento; plazo `UNKNOWN` | Asesor |
| Logs de aplicación | todas | Sin secretos/PII; retención corta operativa, valor a fijar en P01/P09 | Técnica |
| Backups PG y R2 | P09 | RPO 24 h / RTO 4 h propuestos para catálogo; ciclo de retención de backups `UNKNOWN`; P07/P08 requieren objetivos más estrictos | D05, asesor |
| Redis | caché, rate limit | Descartable; sin dato de verdad único | — |

## Solicitudes de titulares (acceso/rectificación/borrado)
Flujo propuesto: solicitud verificada → exportación por tenant (P05-04) → evaluación de obligaciones de retención → borrado/anonimización de lo permitido → registro en auditoría. Plazos de respuesta `UNKNOWN` (asesor).

## Lo que se debe decidir (D09)
- Plazos legales para fiscal, pagos y auditoría.
- Texto de consentimiento para analytics y contacto de visitantes.
- Ciclo de retención de backups y su compatibilidad con solicitudes de borrado.
- Responsabilidad tienda vs SaaS sobre datos de compradores (D08).

## Estado
No aprobada. No hay código que la implemente. Marcar VERIFIED solo con aprobación registrada y prueba de purga en datos ficticios.
