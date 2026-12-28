# 11 — Comercio, stock, pagos y conciliación

## Modelo comercial
Cada tienda recibe sus fondos directamente bajo su propio contrato de comercio adquirente. SaaS no es custodio, split settlement, adquirente ni merchant of record de las ventas de terceros. Suscripciones de la plataforma en dominio billing separado. No checkout entre múltiples tenants. Confirmar en términos qué empresa factura, entrega, reembolsa y responde disputas. Pasarelas iniciales RD: AZUL, CardNET, enlace preexistente por pedido, transferencia y contra entrega. PayPal según disponibilidad local; Stripe Payments no está confirmado para comercios RD directamente, no asumir Connect. Modelos de marketplace futuros requieren ADR, acuerdos y revisión regulatoria.

## Alta autoservicio
Owner payments.configure + MFA step-up -> elegir proveedor/modo y ambiente -> afiliación individual (RNC/cuenta bancaria provistos al adquirente, no recolectar más de necesario) -> credenciales entregadas o OAuth oficial si disponible -> enmascarar/cifrar KMS -> validar sandbox y comercio autorizado -> certification/approval -> activar producción explícitamente. Probar si mismo SaaS tiene certificación reutilizable o por comercio; acuerdo escrito. No pedir contraseñas de banca ni captura PAN/CVV. Link mode: tienda genera enlace del proveedor con monto/orden específico; almacenar URL sólo allowlist de dominios y datos de orden, sin sustituir merchant; confirmación manual salvo API verificable. No asumir webhooks.
Configuración states DISABLED/TEST_PENDING/TEST_VALIDATED/PROD_PENDING/ACTIVE/SUSPENDED. Separar payment method eligibility, store/tenant, currency, checkout.
AZUL Payment Page usa MerchantId, nombre, CurrencyCode, OrderNumber, Amount, ITBIS, URLs y AuthHash según manual vigente; AuthKey sólo backend. Generar request y validar response HMAC exacto según documentación y confirmar resultado/correspondencia. No copiar fórmula de ejemplo como production sin versión certificada. CardNET Botón de Pago redirección a pantalla segura; implementar parámetros/verificación específicos de su documentación. En ambos, no considerar retorno/navegador como prueba aislada de identidad ni aprobación; si el proveedor no ofrece webhook, formulario/return validado y consulta/conciliación según contrato. HTTPS y allowlist endpoints; secret per tenant.

## Pedido y disponibilidad
Quote desde productos vivos, cantidad y variante, precio actual, descuentos, impuestos categoría aplicable y entrega; no confiar en total del browser ni snapshot viejo. Snapshot de datos comerciales items/precios/tax/ moneda y tienda. Prioridad pickup/delivery, fees configurados. Contacto invitado mínimo; token de tracking opaco hash y control acceso; no enviar PII por URLs mínimas. Catálogo no stock tracking permite solicitud/cotización; online checkout sólo si tienda acepta disponibilidad definida.
Order business lifecycle: PENDING_CONFIRMATION -> CONFIRMED -> PREPARING -> READY / DISPATCHED -> DELIVERED; CANCELLED según reglas; payment state separado. Quote expira y puede recalcular informando cambios. Para TRACKED, lock filas inventario en orden consistente, validar on_hand-reserved >= qty, reservar y crear order dentro misma transaction; timeout job libera sólo si no pago confirmado y transición legal. Pago tardío tras expiración no crea stock negativo: NEEDS_REVIEW y resolución/refund autorizada. Entrega descuenta reserva y saldo una vez; devoluciones ajustan movimiento auditado. Concurrencia test último SKU.
Payment state: CREATED/REDIRECTED/PENDING -> AUTHORIZED (si soporta hold) -> CAPTURED/FAILED/DECLINED/CANCELED/EXPIRED/NEEDS_REVIEW; REFUND_PENDING/PARTIAL_REFUND/REFUNDED, dispute por separado. PAID sólo confirmación verificable de captura/settled según contrato. Transferencia: usuario carga referencia/evidencia privada, operador verifica banco y confirma con audit; contra entrega se confirma tras cobro real. No auto-confirmar por captura de pantalla.
Calcular decimales exactos, redondeo especificado fiscalmente; provider adapter calcula minor units con comprobación rango, no float; currency match. Refund suma <= net captured bajo lock; parcial si contrato y reglas permiten, nota crédito fiscal independiente. No tocar fondos de otra tienda.

## Flujo tarjeta alojada
1) POST order idempotente + reserva si aplica -> intent con ID/ref y cantidad final.
2) Resolver tenant/merchant/connection ACTIVE según configuración autorizada. Adapter retorna sesión URL allowlist o form POST firmado y no datos de tarjeta. Redirigir browser HTTPS; registro request.
3) Provider callback vuelve a ruta pública específica de conexión aleatoria/route. Backend valida signature/hash/timestamp según contrato, correlación con intent, provider account, amount/currency/reference; if uncertain consulta provider usando credenciales de la misma tienda. Registrar event hash/id ID unique, estado y respuesta redacted; responder rápidamente con estado local y procesar outbox.
4) Events duplicate/out-of-order no retroceden state; DB transacción lock + unique external ref + idempotency. Si capture, actualizar intent/order payment y outbox para operación fiscal según reglas (no asumir fecha fiscal = pago), enviar notificación. 
5) Reconciliation worker: comparar provider report/lookup de período con intent y transactions; manejar pending, duplicidad, diferencias, refunds/disputes y liquidación por separado. Cola discrepancias owner. Reportes por tienda; no mostrar fondos de otras.
6) Si timeout ambiguo no crear nueva transacción sin verify o idempotency. Si proveedor no soporta lookup, manual review. 
Secrets: keys/certs mTLS (si exigidos por pasarela) via secret manager, cifrado por tenant y política rotación; nunca props públicas.

## Adaptadores de dominio
```rust
// Pseudocontrato, no implementación de SDK.
#[async_trait::async_trait]
trait PaymentProvider {
    async fn create_checkout(&self, ctx: &MerchantContext, req: CheckoutRequest)
        -> Result<HostedCheckout, ProviderError>;
    async fn verify_event(&self, ctx: &MerchantContext, raw: VerifiedInput)
        -> Result<PaymentObservation, ProviderError>;
    async fn reconcile(&self, ctx: &MerchantContext, request: ReconcileRequest)
        -> Result<PaymentObservation, ProviderError>;
}
```
Refund/capture/void traits capability-specific. Payment application validates context, idempotency and machine; adapters don't mutate order directly. Decouple from fiscal and SaaS subscription. VerifyEvent naming raw input means original bytes/headers/query, signature not assumed verified until adapter check.
## Gates
Sandbox per provider, signed return/webhook with bad signature, cross-account, changed amount, dup, timeout, canceled/reserved late, refund partial overflow, reconciliation mismatch, merchant onboarding and rotation. Confirm PCI DSS scope with acquiring provider/assessor even hosted redirect; no assert compliance. Production switch controlled, no capture live until provider approved and merchant explicitly enabled. Docs/17 official references.
