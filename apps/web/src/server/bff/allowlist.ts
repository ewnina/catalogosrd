// Allowlist de rutas de la API que el navegador puede alcanzar a través del BFF.
// Deny-by-default: lo que no está aquí no se reenvía. La autorización real vive en Rust.
//
// P01: ninguna ruta de negocio existe todavía, por lo que la lista está vacía. Cada fase añade
// aquí sus rutas EXACTAS (método + patrón anclado), junto con su prueba negativa.
// Los endpoints de salud son de red interna y no se exponen al navegador.

export interface Rule {
  /** Métodos HTTP permitidos para esta ruta. */
  methods: readonly string[];
  /** Patrón ANCLADO (^...$) sobre la ruta completa, p. ej. /api/v1/auth/login. */
  pattern: RegExp;
}

export const API_ROUTES: readonly Rule[] = [];
