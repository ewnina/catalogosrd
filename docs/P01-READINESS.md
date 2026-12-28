# P01 — Preparación y Definition of Ready

Fecha: 2026-12-28 · Rama: `p00-discovery` · Estado: **P01 NO iniciada.** Este documento prepara el arranque; no hay código de aplicación. Fase detallada: `phases/P01-FOUNDATION.md` (4–7 días, FR-13, AT-01/02/25).

## 1. Definition of Ready (`docs/15`)
| Requisito | Estado | Evidencia / bloqueo |
|---|---|---|
| Fase anterior en gate verde o decisión de scope | **NO CUMPLIDO** | Gate de P00 abierto: MVP no aprobado, ADR-03..18 en Proposed, responsables sin asignar. `phases/P00` permite iniciar P01 sin PSFE/pagos/Meta, pero el gate pide aprobación registrada |
| Historias con AT | Cumplido (borrador) | `docs/BACKLOG.md` §3 P01-01..07 |
| Contrato API/datos | Parcial | `docs/03`, `docs/06`; el contrato real nace en P01-03/04 |
| Riesgos, secretos y dependencias | Cumplido (borrador) | `docs/THREAT-MODEL.md`; variables en `docs/14` (solo placeholders) |
| Entorno fixture/sandbox | Parcial | Docker verificado; faltan herramientas de calidad (abajo) |
| Rollback | N/A en P01 (sin producción) | — |

**Recomendación:** pedir al responsable de producto aprobar el gate de P00 (o autorizar por escrito iniciar P01 con P00 abierto) antes de crear código. Sin eso, el trabajo de P01 queda como riesgo de retrabajo.

## 2. Verificación de toolchain (comandos ejecutados 2026-12-28, Windows 11)
| Herramienta | Resultado | Implicación |
|---|---|---|
| Next.js 16 | Última 16.x en npm: `16.5.3`, `engines.node >=20.9.0` | Node 24.15.0 instalado **cumple** el requisito. Cierra el riesgo "validar Node 24 vs Next 16" del backlog |
| Node LTS | `node@24` en npm: 24.24.0; instalado 24.15.0 | Fijar rango en `.nvmrc`/`engines`; CI con la misma línea mayor |
| Rust | rustc/cargo 1.101.0; toolchain por defecto `stable-x86_64-pc-windows-gnu`; también instalado `…-msvc` | Ver decisión T1 |
| Linker | `gcc` de MSYS2 (`C:\msys64\mingw64\bin`) presente; **no** hay `cl`/MSVC `link` (el `link.exe` hallado es de Git, no sirve) | El toolchain **gnu funciona**; el **msvc no es utilizable** sin Visual Studio Build Tools |
| `cargo-audit`, `cargo-deny`, `sqlx-cli` | **No instalados** | Necesarios para AT-02 y migraciones; ver acciones |
| Docker / Compose | 29.10.2 / v5.8.1, `hello-world` OK | Listo para Postgres/Redis desechables |
| `psql`, `gh` | No instalados | `psql` evitable (usar `docker exec`); `gh` solo si se autoriza repo remoto |
| Finales de línea | Git avisa conversión LF→CRLF en Windows | Añadir `.gitattributes` en P01-01 para evitar diffs y fallos en Linux/CI |

## 3. Decisiones que P01 necesita
| ID | Decisión | Propuesta | Quién |
|---|---|---|---|
| T1 | Toolchain Rust en Windows | Mantener `stable-x86_64-pc-windows-gnu` (funciona hoy). Producción/CI son Linux, así que no afecta al binario desplegado. Alternativa: instalar VS Build Tools y usar msvc | Producto/dev |
| T2 | Fijar versiones | `rust-toolchain.toml` con `1.101.0`; Node 24 LTS; Next.js `16.5.x` exacto en `package-lock.json`; edition 2024 solo si todas las crates la soportan (validar al crear el workspace, `docs/02`) | ADR nuevo (candidato ya listado) |
| T3 | Instalar `cargo-audit`, `cargo-deny`, `sqlx-cli` | Sí, con `cargo install --locked`, versiones anotadas en STATUS | **Necesita tu OK** (descarga y compila) |
| T4 | Repo remoto y GitHub Actions | CI se escribe en P01-06, pero no se ejecuta sin remoto | Autorización (P00-04) |
| T5 | Imágenes Docker de Postgres y Redis | Elegir etiquetas concretas y compatibles con SQLx al escribir P01-02; no usar `latest` | Dev, registrar en STATUS |
| T6 | Almacenamiento S3 dev y correo sink | Contenedores locales (p. ej. servidor S3 compatible y un sink SMTP); elegir imagen en P01-02. Proveedor real = D04, no bloquea | Dev |

