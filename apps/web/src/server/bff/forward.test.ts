import { describe, expect, it, vi } from "vitest";
import type { Rule } from "./allowlist";
import { forward, isSafeSegment } from "./forward";

const UPSTREAM = "http://api.internal:8080";
const RULES: Rule[] = [
  { methods: ["GET"], pattern: /^\/api\/v1\/things$/ },
  { methods: ["GET", "PATCH"], pattern: /^\/api\/v1\/things\/[^/]+$/ },
  { methods: ["POST"], pattern: /^\/api\/v1\/uploads$/ },
];
const ID = "11111111-2222-4333-8444-555555555555";

type FetchArgs = [string, RequestInit & { duplex?: string }];
function fakeFetch(res: () => Response | Promise<Response> = () => Response.json({ ok: true })) {
  const fn = vi.fn(async (...args: FetchArgs) => {
    void args;
    return res();
  });
  return fn;
}
const opts = (fetchImpl: typeof fetch, extra = {}) => ({
  upstream: UPSTREAM,
  rules: RULES,
  fetchImpl,
  newRequestId: () => ID,
  ...extra,
});
const req = (path: string, init: RequestInit = {}) => new Request(`http://web.test${path}`, init);
const lastCall = (f: ReturnType<typeof fakeFetch>) => f.mock.calls.at(-1) as unknown as FetchArgs;

describe("allowlist (deny-by-default)", () => {
  it("rechaza rutas no listadas sin llamar a la API", async () => {
    const f = fakeFetch();
    const res = await forward(req("/api/v1/secret"), ["secret"], opts(f as unknown as typeof fetch));
    expect(res.status).toBe(404);
    expect(res.headers.get("content-type")).toBe("application/problem+json");
    expect(f).not.toHaveBeenCalled();
  });

  it("una lista vacía no deja pasar nada", async () => {
    const f = fakeFetch();
    const res = await forward(req("/api/v1/things"), ["things"], opts(f as unknown as typeof fetch, { rules: [] }));
    expect(res.status).toBe(404);
    expect(f).not.toHaveBeenCalled();
  });

  it("no expone las rutas de salud internas", async () => {
    const f = fakeFetch();
    const res = await forward(req("/api/v1/health/ready"), ["health", "ready"], opts(f as unknown as typeof fetch));
    expect(res.status).toBe(404);
    expect(f).not.toHaveBeenCalled();
  });

  it("método no permitido => 405 con Allow", async () => {
    const f = fakeFetch();
    const res = await forward(req("/api/v1/things", { method: "DELETE" }), ["things"], opts(f as unknown as typeof fetch));
    expect(res.status).toBe(405);
    expect(res.headers.get("allow")).toBe("GET");
    expect(f).not.toHaveBeenCalled();
  });

  it("los patrones anclados no admiten prefijos ni sufijos", async () => {
    const f = fakeFetch();
    for (const segs of [["things", "a", "b"], ["x", "things"], ["things-extra"]]) {
      const res = await forward(req("/api/v1/" + segs.join("/")), segs, opts(f as unknown as typeof fetch));
      expect(res.status, segs.join("/")).toBe(404);
    }
    expect(f).not.toHaveBeenCalled();
  });
});

describe("normalización de rutas", () => {
  it.each([[".."], ["."], [""], ["a/b"], ["a\\b"], ["%2e%2e"], ["a%2fb"], ["a?x=1"], ["a#b"], ["a\0b"], ["a\nb"]])(
    "segmento inseguro %j => 400",
    async (seg) => {
      expect(isSafeSegment(seg)).toBe(false);
      const f = fakeFetch();
      const res = await forward(req("/api/v1/things"), ["things", seg], opts(f as unknown as typeof fetch));
      expect(res.status).toBe(400);
      expect(f).not.toHaveBeenCalled();
    },
  );

  it("sin segmentos o con demasiados => 400", async () => {
    const f = fakeFetch();
    expect((await forward(req("/api/v1/"), [], opts(f as unknown as typeof fetch))).status).toBe(400);
    expect((await forward(req("/x"), Array(25).fill("a"), opts(f as unknown as typeof fetch))).status).toBe(400);
  });

  it("el destino siempre es el origen fijo, aunque el segmento parezca un host", async () => {
    const f = fakeFetch();
    for (const seg of ["evil.com", "@evil.com", "user:pw@evil.com", "a:b"]) {
      await forward(req("/api/v1/things"), ["things", seg], opts(f as unknown as typeof fetch));
      const url = new URL(lastCall(f)[0]);
      expect(url.origin).toBe(UPSTREAM);
      expect(url.pathname.startsWith("/api/v1/things/")).toBe(true);
    }
  });

  it("reenvía la query intacta y rechaza queries enormes", async () => {
    const f = fakeFetch();
    await forward(req("/api/v1/things?limit=25&sort=name"), ["things"], opts(f as unknown as typeof fetch));
    expect(lastCall(f)[0]).toBe(`${UPSTREAM}/api/v1/things?limit=25&sort=name`);
    const big = await forward(req("/api/v1/things?q=" + "a".repeat(5000)), ["things"], opts(f as unknown as typeof fetch));
    expect(big.status).toBe(414);
  });
});

