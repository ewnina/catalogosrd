# syntax=docker/dockerfile:1.7
# Contexto: raíz del repo (docker build -f apps/web/Dockerfile .). Next.js 16 en modo standalone.
# Usuario no root (`node`, uid 1000). INTERNAL_API_URL se lee en runtime (solo servidor); no hay NEXT_PUBLIC_ secretos.

FROM node:24-bookworm-slim@sha256:57701ab7c5e907b8a28c043c4ae5dad66156fc2016bc05602f07d688cf2c0202 AS deps
WORKDIR /repo/apps/web
COPY apps/web/package.json apps/web/package-lock.json ./
RUN npm ci

FROM deps AS build
ENV NEXT_TELEMETRY_DISABLED=1
# Tipos del contrato (alias @catalog/api-client en tsconfig). Solo tipos: no entran al runtime.
COPY packages/api-client/src /repo/packages/api-client/src
COPY apps/web/ ./
RUN npm run build

FROM node:24-bookworm-slim@sha256:57701ab7c5e907b8a28c043c4ae5dad66156fc2016bc05602f07d688cf2c0202 AS web
ENV NODE_ENV=production NEXT_TELEMETRY_DISABLED=1 HOSTNAME=0.0.0.0 PORT=3000
WORKDIR /app
# El runtime no usa npm/npx/corepack: se eliminan (menos superficie; la base trae `tar` vulnerable dentro de npm).
RUN rm -rf /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/corepack \
           /usr/local/bin/npm /usr/local/bin/npx /usr/local/bin/corepack
COPY --from=build --chown=node:node /repo/apps/web/.next/standalone ./
COPY --from=build --chown=node:node /repo/apps/web/.next/static ./.next/static
# Envoltorio con cierre ordenado (el server.js standalone no maneja SIGTERM).
COPY --from=build --chown=node:node /repo/apps/web/serve/serve.mjs /repo/apps/web/serve/shutdown.mjs ./
USER node
EXPOSE 3000
HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
  CMD ["node", "-e", "fetch('http://127.0.0.1:'+process.env.PORT+'/healthz').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"]
CMD ["node", "serve.mjs"]
