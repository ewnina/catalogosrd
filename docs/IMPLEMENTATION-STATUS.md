# IMPLEMENTATION-STATUS

Registro vivo de avance. Solo se anota lo ejecutado y verificado; un check sin evidencia es no completado.
Estados: TODO / DOING / BLOCKED / VERIFIED. Valores pendientes: UNKNOWN. Feature flags de terceros: `false`.

## Resumen
| Fase | Estado | Última actualización | Nota |
|---|---|---|---|
| P00 Descubrimiento | DOING | 2026-12-28 | Paquete documental revisado; entorno parcialmente verificado |
| P01 | DOING | 2026-12-28 | Iniciada por instrucción del usuario con el gate de P00 abierto (DoR no cumplida, ver `docs/P01-READINESS.md`). P01-01 hecha (ver abajo); P01-02..07 TODO |
| P02–P10 | TODO | — | No iniciadas; dependen del gate de P00 |

Rama `p01-foundation`: existe el esqueleto de P01-01 (workspace Rust y app Next.js, sin lógica de negocio).

## P00 — Tareas
| ID | Estado | Evidencia / bloqueo |
|---|---|---|
| P00-01 Entidad, marca, dominio, firmante | BLOCKED | Requiere respuesta del responsable de producto (D01) |
| P00-02 Revisión D01–D13 | DOING | Tabla de decisiones abajo; propietarios y fechas UNKNOWN |
| P00-03 Backlog FR-01–15, MVP congelado | DOING | Borrador en `docs/BACKLOG.md` (2026-12-28); falta aprobación del MVP por producto; issues no creados (sin repo remoto); cotizaciones de proveedores TODO |
| P00-04 Repo remoto, protección de rama, herramientas | DOING | Ver verificación de entorno; repo remoto no creado (requiere autorización) |
| P00-05 Status, ADR log, datasets ficticios, retención | DOING | Borradores creados 2026-12-28, sin aprobar y sin código: `docs/adr/` (ADR-01/02 Accepted, resto Proposed), `docs/DATASETS-FICTICIOS.md`, `docs/RETENTION-POLICY.md` (plazos legales UNKNOWN hasta D09), `docs/RELEASE-CHECKLIST.md` (plantilla, ningún check marcado). Falta revisión de producto |
| P00-06 Diagramas, threat model, criterios de piloto | DOING | Borradores 2026-12-28, sin revisar por personas: `docs/FLOWS.md` (3 diagramas + 9 hallazgos UX de documento), `docs/THREAT-MODEL.md` v0.1 (30 amenazas, ninguna verificada), `docs/PILOT-CRITERIA.md` (umbrales propuestos). Falta revisión UX/seguridad humana y definir negocios piloto |

## P01 — Tareas (rama `p01-foundation`)
| ID | Estado | Evidencia (2026-12-28, comandos ejecutados) |
|---|---|---|
| P01-01 Monorepo, versiones fijadas, lockfiles | VERIFIED (local) | Backend: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (2 tests), `cargo build --workspace --locked` y ejecución del binario `api`: exit 0. Web: `npm ci` limpio, `lint`, `typecheck`, `test` (1 test), `build`: exit 0. CI aún no ejecutada (sin remoto) |
| P01-02..07 | TODO | — |

Versiones fijadas: Rust 1.101.0 (`rust-toolchain.toml`, edition 2024, resolver 3); Node 24 (`.nvmrc`, `engines >=24 <25`); Next.js 16.5.3, React 19.3.1, TypeScript 6.0.3 (eslint-config-next exige TS <6.1), Vitest 5.1.2, ESLint 9.39.5 exacto. Cargo.lock y package-lock.json versionados.

Notas P01-01:
- En esta máquina el host de rustup por defecto es MSVC, sin linker. Se usa `rustup override set 1.101.0-x86_64-pc-windows-gnu` en `apps/backend` (configuración local de rustup, no versionada). Se auto-instaló también el toolchain `1.101.0-x86_64-pc-windows-msvc` al leer el archivo de toolchain; sin uso.
- ESLint 9.39.5 aparece como deprecado por npm. ESLint 10 corre, pero los plugins de `eslint-config-next` declaran peer hasta v9; se mantiene 9 hasta que Next lo soporte. Riesgo abierto.
- Lints del workspace: `unsafe_code = forbid`, `unwrap_used`/`expect_used = deny`.
- Las dependencias entre crates se añadirán cuando se usen (cargo avisa de dependencias sin usar).
- `test:e2e` (Playwright) se define en P01-04; `cargo audit/deny` en P01-06.

