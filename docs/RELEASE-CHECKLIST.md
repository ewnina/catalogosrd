# Checklist por release (P00-05)

Plantilla para `docs/15` (Definition of Done), `docs/18` (go/no-go) y `phases/P09`. Se copia por release a `docs/releases/RN-AAAA-MM-DD.md` y se completa con evidencia. **Un check sin evidencia (comando, salida, enlace, fecha) es no completado.** Marcar [x] solo con evidencia adjunta. Producción solo con autorización explícita del responsable.

## Datos de la release
Release: R_ · Versión/commit: _ · Ambiente: _ · Fecha: _ · Responsable: _ · Aprobador: _

## A. Comunes a toda release
- [ ] Alcance y feature flags congelados; flags de terceros no listos en `false`
- [ ] Requisitos FR y AT aplicables revisados; riesgos conocidos listados
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (resultado real)
- [ ] `cargo audit` y `cargo deny check` sin críticas/altas sin tratamiento aprobado
- [ ] `npm ci`, `npm run lint`, `npm run typecheck`, `npm test`, `npm run build`, `npm run test:e2e`
- [ ] Lockfiles fijados; build reproducible; sin secretos (escaneo)
- [ ] Migraciones desde BD vacía y upgrade con datos; runner dedicado; plan de rollback o forward-fix
- [ ] RLS comprobada con el rol real de runtime (no superusuario, sin BYPASSRLS): AT-04, AT-05
- [ ] Pruebas de autorización negativas y RBAC: AT-06
- [ ] OpenAPI validada y cliente TS sin diff inesperado
- [ ] Logs sin secretos/PII; auditoría append-only: AT-30
- [ ] Accesibilidad y UX responsive (360/768/1440, teclado, contraste): AT-29
- [ ] Resiliencia: crash de worker, Redis caído, timeout externo: AT-25
- [ ] Documentación, README, `.env.example` (solo placeholders) y ADR actualizados
- [ ] `docs/IMPLEMENTATION-STATUS.md` actualizado con comandos y resultados reales
- [ ] Datos de prueba ficticios; ninguna prueba cobra, publica o emite de verdad
- [ ] Rollback/contingencia definida y probada en UAT
- [ ] Monitoreo y alertas configurados; runbooks revisados
- [ ] Soporte e incidentes: responsables y canal definidos (D08)

## B. Gate de producción (si despliega a PROD)
- [ ] Aprobación escrita para PROD (fecha, aprobador, evidencia)
- [ ] Decisiones bloqueantes cerradas: D01, D04, D05, D09 (+ las de la release)
- [ ] PG y Redis sin exposición pública; buckets, llaves y callbacks separados por ambiente
- [ ] DNS/WAF/HTTPS autorizados (sin cambios de DNS sin autorización)
- [ ] Backup restaurado en entorno aislado; RPO/RTO medidos (AT-27); R2 verificado por checksum
- [ ] Prueba de carga con objetivos de docs/01 medidos (AT-26)
- [ ] Pentest independiente con alcance aprobado; críticos/altos resueltos
- [ ] Términos, privacidad y consentimiento revisados por asesor legal
- [ ] Smoke post-despliegue y monitoreo 24–48 h; triage de incidencias

## C. R1 Beta catálogo (P00–P05 + mini-gate P09)
- [ ] FR-01–07, FR-13, FR-15 completos; AT-03–14 pasados
- [ ] AT-31–36: calidad de imagen con corpus y revisión visual, pipeline acotado, aislamiento de bibliotecas, reutilización, onboarding, revocación con caché caliente y Redis caído
- [ ] Derechos de imágenes compartidas verificados (D13) o colección real aplazada con fixtures
- [ ] Presupuesto y retención aprobados (docs/19 gate R1)
- [ ] Piloto con 2 tiendas de perfiles distintos validado con el negocio
- [ ] Sin draft ni dato de otro tenant en público (AT-10); QR/WhatsApp sin PII (AT-11)
- [ ] Límites de plan concurrentes y superadmin sin bypass (AT-13)
- [ ] Facturación de las tiendas por medio autorizado mientras e-CF esté deshabilitado

## D. R2 Marketing (P06)
- [ ] Meta sandbox/mock verde: AT-15, 16, 17
- [ ] App Review aprobada (enlace/fecha/alcance) antes de live; tokens cifrados; revocación cancela jobs
- [ ] Derechos de cada asset validados al generar y antes de enviar
- [ ] Publicar solo contenido preparado y consentido; sin scraping ni automatización de login
- [ ] Flag live explícito por tenant; AT-28

## E. R3 Comercio (P07)
- [ ] Afiliación por comercio y alcance PCI documentados; checkout alojado; sin PAN/CVV
- [ ] AT-18–21; validación de monto, moneda, comerciante, referencia y estado; webhooks idempotentes
- [ ] Conciliación y reembolsos acotados; stock sin sobreventa (AT-19)
- [ ] Objetivos RPO/RTO más estrictos definidos y ensayados
- [ ] Contrato y soporte de reembolsos definidos (D08); flag live explícito (AT-28)

## F. R4 Fiscal (P08)
- [ ] PSFE y emisor autorizados (acreditación verificada); sin custodia de certificados de tenant
- [ ] Set de certificación y XSD del proveedor validados; sin XML/tasas inventados
- [ ] AT-22–24; secuencia única, idempotencia y reconciliación
- [ ] Retención legal y exportabilidad definidas por asesor (D09, D11, D12)
- [ ] Emisión solo en el ambiente autorizado; flag por RNC

## G. R5 Escala (P10)
- [ ] Métricas y SLO que justifican el cambio; ADR por cambio con medición antes/después
- [ ] Tests de aislamiento de tenant preservados tras el cambio
