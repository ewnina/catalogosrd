#!/usr/bin/env bash
# Reset de datos de PRUEBA del entorno local: elimina los contenedores y VOLÚMENES (Postgres, Redis) del
# proyecto compose de desarrollo y los vuelve a crear vacíos. Es DESTRUCTIVO para la BD local.
# Solo opera sobre el proyecto compose local (por defecto `catalogosrd`); nunca contra servicios remotos.
# No lee ni imprime .env (compose lo interpola por su cuenta). Después hay que volver a aplicar migraciones.
#
# Uso: scripts/reset-dev.sh --yes
set -uo pipefail
cd "$(dirname "$0")/.."
command -v docker >/dev/null 2>&1 || export PATH="$PATH:/c/Program Files/Docker/Docker/resources/bin"

PROJECT="${COMPOSE_PROJECT_NAME:-catalogosrd}"
case "$PROJECT" in
  catalogosrd|catalogosrd-*) ;;
  *) echo "Rechazado: COMPOSE_PROJECT_NAME='$PROJECT' no es un proyecto local de este repo." >&2; exit 2 ;;
esac
case "${APP_ENV:-dev}" in
  dev|local|test) ;;
  *) echo "Rechazado: APP_ENV='${APP_ENV}' no es dev/local/test." >&2; exit 2 ;;
esac
if [ "${1:-}" != "--yes" ]; then
  echo "Esto BORRA la base de datos y Redis locales del proyecto '$PROJECT' (solo datos de prueba)."
  echo "Repite con: scripts/reset-dev.sh --yes"
  exit 1
fi
[ -e .env ] || { echo "Falta .env: ejecuta scripts/init-env.sh primero." >&2; exit 2; }

export COMPOSE_PROJECT_NAME="$PROJECT"
docker compose down -v --remove-orphans || exit 1
docker compose up -d --wait postgres redis mailpit || exit 1
echo "Listo: Postgres y Redis vacíos. Aplica migraciones:  cargo run -p migrator  (desde apps/backend)"
