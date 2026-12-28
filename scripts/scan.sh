#!/usr/bin/env bash
# Escaneo de seguridad (P01-06): secretos en el historial git (gitleaks) y vulnerabilidades + SBOM de
# las imágenes (trivy). Herramientas fijadas por digest. Los informes van a ./scan-out (ignorado por git),
# con los secretos ENMASCARADOS (--redact): nunca se imprime un valor.
# Uso: scripts/scan.sh [tag-de-imagen=smoke]    (las imágenes deben existir: scripts/docker-smoke.sh las construye)
set -uo pipefail
cd "$(dirname "$0")/.."
command -v docker >/dev/null 2>&1 || export PATH="$PATH:/c/Program Files/Docker/Docker/resources/bin"
export MSYS_NO_PATHCONV=1
TAG="${1:-smoke}"
GITLEAKS=ghcr.io/gitleaks/gitleaks@sha256:c00b6bd0aeb3071cbcb79009cb16a60dd9e0a7c60e2be9ab65d25e6bc8abbb7f   # v8.30.1
TRIVY=ghcr.io/aquasecurity/trivy@sha256:6c905f47039ccead7e05e9c452b9a880e02d5a410d7eb6b70fa71fd9f7f54a36    # 0.77.0
OUT=scan-out; mkdir -p "$OUT"
FAIL=0; PASS=0
ok()  { PASS=$((PASS+1)); echo "  PASS  $1"; }
bad() { FAIL=$((FAIL+1)); echo "  FAIL  $1"; }

echo "== Secretos en el historial git (gitleaks)"
if docker run --rm -v "$PWD:/repo:ro" "$GITLEAKS" git /repo --redact --no-banner >"$OUT/gitleaks.log" 2>&1; then
  ok "gitleaks: sin secretos en el historial"
else
  bad "gitleaks encontró posibles secretos (ver $OUT/gitleaks.log, valores enmascarados)"; tail -5 "$OUT/gitleaks.log"
fi

echo "== Vulnerabilidades y SBOM de las imágenes (trivy)"
for t in api worker migrator web; do
  img="catalogosrd/$t:$TAG"
  docker image inspect "$img" >/dev/null 2>&1 || { bad "falta la imagen $img"; continue; }
  docker save "$img" -o "$OUT/$t.tar"
  if docker run --rm -v "$PWD/$OUT:/work" -v trivy-cache:/root/.cache "$TRIVY" image --input "/work/$t.tar" \
       --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 --no-progress >"$OUT/trivy-$t.txt" 2>&1; then
    ok "trivy $t: sin vulnerabilidades HIGH/CRITICAL con parche disponible"
  else
    bad "trivy $t: hallazgos HIGH/CRITICAL (ver $OUT/trivy-$t.txt)"; grep -E "Total:|CVE-" "$OUT/trivy-$t.txt" | head -8
  fi
  docker run --rm -v "$PWD/$OUT:/work" -v trivy-cache:/root/.cache "$TRIVY" image --input "/work/$t.tar" \
    --format cyclonedx --output "/work/sbom-$t.cdx.json" --no-progress >/dev/null 2>&1 \
    && ok "SBOM CycloneDX de $t generado" || bad "SBOM de $t"
  rm -f "$OUT/$t.tar"
done

echo; echo "RESULTADO: $PASS pasaron, $FAIL fallaron"
[ "$FAIL" -eq 0 ]
