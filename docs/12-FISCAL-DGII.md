# 12 — Módulo fiscal dominicano (DGII / e-CF)

## Alcance y estrategia
Módulo opcional por entidad fiscal (RNC) del tenant. Una empresa con varias sucursales puede compartir emisor, secuencias y autorizaciones según contrato; no asumir cada sucursal = RNC. SaaS tiene su propio emisor para cobrar suscripciones, distinto de comercios. En MVP catálogo sin e-CF automático, tienda conserva obligaciones por medio autorizado. Fase P08 usa un proveedor de servicios de facturación electrónica (PSFE) autorizado, p.ej. Alanube a evaluar, no elegido aún. Confirmar autorización vigente, alcance, modalidad multiempresa, SLA, firma, almacenamiento, retención, soporte, RNC onboarding, tipos e-CF, sandbox, pago por documento y propiedad de XML. Alternativa directa futura sólo con autorización/roles requeridos.
**No recolectar/custodiar/manipular certificados privados de contribuyentes en Railway/R2 en el MVP.** No almacenar credenciales OFV. PSFE administra firma digital con modelo permitido; backend conserva tokens API protegidos, identificadores y evidencia. Reglamento 587-24 art. 22 contempla obligaciones específicas para SaaS que custodia/manipula certificados; requiere verificar interconexión autorizada por INDOTEL o autorización de servicio de confianza según caso. DGII solicita para PSFE, entre otros, ser emisor y haber certificado tres contribuyentes, políticas y controles. No decir que nuestro software es autorizado antes de completar trámite. Consultar asesor fiscal y DGII; fuentes docs/17. Calendario fiscal cambiante: DGII informó 30/11/2026 nuevos plazos de colmados/pymes/no calificados previstos anunciar Q1 2027; verificar situación vigente por contribuyente antes de lanzamiento. No garantizar cumplimiento por este diseño.

## Onboarding
Owner/fiscal.configure + MFA -> capturar razón social, RNC/cédula aplicable, dirección, establecimiento y contacto, timezone DOP -> validar identidad fiscal mediante servicio permitido/PSFE (no scraping, no asumir una API pública específica) -> seleccionar proveedor y env DEV/sandbox, certificación o producción -> afiliación y autorización de contribuyente según PSFE/DGII -> firmante/consentimiento gestionados por proveedor -> credencial API cifrada, verificar capacidades/tipos -> realizar test set -> registrar status/fecha/autorización, aprobar ambiente por rol -> activar flag fiscal por entidad y store. No emitir producción desde sandbox. 
Estados: UNCONFIGURED, PENDING_ONBOARDING, SANDBOX, CERTIFICATION, PROD_PENDING, ACTIVE, SUSPENDED, ERROR. Expiración/revocación creds y autorización bloquean nueva emisión; reconsulta/conciliación permitida según permisos. Facturación puede habilitarse por plan, pero flag no sustituye autorización.

## Tipos y reglas
| Tipo | Concepto | Prioridad |
|---|---|---|
| E31 | Crédito fiscal electrónica | comercial inicial sujeto cert |
| E32 | Consumo electrónica | comercial inicial sujeto cert |
| E33 | Nota débito electrónica | según alcance certificado |
| E34 | Nota crédito electrónica | comercial inicial sujeto cert |
| E41/E43/E44/E45/E46/E47 | Compras, gastos menores, regímenes especiales, gubernamental, exportaciones, pagos al exterior | posterior o exigencia certificación |

E32 por debajo de RD$250,000 tiene flujo RFCE; probar threshold < y = utilizando reglas vigentes. E31 comprador válido y uso fiscal; notas E33/E34 referencian documento original y motivo según normativa, no borrar original ni combinar devoluciones financieras y fiscales sin validación. Momento de emisión depende operación/reglas; pago recibido no es regla universal. ITBIS por categoría/tipo/tasa efectiva, exento/gravado y retenciones según normativa; evitar tasa única global. Monetary decimals, redondeos y moneda acordes XSD/proveedor, checksum e inmutabilidad. No fabricar estructuras XML, códigos, NCF, QR, security code ni estados: obtener XSD/guía vigente y mapping oficial proveedor, validar fixtures y certificación. 
Secuencias: una sola autoridad por emisor/tipo/env; si PSFE asigna e-NCF no asignar localmente otra secuencia. Si autorizado asignar local, lock row en PostgreSQL, rango/vigencia y no overlap; unique (issuer, env, encf), no Redis, no reutilizar números automáticamente tras rechazos/timeouts; aplicar procedimiento legal/proveedor. Ambiente prod distinto de test. 
Envío y recepción/aprobación comercial, otros tipos, anulaciones/contingencias son parte de requisitos regulatorios según modalidad; no declararlos fuera si certificación los exige. Contratar PSFE que cubra capacidades obligatorias aun si UI inicial sólo E31/E32/E34.

