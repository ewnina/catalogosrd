// Guardia de NAVEGACIÓN (UX): redirige a /login si no hay cookie de sesión.
// NO es seguridad: la API revalida sesión, tenant y permisos en cada petición.

export const SESSION_COOKIE = "__Host-session";
const PROTECTED_PREFIXES = ["/app", "/platform"] as const;

export function isProtectedPath(pathname: string): boolean {
  return PROTECTED_PREFIXES.some((p) => pathname === p || pathname.startsWith(`${p}/`));
}

/** Devuelve la ruta a la que redirigir, o null si la navegación puede continuar. */
export function loginRedirect(pathname: string, hasSessionCookie: boolean): string | null {
  if (!isProtectedPath(pathname) || hasSessionCookie) return null;
  // `next` solo lleva rutas internas ya normalizadas, nunca URLs externas.
  const next = pathname.startsWith("/") && !pathname.startsWith("//") ? pathname : "/";
  return `/login?next=${encodeURIComponent(next)}`;
}
