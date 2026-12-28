import type { components, paths } from "./schema";

// Solo tipos: el cliente de ejecución lo crea cada consumidor (apps/web usa openapi-fetch).
export type { components, paths };

/** Error RFC 9457 que devuelve la API. */
export type Problem = components["schemas"]["Problem"];