## Flujo operativo
1) Evento de operación facturable autorizado (no sólo pago) -> validate issuer/customer/tipo/reglas/impuestos y snapshot fiscal, source_ref unique.
2) Persistir DRAFT/QUEUED y outbox en misma transacción, determinar idempotency key durable por evento/tipo/issuer. Paso de numbering según autoridad.
3) Worker construye request según provider (JSON o XML), valida XSD si aplica, envía por API cifrada; PSFE genera/firma/envía o recibe XML conforme contrato. Guarda external_ref/TrackID y evidencia hash. No llamada externa dentro SQL tx.
4) Resultado pending -> poll o callback verificado; normalizar códigos sin perder estado original. Estados SENT, PENDING, ACCEPTED, ACCEPTED_CONDITIONAL, REJECTED, CONTINGENCY, NEEDS_REVIEW. Si timeout ambiguo, consultar por referencia antes de retry. Rechazo requiere revisar motivo y procedimiento fiscal; no auto-reemitir con nuevo número.
5) Cuando permitido, obtener XML firmado, respuesta, RFCE si aplica y representación impresa (RI) con QR/código seguridad según estándar real. Mantener artefactos privados R2, hash, metadata, auditoría, descarga autorizada/entrega por canal permitido. RI no sustituye XML y no fabricar aceptación. Mensaje al cliente corresponde a estado real.
6) Notas/reversa: evento refund no es e-CF por sí mismo; operador fiscal verifica motivo/referencia original y límites; genera nota autorizada nueva y preserva relación. 
7) Durante indisponibilidad: contingencia según reglas DGII/PSFE, cola durable, alerta, reconciliar tras retorno. No prometer emisión aprobada en offline. Retención legal y exportabilidad con proveedor; restore/integrity test.

## Direct adapter futuro (especificación, no habilitado)
DGII provee REST XML, autenticación por semilla firmada con certificado y token temporal (aprox. una hora según docs actuales), recepción e-CF/RFCE, consulta resultado por TrackID, consulta estado/directorio, anulación y aprobación comercial. Consultar URLs reales para precertificación/certificación/producción y versión oficial. Firma XMLDSig con librería/servicio aprobado, canonicalización y validación oficial; nunca implementar criptografía manual. El servicio de firma externo autorizado conserva clave; token DGII por issuer+env, TTL safety, singleflight refresh, no log. Direct adapter sólo tras cert y modelo de firma validado.
```rust
// Contrato conceptual, no SDK oficial.
trait FiscalProvider {
    async fn issuer_status(&self, ctx: &FiscalContext) -> Result<IssuerStatus, FiscalError>;
    async fn submit(&self, ctx: &FiscalContext, doc: FiscalSnapshot)
      -> Result<SubmissionRef, FiscalError>;
    async fn status(&self, ctx: &FiscalContext, reference: SubmissionRef)
      -> Result<FiscalObservation, FiscalError>;
    async fn artifacts(&self, ctx: &FiscalContext, reference: SubmissionRef)
      -> Result<FiscalArtifacts, FiscalError>;
}
```
Capability-specific methods receipt, commercial approval, RFCE, note/cancel, reconciliation. Integración seleccionada no conocida en momento de este documento. Guardar payload/schemas de sandbox con datos ficticios; nunca inferir formato por ejemplo de terceros.
## Gate P08
Contrato PSFE y verificación oficial, asesor fiscal, RNC de prueba y escenarios oficiales, E31/E32 thresholds/E34, tasas mixtas y exento, decimal, unique sequences con concurrente, duplicate/replay, timeout ambiguous, recepción/approval según alcance, signature and XML/RI validación, exportación/restore, estado no aprobado = visible como no aprobado. Pilot authorized only. Documentar quién firma, cuándo y con qué autorización, política de retención y soporte. Sin gate, fiscal disabled en producción; no etiquetar factura de ejemplo como e-CF.
