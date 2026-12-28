-- P01-05/06: latido de workers. Cada proceso worker hace upsert de su fila cada pocos segundos; la API lee
-- cuántos latieron recientemente para informar en /health/ready. No es dato de tenant ni lleva PII
-- (worker_id validado por CHECK). El tiempo lo fija siempre la BD (now()): sin dependencia de relojes de los procesos.
-- Privilegios mínimos: app_worker SELECT/INSERT/UPDATE (el upsert exige SELECT), app_runtime solo SELECT; nadie hace DELETE.
-- Crece una fila por WORKER_ID distinto (si es generado, una por arranque); la poda queda como tarea de operador (docs/DEV-GUIDE.md).
CREATE TABLE worker_heartbeats (
    worker_id  text PRIMARY KEY
        CONSTRAINT worker_id_valid CHECK (char_length(worker_id) BETWEEN 1 AND 100 AND worker_id ~ '^[A-Za-z0-9_.-]+$'),
    version    text        NOT NULL CONSTRAINT worker_version_valid CHECK (char_length(version) BETWEEN 1 AND 64),
    started_at timestamptz NOT NULL DEFAULT now(),
    last_seen  timestamptz NOT NULL DEFAULT now()
);
REVOKE ALL ON worker_heartbeats FROM PUBLIC;
GRANT SELECT, INSERT, UPDATE ON worker_heartbeats TO app_worker;
GRANT SELECT ON worker_heartbeats TO app_runtime;
