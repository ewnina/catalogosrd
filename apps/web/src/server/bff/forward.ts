// BFF: reenvía peticiones del navegador a la API Rust de forma controlada.
// No contiene reglas de negocio. Principios:
//  - allowlist de rutas y métodos (deny-by-default);
//  - solo se reenvían cabeceras de una lista permitida: cualquier X-Tenant-ID / X-User-ID / X-Role
//    / Authorization / X-Forwarded-* del cliente se descarta;
//  - destino fijo (INTERNAL_API_URL): nunca se construye el host desde la petición;
//  - sin seguir redirecciones, con timeout y límite de cuerpo.
import type { Rule } from "./allowlist";
import { problem } from "./problem";

export interface BffOptions {
  upstream: string;
  rules: readonly Rule[];
  fetchImpl?: typeof fetch;
  timeoutMs?: number;
  maxBodyBytes?: number;
  newRequestId?: () => string;
}

const REQUEST_HEADERS = [
  "accept",
  "accept-language",
  "content-type",
  "cookie",
  "idempotency-key",
  "if-match",
  "if-none-match",
  "origin",
  "user-agent",
  "x-csrf-token",
] as const;

const RESPONSE_HEADERS = ["content-type", "etag", "retry-after", "content-language"] as const;

const BODYLESS_STATUS = new Set([101, 204, 205, 304]);
const METHODS_WITH_BODY = new Set(["POST", "PUT", "PATCH", "DELETE"]);
const MAX_QUERY_LENGTH = 4096;
const MAX_SEGMENT_LENGTH = 200;
const MAX_SEGMENTS = 20;

class BodyTooLarge extends Error {}

/** Un segmento de ruta es seguro si no puede alterar la ruta ni el destino. */
export function isSafeSegment(segment: string): boolean {
  if (segment === "" || segment === "." || segment === ".." || segment.length > MAX_SEGMENT_LENGTH) return false;
  for (const ch of segment) {
    const code = ch.codePointAt(0) ?? 0;
    if (code < 0x20 || code === 0x7f) return false; // controles y NUL
    if (ch === "/" || ch === "\\" || ch === "%" || ch === "?" || ch === "#") return false;
  }
  return true;
}

export async function forward(
  request: Request,
  segments: readonly string[],
  options: BffOptions,
): Promise<Response> {
  const requestId = (options.newRequestId ?? (() => crypto.randomUUID()))();
  const method = request.method.toUpperCase();

  if (segments.length === 0 || segments.length > MAX_SEGMENTS || !segments.every(isSafeSegment)) {
    return problem(400, "bad-request", "BAD_REQUEST", "Solicitud inválida", requestId);
  }
  const path = `/api/v1/${segments.map(encodeURIComponent).join("/")}`;

  const matching = options.rules.filter((r) => r.pattern.test(path));
  if (matching.length === 0) {
    return problem(404, "not-found", "NOT_FOUND", "Recurso no encontrado", requestId);
  }
  const allowed = new Set(matching.flatMap((r) => r.methods.map((m) => m.toUpperCase())));
  if (!allowed.has(method)) {
    return problem(405, "method-not-allowed", "METHOD_NOT_ALLOWED", "Método no permitido", requestId, {
      allow: [...allowed].join(", "),
    });
  }

  const search = new URL(request.url).search;
  if (search.length > MAX_QUERY_LENGTH) {
    return problem(414, "uri-too-long", "URI_TOO_LONG", "URL demasiado larga", requestId);
  }

  const maxBody = options.maxBodyBytes ?? 1_048_576;
  const declared = Number(request.headers.get("content-length") ?? "0");
  if (Number.isFinite(declared) && declared > maxBody) {
    return problem(413, "payload-too-large", "PAYLOAD_TOO_LARGE", "Cuerpo demasiado grande", requestId);
  }

  const headers = new Headers();
  for (const name of REQUEST_HEADERS) {
    const value = request.headers.get(name);
    if (value !== null) headers.set(name, value);
  }
  headers.set("x-request-id", requestId); // nunca el del cliente

  let tooLarge = false;
  let body: ReadableStream<Uint8Array> | undefined;
  if (METHODS_WITH_BODY.has(method) && request.body) {
    let seen = 0;
    body = request.body.pipeThrough(
      new TransformStream<Uint8Array, Uint8Array>({
        transform(chunk, controller) {
          seen += chunk.byteLength;
          if (seen > maxBody) {
            tooLarge = true;
            controller.error(new BodyTooLarge());
          } else {
            controller.enqueue(chunk);
          }
        },
      }),
    );
  }

  const target = `${options.upstream}${path}${search}`;
  const doFetch = options.fetchImpl ?? fetch;
  let upstream: Response;
  try {
    upstream = await doFetch(target, {
      method,
      headers,
      body,
      redirect: "manual",
      cache: "no-store",
      signal: AbortSignal.timeout(options.timeoutMs ?? 15_000),
      // Requerido por Node al enviar un ReadableStream como cuerpo.
      ...(body ? { duplex: "half" } : {}),
    } as RequestInit);
  } catch (error) {
    if (tooLarge) return problem(413, "payload-too-large", "PAYLOAD_TOO_LARGE", "Cuerpo demasiado grande", requestId);
    if (error instanceof DOMException && error.name === "TimeoutError") {
      return problem(504, "upstream-timeout", "UPSTREAM_TIMEOUT", "La API no respondió a tiempo", requestId);
    }
    return problem(502, "upstream-unavailable", "UPSTREAM_UNAVAILABLE", "La API no está disponible", requestId);
  }

  // La API no redirige: una 3xx es inesperada y su Location no debe llegar al navegador.
  if (upstream.status >= 300 && upstream.status < 400 && upstream.status !== 304) {
    return problem(502, "upstream-invalid", "UPSTREAM_INVALID", "Respuesta inválida de la API", requestId);
  }

  const out = new Headers();
  for (const name of RESPONSE_HEADERS) {
    const value = upstream.headers.get(name);
    if (value !== null) out.set(name, value);
  }
  for (const cookie of upstream.headers.getSetCookie()) out.append("set-cookie", cookie);
  out.set("x-request-id", upstream.headers.get("x-request-id") ?? requestId);
  out.set("cache-control", "no-store");
  out.set("x-content-type-options", "nosniff");

  return new Response(BODYLESS_STATUS.has(upstream.status) ? null : upstream.body, {
    status: upstream.status,
    headers: out,
  });
}
