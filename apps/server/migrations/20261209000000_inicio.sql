CREATE TABLE app_meta (
    key TEXT PRIMARY KEY CHECK (key <> ''),
    value TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO app_meta (key, value) VALUES ('schema_created_at', now()::TEXT);
