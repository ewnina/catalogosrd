// Cliente tipado hacia la API interna (solo servidor). El tipo `paths` sale del OpenAPI generado.
import createClient from "openapi-fetch";
import type { paths } from "@catalog/api-client";
import { upstreamUrl } from "./env";

export function apiClient(fetchImpl?: typeof fetch) {
  return createClient<paths>({
    baseUrl: upstreamUrl(),
    ...(fetchImpl ? { fetch: fetchImpl } : {}),
  });
}

/** Comprueba que la API responde (liveness). Nunca lanza: devuelve true/false. */
export async function apiIsAlive(fetchImpl?: typeof fetch): Promise<boolean> {
  try {
    const { response } = await apiClient(fetchImpl).GET("/health/live", {
      signal: AbortSignal.timeout(2000),
    });
    return response.ok;
  } catch {
    return false;
  }
}
