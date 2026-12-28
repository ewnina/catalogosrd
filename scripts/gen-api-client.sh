#!/usr/bin/env bash
# Regenera packages/api-client/openapi.json (desde Rust) y src/schema.d.ts.
# Con --check no modifica nada: falla si lo versionado difiere de lo generado.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo >/dev/null 2>&1 || export PATH="$PATH:$HOME/.cargo/bin"
MODE="${1:-}"
OUT=packages/api-client

if [ "$MODE" = "--check" ]; then
  TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
  ( cd apps/backend && cargo run -q -p api --bin openapi ) > "$TMP/openapi.json"
  cp "$OUT/package.json" "$TMP/"; cp "$OUT/tsconfig.json" "$TMP/"
  ( cd "$OUT" && npx --no-install openapi-typescript "$TMP/openapi.json" -o "$TMP/schema.d.ts" >/dev/null )
  diff -q "$TMP/openapi.json" "$OUT/openapi.json" >/dev/null || { echo "openapi.json desactualizado"; exit 1; }
  diff -q "$TMP/schema.d.ts"  "$OUT/src/schema.d.ts" >/dev/null || { echo "src/schema.d.ts desactualizado"; exit 1; }
  echo "api-client al día"
  exit 0
fi

( cd apps/backend && cargo run -q -p api --bin openapi ) > "$OUT/openapi.json"
( cd "$OUT" && npm run --silent generate )
echo "Generado: $OUT/openapi.json y $OUT/src/schema.d.ts"
