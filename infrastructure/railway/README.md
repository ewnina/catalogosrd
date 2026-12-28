# Railway — esqueleto DEV/UAT (P01-06)

**Estado: borrador NO validado contra Railway.** No se ha creado ningún proyecto ni se ha hecho deploy. No hay
configuración de producción: PROD requiere autorización, aprobación humana y gates (docs/14, CLAUDE.md regla 11).
Los campos de `*.railway.json` salen de la documentación de config-as-code de Railway tal como la conoce el autor y
**deben confirmarse en DEV** antes de usarlos (CLAUDE.md regla 12: no improvisar).

## Servicios por ambiente (proyecto o environment separado por ambiente; secretos y BD separados)
| Servicio | Imagen (Dockerfile) | Público | Probe | Notas |
|---|---|---|---|---|
| web | `apps/web/Dockerfile` target `web` | sí (dominio) | `/healthz` | `INTERNAL_API_URL` = URL privada de la API |
| api | `apps/backend/Dockerfile` target `api` | no | `/health/ready` | bind al `PORT`; confirmar IPv6 (`BIND_HOST=::`) |
| worker | `apps/backend/Dockerfile` target `worker` | no | — (sin HTTP) | pendiente: heartbeat en BD + supervisor (docs/14) |
| migrator | `apps/backend/Dockerfile` target `migrator` | no | — | pre-deploy de la API, con `MIGRATION_DATABASE_URL` (rol `db_migrator`); aborta el deploy si falla |
| postgres, redis | plugins/servicios de Railway | no | — | sin puertos públicos; backups y restauración a verificar (D05) |

## Variables (solo nombres; valores en Railway, nunca en el repo)
- api: `APP_ENV`, `PORT`, `DATABASE_URL` (rol `app_runtime`), `REDIS_URL` (con contraseña), `LOG_FORMAT=json`.
- worker: `APP_ENV`, `DATABASE_URL` (rol `app_worker`), `LOG_FORMAT=json`; `WORKER_ENABLE_TEST_JOBS` debe quedar en `false`.
- migrator: `MIGRATION_DATABASE_URL`.
- web: `INTERNAL_API_URL`, `PORT`.
- Las referencias de variables entre servicios (`${{...}}`) y los nombres reales de los servicios se confirman en DEV.

## Orden de despliegue (docs/14)
backup → migrator (pre-deploy, expand-contract) → api → worker → web; rollback = binario anterior compatible + forward-fix de BD;
nunca downgrade destructivo automático.

## Pendiente de confirmar en DEV
- Cómo elegir el *target* del Dockerfile multi-etapa (`api` / `worker` / `migrator` / `web`) en Railway: los `*.railway.json` solo fijan el Dockerfile; no se asumió ningún campo de target. Alternativa si no existe: un Dockerfile fino por servicio.
- Cómo ejecutar el migrator como pre-deploy (imagen distinta de la API) o como servicio dedicado de alcance mínimo (docs/14 admite ambos).
