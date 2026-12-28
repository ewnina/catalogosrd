// Configuración solo de servidor. Nada de esto usa el prefijo NEXT_PUBLIC (no llega al navegador).

/** URL base de la API interna (red privada). Debe ser http(s), sin credenciales ni ruta. */
export function upstreamUrl(env: Record<string, string | undefined> = process.env): string {
  const raw = env.INTERNAL_API_URL;
  if (!raw) throw new Error("Falta INTERNAL_API_URL");
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    throw new Error("INTERNAL_API_URL no es una URL válida");
  }
  if (url.protocol !== "http:" && url.protocol !== "https:") {
    throw new Error("INTERNAL_API_URL debe ser http o https");
  }
  if (url.username || url.password) {
    throw new Error("INTERNAL_API_URL no debe incluir credenciales");
  }
  if ((url.pathname !== "/" && url.pathname !== "") || url.search || url.hash) {
    throw new Error("INTERNAL_API_URL debe ser solo origen (sin ruta ni query)");
  }
  return url.origin;
}