## Verificación de entorno (2026-12-28, Windows 11, comandos ejecutados)
| Herramienta | Resultado |
|---|---|
| git | 2.56.1.windows.2 |
| node | v24.15.0 |
| npm | 11.12.1 |
| rustc / cargo | 1.101.0 (en `~/.cargo/bin`, no está en el PATH del shell del agente) |
| docker / docker compose | Docker 29.10.2 / Compose v5.8.1 (Docker Desktop 4.103.0 vía winget, 2026-12-28); daemon verificado 2026-12-28: server 29.10.2, `docker run --rm hello-world` exit 0 (docker no está en el PATH del shell del agente; ruta `C:\Program Files\Docker\Docker\resources\bin`) |
| psql | NO instalado |
| gh (GitHub CLI) | NO instalado |

Pendiente: psql y gh siguen sin instalar (no bloquean P01; gh solo si se autoriza repo remoto). Verificado 2026-12-28: Next.js 16.5.3 exige node >=20.9.0 (`npm view next@16 engines`), por lo que Node 24.15.0 cumple. Rust usa toolchain gnu (gcc de MSYS2); no hay MSVC. Faltan cargo-audit, cargo-deny y sqlx-cli. Detalle en `docs/P01-READINESS.md`.

## Decisiones bloqueantes (D01–D13)
Todas sin propietario ni fecha asignados. Estado según `docs/00-DECISIONS.md`.

| ID | Tema | Estado | Bloquea |
|---|---|---|---|
| D01 | Marca, dominio, entidad legal, RNC, soporte | UNKNOWN | Producción (DNS, contratos) |
| D02 | Personas físicas y empresas | Propuesto | Identidad |
| D03 | Varios negocios/sucursales por cuenta | Propuesto (sí) | Modelo tenant |
| D04 | Autenticación y proveedor de correo | Propuesto; correo UNKNOWN | Producción |
| D05 | Región Railway, presupuesto, RPO/RTO | UNKNOWN | Producción |
| D06 | Política de cobro y planes | Propuesto, no definitivo | P05 comercial |
| D07 | Proveedores: Meta, AZUL/CardNET, PSFE, email, KMS | UNKNOWN | Gates P06–P08 |
| D08 | Responsable de reembolsos/soporte/incidentes | Propuesto | Contratos |
| D09 | Retención, consentimiento, términos (asesor legal) | UNKNOWN | Producción |
| D10 | Modo de stock | Propuesto | P07 |
| D11 | Política e-CF, impuestos, redondeos | UNKNOWN | P08 |
| D12 | Facturación propia del SaaS | UNKNOWN | P08/P09 |
| D13 | Fuentes y derechos de imágenes compartidas | UNKNOWN | Activos reales R1 |

Se puede avanzar con mocks y configuración; no se inventan credenciales, tarifas, impuestos ni autorizaciones.

## Riesgos abiertos
- Toolchain incompleto en la máquina de desarrollo (arriba).
- Decisiones legales/fiscales (D09, D11) sin responsable.
- Aprobaciones externas (Meta, adquirente, PSFE) sin iniciar.

## Pendiente siguiente
1. Responsable de producto: responder D01, D04, D05 y confirmar alcance MVP.
2. Decidir si se instala gh / se autoriza repo remoto (Docker verificado).
3. Revisar y aprobar `docs/BACKLOG.md` (alcance MVP R1 y estimaciones) y el estado de los ADR.
4. Revisar datasets, política de retención (requiere asesor legal, D09) y checklist por release.
5. Revisar `docs/FLOWS.md`, `docs/THREAT-MODEL.md` y `docs/PILOT-CRITERIA.md`; decidir si las brechas de la sección 5 del threat model se incorporan a `docs/04` y `docs/16`; identificar negocios piloto.
6. Cierre del gate de P00: aprobación del MVP, responsables de decisiones y registro de fecha/evidencia.
