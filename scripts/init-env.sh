#!/usr/bin/env bash
# Genera un .env local con contraseñas aleatorias a partir de .env.example.
# No sobrescribe un .env existente. No imprime contraseñas.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -e .env ]; then echo ".env ya existe; no se modifica."; exit 0; fi
python3 - <<'PY'
import re, secrets, pathlib
src = pathlib.Path(".env.example").read_text(encoding="utf-8")
pw = {k: secrets.token_urlsafe(24) for k in (
    "POSTGRES_PASSWORD", "DB_MIGRATOR_PASSWORD", "APP_RUNTIME_PASSWORD",
    "APP_WORKER_PASSWORD", "BOOTSTRAP_PASSWORD", "REDIS_PASSWORD")}
role_key = {"app_runtime": "APP_RUNTIME_PASSWORD", "app_worker": "APP_WORKER_PASSWORD",
            "db_migrator": "DB_MIGRATOR_PASSWORD", "restricted_bootstrap": "BOOTSTRAP_PASSWORD"}
out = []
for line in src.splitlines():
    m = re.match(r"^([A-Z_]+)=(.*)$", line)
    if m and m.group(1) in pw:
        line = f"{m.group(1)}={pw[m.group(1)]}"
    elif m and m.group(2).startswith("postgres://"):
        role = m.group(2).split("//")[1].split(":")[0]
        line = line.replace("CHANGE_ME", pw[role_key[role]])
    elif m and m.group(1) == "REDIS_URL":
        line = line.replace("CHANGE_ME", pw["REDIS_PASSWORD"])
    out.append(line)
pathlib.Path(".env").write_text("\n".join(out) + "\n", encoding="utf-8")
PY
chmod 600 .env 2>/dev/null || true
echo ".env creado con contraseñas aleatorias (no versionado)."
