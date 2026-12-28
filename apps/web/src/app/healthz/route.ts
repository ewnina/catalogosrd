// Liveness del web: sin dependencias, para que un fallo de la API no reinicie el web.
export const dynamic = "force-dynamic";

export function GET() {
  return Response.json({ status: "ok" }, { headers: { "cache-control": "no-store" } });
}
