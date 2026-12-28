-- P01-02: infraestructura compartida (outbox, idempotencia, auditoría de plataforma).
-- Propietario: db_migrator. Los roles de runtime reciben solo los grants explícitos de abajo.
-- Las tablas de negocio (tenants, productos, ...) llegan en P02+; las FKs a tenants se añaden entonces.

-- Outbox durable (clase I: cola de metadatos; el payload es mínimo y sin PII/secretos).
CREATE TABLE outbox_events (
    id                  uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           uuid,
    event_type          text        NOT NULL CHECK (char_length(event_type) BETWEEN 1 AND 100),
    aggregate_id        uuid,
    event_version       integer     NOT NULL DEFAULT 1 CHECK (event_version > 0),
    payload             jsonb       NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(payload) = 'object'),
    idempotency_key     text        NOT NULL UNIQUE CHECK (char_length(idempotency_key) BETWEEN 1 AND 200),
    state               text        NOT NULL DEFAULT 'PENDING'
                        CHECK (state IN ('PENDING', 'LEASED', 'DONE', 'RETRY', 'DEAD', 'NEEDS_REVIEW')),
    available_at        timestamptz NOT NULL DEFAULT now(),
    attempts            integer     NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    lease_until         timestamptz,
    lease_token         uuid,
    last_error_redacted text        CHECK (char_length(last_error_redacted) <= 1000),
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT outbox_lease_consistent
        CHECK ((state = 'LEASED') = (lease_token IS NOT NULL AND lease_until IS NOT NULL))
);
CREATE INDEX outbox_claim_idx ON outbox_events (available_at) WHERE state IN ('PENDING', 'RETRY');
CREATE INDEX outbox_lease_idx ON outbox_events (lease_until) WHERE state = 'LEASED';

CREATE TABLE job_attempts (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    event_id       uuid        NOT NULL REFERENCES outbox_events (id) ON DELETE RESTRICT,
    attempt        integer     NOT NULL CHECK (attempt > 0),
    worker_id      text        NOT NULL CHECK (char_length(worker_id) BETWEEN 1 AND 100),
    started_at     timestamptz NOT NULL DEFAULT now(),
    finished_at    timestamptz,
    outcome        text        CHECK (outcome IN ('SUCCESS', 'TRANSIENT', 'PERMANENT', 'AMBIGUOUS', 'LEASE_LOST')),
    error_redacted text        CHECK (char_length(error_redacted) <= 1000),
    UNIQUE (event_id, attempt)
);

-- Deduplicación durable por consumidor (at-least-once + idempotencia).
CREATE TABLE processed_events (
    consumer     text        NOT NULL CHECK (char_length(consumer) BETWEEN 1 AND 100),
    event_id     uuid        NOT NULL REFERENCES outbox_events (id) ON DELETE RESTRICT,
    processed_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (consumer, event_id)
);

-- Idempotencia de requests. tenant_id NULL = alcance global. RLS: cada contexto ve solo su alcance.
CREATE TABLE idempotency_records (
    id                     uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id              uuid,
    scope                  text        NOT NULL CHECK (char_length(scope) BETWEEN 1 AND 100),
    key                    text        NOT NULL CHECK (char_length(key) BETWEEN 1 AND 200),
    canonical_request_hash bytea       NOT NULL CHECK (octet_length(canonical_request_hash) = 32),
    status                 text        NOT NULL DEFAULT 'IN_PROGRESS'
                           CHECK (status IN ('IN_PROGRESS', 'COMPLETED', 'FAILED')),
    response_ref           text        CHECK (char_length(response_ref) <= 500),
    expires_at             timestamptz NOT NULL,
    created_at             timestamptz NOT NULL DEFAULT now(),
    UNIQUE NULLS NOT DISTINCT (tenant_id, scope, key)
);
CREATE INDEX idempotency_expires_idx ON idempotency_records (expires_at);

ALTER TABLE idempotency_records ENABLE ROW LEVEL SECURITY;
ALTER TABLE idempotency_records FORCE ROW LEVEL SECURITY;
CREATE POLICY idempotency_scope ON idempotency_records
    FOR ALL TO app_runtime, app_worker
    USING (tenant_id IS NOT DISTINCT FROM NULLIF(current_setting('app.tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id IS NOT DISTINCT FROM NULLIF(current_setting('app.tenant_id', true), '')::uuid);

-- Auditoría de plataforma, solo-añadir.
CREATE TABLE platform_audit_logs (
    id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    actor            text        NOT NULL CHECK (char_length(actor) BETWEEN 1 AND 200),
    action           text        NOT NULL CHECK (char_length(action) BETWEEN 1 AND 200),
    target           text        CHECK (char_length(target) <= 500),
    request_id       text        CHECK (char_length(request_id) <= 100),
    reason           text        CHECK (char_length(reason) <= 1000),
    status           text        NOT NULL CHECK (status IN ('SUCCESS', 'DENIED', 'FAILURE')),
    redacted_changes jsonb       NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(redacted_changes) = 'object'),
    occurred_at      timestamptz NOT NULL DEFAULT now()
);

CREATE FUNCTION forbid_audit_mutation() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog
AS $$
BEGIN
    RAISE EXCEPTION 'platform_audit_logs es solo-añadir (% bloqueado)', TG_OP
        USING ERRCODE = 'insufficient_privilege';
END;
$$;
CREATE TRIGGER platform_audit_logs_no_update_delete
    BEFORE UPDATE OR DELETE ON platform_audit_logs
    FOR EACH ROW EXECUTE FUNCTION forbid_audit_mutation();
CREATE TRIGGER platform_audit_logs_no_truncate
    BEFORE TRUNCATE ON platform_audit_logs
    FOR EACH STATEMENT EXECUTE FUNCTION forbid_audit_mutation();

-- Grants explícitos (nada por defecto). Sin DDL, sin DELETE.
GRANT INSERT ON outbox_events TO app_runtime;
GRANT SELECT, INSERT, UPDATE ON outbox_events TO app_worker;
GRANT SELECT, INSERT, UPDATE ON job_attempts TO app_worker;
GRANT SELECT, INSERT ON processed_events TO app_worker;
GRANT SELECT, INSERT, UPDATE ON idempotency_records TO app_runtime, app_worker;
GRANT INSERT ON platform_audit_logs TO app_runtime, app_worker;
