// Errores del BFF con la misma forma RFC 9457 que la API (application/problem+json).

const BASE = "https://example.invalid/problems"; // provisional hasta resolver D01 (dominio)

export function problem(
  status: number,
  slug: string,
  code: string,
  title: string,
  requestId?: string,
  extraHeaders?: Record<string, string>,
): Response {
  const body = { type: `${BASE}/${slug}`, title, status, code, ...(requestId ? { request_id: requestId } : {}) };
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "content-type": "application/problem+json",
      "cache-control": "no-store",
      "x-content-type-options": "nosniff",
      ...(requestId ? { "x-request-id": requestId } : {}),
      ...extraHeaders,
    },
  });
}