describe("cabeceras de petición (allowlist)", () => {
  it("descarta identidad/tenant/rol y reenvíos del cliente; conserva las permitidas", async () => {
    const f = fakeFetch();
    const headers = new Headers({
      "x-tenant-id": "tenant-b",
      "x-user-id": "admin",
      "x-role": "owner",
      authorization: "Bearer token",
      "x-forwarded-for": "6.6.6.6",
      "x-forwarded-host": "evil.test",
      host: "evil.test",
      "x-request-id": "spoofed",
      "x-internal-debug": "1",
      cookie: "__Host-session=abc",
      "content-type": "application/json",
      "idempotency-key": "k-1",
      "x-csrf-token": "csrf",
      accept: "application/json",
      origin: "https://app.test",
    });
    await forward(req("/api/v1/things", { headers }), ["things"], opts(f as unknown as typeof fetch));
    const sent = new Headers(lastCall(f)[1].headers);
    for (const h of ["x-tenant-id", "x-user-id", "x-role", "authorization", "x-forwarded-for", "x-forwarded-host", "x-internal-debug"]) {
      expect(sent.has(h), h).toBe(false);
    }
    expect(sent.get("host")).toBeNull();
    expect(sent.get("x-request-id")).toBe(ID);
    expect(sent.get("cookie")).toBe("__Host-session=abc");
    expect(sent.get("idempotency-key")).toBe("k-1");
    expect(sent.get("x-csrf-token")).toBe("csrf");
    expect(sent.get("origin")).toBe("https://app.test");
  });

  it("no sigue redirecciones, no usa caché y aplica timeout", async () => {
    const f = fakeFetch();
    await forward(req("/api/v1/things"), ["things"], opts(f as unknown as typeof fetch));
    const init = lastCall(f)[1];
    expect(init.redirect).toBe("manual");
    expect(init.cache).toBe("no-store");
    expect(init.signal).toBeInstanceOf(AbortSignal);
  });
});

