-- P01-05: presupuesto de reintentos por "ronda". Un replay autorizado reinicia el presupuesto sin
-- tocar `attempts` (job_attempts tiene UNIQUE (event_id, attempt) y conserva todo el historial).
-- Intentos de la ronda actual = attempts - attempts_base. Los grants de tabla ya cubren la columna.
ALTER TABLE outbox_events
    ADD COLUMN attempts_base integer NOT NULL DEFAULT 0,
    ADD CONSTRAINT outbox_attempts_base_valid CHECK (attempts_base >= 0 AND attempts_base <= attempts);
