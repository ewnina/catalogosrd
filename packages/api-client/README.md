# api-client

Cliente TypeScript tipado, generado desde `openapi.json` (que sale del código Rust).

- Regenerar: `scripts/gen-api-client.sh` (desde la raiz del repo).
- `openapi.json` y `src/schema.d.ts` se versionan; una prueba de Rust y la comprobacion `--check` fallan si quedan desactualizados.
- No editar `src/schema.d.ts` a mano.
