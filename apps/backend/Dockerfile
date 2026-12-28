# syntax=docker/dockerfile:1.7
# Contexto: raíz del repo (docker build -f apps/backend/Dockerfile --target api|worker|migrator .)
# Build y runtime en Debian 13 (trixie). Se descartó distroless debian12 el 2026-12-28: trivy halló libc6/libssl3 HIGH
# con parche ya publicado que esa base aún no incluía; debian13 salió limpia.
# Imágenes finales: distroless, usuario no root (65532), sin shell ni gestor de paquetes, sin secretos.
# Las migraciones NO corren al arrancar la API: son el binario `migrator` (job de pre-deploy / servicio aparte).

# Base fijada por digest. Docker Hub aún no publica rust:1.101.0, así que se instala la versión exacta de
# rust-toolchain.toml con rustup (la edición 2024 y rust-version = 1.101 lo exigen).
FROM rust:1.100.1-slim-trixie@sha256:ad7ede69a91f2774ba938f9beeb7971568f056854f269b7be7b27cfb4d72062e AS build
ARG RUST_VERSION=1.101.0
RUN rustup toolchain install "${RUST_VERSION}" --profile minimal --no-self-update \
 && rustup default "${RUST_VERSION}"
WORKDIR /src
COPY apps/backend/ ./
# Build reproducible: lockfile exacto, sin incrementales, rutas normalizadas y fecha fija.
ENV CARGO_INCREMENTAL=0 \
    SOURCE_DATE_EPOCH=1700000000 \
    RUSTFLAGS="--remap-path-prefix=/src=/build --remap-path-prefix=/usr/local/cargo=/cargo"
RUN cargo build --locked --release -p api -p worker -p migrator \
 && mkdir /out \
 && cp target/release/api target/release/worker target/release/migrator /out/

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd AS runtime-base
USER 65532:65532

FROM runtime-base AS api
COPY --from=build /out/api /usr/local/bin/api
# 0.0.0.0 para que el contenedor sea alcanzable; en Railway confirmar IPv6 (`::`) en DEV (docs/14).
ENV BIND_HOST=0.0.0.0 PORT=8080
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/api"]

FROM runtime-base AS worker
COPY --from=build /out/worker /usr/local/bin/worker
ENTRYPOINT ["/usr/local/bin/worker"]

FROM runtime-base AS migrator
COPY --from=build /out/migrator /usr/local/bin/migrator
ENTRYPOINT ["/usr/local/bin/migrator"]