describe("respuesta", () => {
  it("solo pasa cabeceras permitidas, conserva todos los Set-Cookie y fuerza no-store", async () => {
    const upstream = new Response("{}", {
      status: 200,
      headers: [
        ["content-type", "application/json"],
        ["etag", '"v1"'],
        ["server", "axum/internal"],
        ["x-powered-by", "rust"],
        ["x-internal-trace", "secret"],
        ["cache-control", "public, max-age=999"],
        ["set-cookie", "__Host-session=a; Secure; HttpOnly"],
        ["set-cookie", "csrf=b; Secure"],
      ],
    });
    const f = fakeFetch(() => upstream);
    const res = await forward(req("/api/v1/things"), ["things"], opts(f as unknown as typeof fetch));
    expect(res.headers.get("server")).toBeNull();
    expect(res.headers.get("x-powered-by")).toBeNull();
    expect(res.headers.get("x-internal-trace")).toBeNull();
    expect(res.headers.get("cache-control")).toBe("no-store");
    expect(res.headers.get("etag")).toBe('"v1"');
    expect(res.headers.getSetCookie()).toHaveLength(2);
  });

  it("una redirección de la API no se reenvía (sin Location)", async () => {
    const f = fakeFetch(() => new Response(null, { status: 302, headers: { location: "https://evil.test" } }));
    const res = await forward(req("/api/v1/things"), ["things"], opts(f as unknown as typeof fetch));
    expect(res.status).toBe(502);
    expect(res.headers.get("location")).toBeNull();
  });

  it("204 y 304 se devuelven sin cuerpo", async () => {
    for (const status of [204, 304]) {
      const f = fakeFetch(() => new Response(null, { status }));
      const res = await forward(req("/api/v1/things"), ["things"], opts(f as unknown as typeof fetch));
      expect(res.status).toBe(status);
    }
  });

  it("propaga errores de la API tal cual (status y problem+json)", async () => {
    const f = fakeFetch(
      () => new Response('{"code":"NOT_FOUND"}', { status: 404, headers: { "content-type": "application/problem+json" } }),
    );
    const res = await forward(req("/api/v1/things/abc"), ["things", "abc"], opts(f as unknown as typeof fetch));
    expect(res.status).toBe(404);
    expect(await res.json()).toEqual({ code: "NOT_FOUND" });
  });

  it("API caída => 502 sin detalles; timeout => 504", async () => {
    const down = fakeFetch(() => {
      throw new TypeError("fetch failed: connect ECONNREFUSED 10.0.0.5:8080");
    });
    const r502 = await forward(req("/api/v1/things"), ["things"], opts(down as unknown as typeof fetch));
    expect(r502.status).toBe(502);
    const text = await r502.text();
    expect(text).not.toContain("10.0.0.5");
    expect(text).not.toContain("ECONNREFUSED");

    const slow = fakeFetch(() => {
      throw new DOMException("timed out", "TimeoutError");
    });
    const r504 = await forward(req("/api/v1/things"), ["things"], opts(slow as unknown as typeof fetch));
    expect(r504.status).toBe(504);
  });

  it("los errores propios llevan request_id y cabecera x-request-id", async () => {
    const f = fakeFetch();
    const res = await forward(req("/api/v1/nope"), ["nope"], opts(f as unknown as typeof fetch));
    expect((await res.json()).request_id).toBe(ID);
    expect(res.headers.get("x-request-id")).toBe(ID);
  });
});

describe("cuerpo", () => {
  it("Content-Length declarado sobre el límite => 413 sin llamar a la API", async () => {
    const f = fakeFetch();
    const res = await forward(
      req("/api/v1/uploads", { method: "POST", headers: { "content-length": "2048" }, body: "x" }),
      ["uploads"],
      opts(f as unknown as typeof fetch, { maxBodyBytes: 1024 }),
    );
    expect(res.status).toBe(413);
    expect(f).not.toHaveBeenCalled();
  });

  it("cuerpo en streaming que excede el límite => 413", async () => {
    // Consume el stream como lo haría fetch real y propaga el error.
    const f = vi.fn(async (...args: FetchArgs) => {
      const body = args[1].body as ReadableStream<Uint8Array>;
      const reader = body.getReader();
      for (;;) {
        const { done } = await reader.read();
        if (done) break;
      }
      return Response.json({});
    });
    const chunk = new Uint8Array(600);
    const body = new ReadableStream<Uint8Array>({
      start(c) {
        c.enqueue(chunk);
        c.enqueue(chunk);
        c.close();
      },
    });
    const res = await forward(
      new Request("http://web.test/api/v1/uploads", { method: "POST", body, duplex: "half" } as RequestInit),
      ["uploads"],
      opts(f as unknown as typeof fetch, { maxBodyBytes: 1000 }),
    );
    expect(res.status).toBe(413);
  });

  it("cuerpo dentro del límite se reenvía con duplex half", async () => {
    const f = fakeFetch();
    const res = await forward(
      req("/api/v1/uploads", { method: "POST", body: '{"a":1}', headers: { "content-type": "application/json" } }),
      ["uploads"],
      opts(f as unknown as typeof fetch),
    );
    expect(res.status).toBe(200);
    const init = lastCall(f)[1];
    expect(init.method).toBe("POST");
    expect(init.duplex).toBe("half");
    expect(init.body).toBeTruthy();
  });

  it("los GET no envían cuerpo", async () => {
    const f = fakeFetch();
    await forward(req("/api/v1/things"), ["things"], opts(f as unknown as typeof fetch));
    expect(lastCall(f)[1].body).toBeUndefined();
  });
});