## 4. Orden de trabajo propuesto (de `phases/P01`)
Un PR pequeño por historia, tests primero, STATUS actualizado en cada uno.

1. **P01-01** Estructura monorepo (`apps/web`, `apps/backend` con crates `domain/application/infrastructure/api/worker/migrator`, `packages/api-client`), `rust-toolchain.toml`, `.nvmrc`, `.gitignore`, `.gitattributes`, lockfiles, scripts. Verificación: `cargo build --workspace --locked`, `npm ci`.
2. **P01-02** `docker-compose.yml` (PG, Redis, S3 dev, correo sink), puertos solo en `127.0.0.1`, healthchecks, `.env.example` con placeholders. Roles `db_migrator`/`app_runtime`/`app_worker`/`bootstrap` sin superusuario ni `BYPASSRLS`. Migraciones de infraestructura (outbox, idempotencia, auditoría). Prueba: BD vacía + inspección de `pg_roles`.
3. **P01-03** API Axum: config tipada con validación al arranque, pools SQLx/Redis, Problem Details, request-id, logs con redacción, límites de body/timeout, apagado ordenado, `/health/live` y `/health/ready` (falla si no hay BD).
4. **P01-04** Next.js skeleton con BFF por allowlist (que elimine `X-Tenant-ID` y similares, T03), sin cliente de BD, OpenAPI base y cliente TS generado.
5. **P01-05** Worker con lease/outbox y job de prueba; utilidades Redis con namespaces. Pruebas: crash, expiración de lease, duplicado (AT-25).
6. **P01-06** Dockerfiles multi-stage non-root, workflow de CI (fmt, clippy, test, audit, deny, npm lint/typecheck/test/build, escaneo de secretos), con Postgres/Redis efímeros.
7. **P01-07** Documentación de arranque, comandos, reset de datos de prueba.

## 5. Criterios de gate de P01 (de la fase)
No avanzar si: el rol de runtime es superusuario/`BYPASSRLS`; hay secretos hardcodeados; el build no es reproducible; API o worker no cierran ordenadamente. Evidencia requerida: salida real de AT-01 (arranque local, readiness falla sin BD, Redis degradado), AT-02 (comandos documentados y CI verde) y AT-25 (crash/lease/duplicado).

## 6. Riesgos específicos de P01
| Riesgo | Mitigación |
|---|---|
| Desarrollo en Windows y despliegue en Linux | Ejecutar CI en Linux; `.gitattributes`; probar el Dockerfile localmente |
| Compilación con toolchain gnu distinta a la de producción | Build final siempre en contenedor Linux; no depender de rutas de MSYS2 |
| Versiones de crates inventadas o incompatibles | Elegirlas solo tras consultar crates.io/docs; `Cargo.lock` y `--locked`; no copiar versiones de memoria |
| Postgres/Redis expuestos por error en compose | Bind a `127.0.0.1`, revisión en P01-02, prueba de puerto |
| Superusuario usado "por comodidad" en local | Roles separados desde la primera migración; test que falla si el rol runtime es superuser |
| Retrabajo si P00 cambia el alcance | Aprobar el gate antes de escribir código |

## 7. Acciones que necesitan tu autorización
1. Aprobar el gate de P00 o autorizar iniciar P01 con P00 abierto.
2. Instalar `cargo-audit`, `cargo-deny` y `sqlx-cli` (T3).
3. Confirmar toolchain gnu (T1) y que el ADR de versiones (T2) quede como Proposed hasta que lo aceptes.
4. Autorizar el repo remoto privado y la instalación de `gh` cuando quieras ejecutar CI (T4).
