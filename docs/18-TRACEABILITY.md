# 18 — Trazabilidad de requerimientos y gates

| Req / objetivo | Módulo y especificación | Fase | Prueba mínima |
|---|---|---|---|
| FR-01 identidad | 04/05/06 | P02 | AT-03,06,30 |
| FR-02 multitenancy | 03/04/05 | P02 | AT-04,05,06 |
| FR-03 catálogo genérico | 03/06/08 | P03 | AT-07 |
| FR-04 media/Excel | 08 | P03 | AT-08,09 |
| FR-05 publicar versiones | 03/08/09 | P03/P04 | AT-10,12 |
| FR-06 público/QR/WhatsApp | 06/07/08 | P04 | AT-10,11,29 |
| FR-07 SaaS límites/analytics | 13 | P05 | AT-13,14,30 |
| FR-08 Instagram | 10 | P06 | AT-15,16,17,28 |
| FR-09 pedidos/stock | 11 | P07 | AT-18,19 |
| FR-10 pagos por comercio | 11 | P07 | AT-20,21,28 |
| FR-11 DGII | 12 | P08 | AT-22,23,24,28 |
| FR-12 SaaS billing | 13/12 | P05/P08/P10 | AT-13,21,24 |
| FR-13 seguridad/operación | 04/09/14/16 | P01–P09 | AT-01,02,04,05,12,25–30 |
| FR-14 escala | 02/14/15 | P10 | AT-26,27,28 |
| FR-15 optimización/biblioteca | 03/04/05/06/07/08/09/14/19 | P03–P05/P09 | AT-31–36 |

## Riesgos principales y aceptación
| Riesgo | Mitigación | Gate |
|---|---|---|
| Fuga datos tenant | RLS + ownership + FK + tests runtime roles, public projection | P02/P04/P09 |
| Redis caído | PG durable, fail closed auth/rate, fallback acotado | P01/P04/P09 |
| Publicación stale | versioned snapshot, active pointer, purge TTL, revoke media | P04 |
| Plan cuota excedida | contador durable concurrente, flags | P05 |
| Meta rechazo o token revocado | descarga manual, App Review, scope | P06 |
| Pago doble/fraude | signature + account/amount/currency, idempotencia/recon, hosted checkout | P07 |
| PSFE no autorizado / certificado custodia | consultar acreditación, no claves privadas, modelo legal | P08 |
| Duplicado secuencia/e-CF | única autoridad, DB lock, immutable/idempotent, reconcile | P08 |
| Calidad degradada / codecs abusivos | originals privados, perfiles adaptativos, benchmark, límites CPU/memoria y revisión | P03/P09 |
| Fotos privadas expuestas o derechos retirados | G aprobada aislada, T RLS, rights/canal, retiro transaccional y purge | P03/P04/P05/P09 |
| Asociación producto incorrecta | GTIN/presentación y confirmación, nunca match ambiguo auto | P03/P05 |
| Pérdida DB/R2 | backup/restore/HA según gate | P09 |
| Costos por tenant | cuotas, monitoreo, negociar proveedor, medir antes de escalar | P05/P09 |
| Cambios de API y normativa | adapters y version pin, sources y revisión periódica, flags off | P06–P10 |

## Go/No-go por release
Catálogo: FR01–07, FR13 y FR15 necesarias completas y P09 gate proporcional. Social: Meta sandbox + approvals antes live. Commerce: afiliación por merchant, PCI scope, pruebas y reconciliación antes live. Fiscal: PSFE y emisor autorizados, set certification, firma/retención legal antes live. Sin evidencia no se marca VERIFIED. Revisar esta matriz cada release.
