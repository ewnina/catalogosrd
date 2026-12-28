// Comprueba el camino web → API (AT-01). 503 si la API interna no responde.
import { apiIsAlive } from "@/server/api-client";

export const dynamic = "force-dynamic";

export async function GET() {
  const upstream = await apiIsAlive();
  return Response.json(
    { status: upstream ? "ok" : "degraded", upstream: upstream ? "ok" : "fail" },
    { status: upstream ? 200 : 503, headers: { "cache-control": "no-store" } },
  );
}
