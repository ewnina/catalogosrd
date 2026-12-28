#!/usr/bin/env bash
# Reproducibilidad del build del backend (gate P01-06): dos builds SIN caché del stage `build` deben producir
# binarios idénticos (api, worker, migrator). Compara sha256. Tarda varios minutos (compila dos veces).
set -uo pipefail
cd "$(dirname "$0")/.."
command -v docker >/dev/null 2>&1 || export PATH="$PATH:/c/Program Files/Docker/Docker/resources/bin"
export MSYS_NO_PATHCONV=1
hashes() { # etiqueta -> "bin sha256" por línea
  docker build -q --no-cache -f apps/backend/Dockerfile --target build -t "catalogosrd/repro:$1" . >/dev/null 2>&1 || { echo "BUILD_FAIL"; return 1; }
  docker rm -f repro-x >/dev/null 2>&1; docker create --name repro-x "catalogosrd/repro:$1" >/dev/null
  for b in api worker migrator; do
    # Por stdout (tar -xO): evita rutas del host (en Windows docker.exe no ve el /tmp de Git Bash).
    echo "$b $(docker cp "repro-x:/out/$b" - 2>/dev/null | tar -xO 2>/dev/null | sha256sum | cut -d' ' -f1)"
  done
  docker rm -f repro-x >/dev/null 2>&1
}
trap 'docker rm -f repro-x >/dev/null 2>&1' EXIT
A="$(hashes a)"; B="$(hashes b)"
echo "build A:"; echo "$A" | sed 's/^/  /'; echo "build B:"; echo "$B" | sed 's/^/  /'
if [ "$A" = "$B" ] && ! echo "$A" | grep -q BUILD_FAIL && [ -n "$A" ]; then echo "RESULTADO: build reproducible (binarios idénticos)"; else echo "RESULTADO: NO reproducible"; exit 1; fi
