CREATE TABLE businesses (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    name TEXT NOT NULL CHECK (char_length(btrim(name)) BETWEEN 1 AND 120),
    rif TEXT CHECK (rif IS NULL OR char_length(rif) <= 20),
    address TEXT CHECK (address IS NULL OR char_length(address) <= 250),
    phone TEXT CHECK (phone IS NULL OR char_length(phone) <= 20),
    tax_percent NUMERIC(5, 2) NOT NULL DEFAULT 0 CHECK (tax_percent BETWEEN 0 AND 100),
    display_currency TEXT NOT NULL DEFAULT 'USD' CHECK (display_currency IN ('USD', 'VES')),
    rate_mode TEXT NOT NULL DEFAULT 'auto' CHECK (rate_mode IN ('auto', 'manual')),
    low_stock_threshold INTEGER NOT NULL DEFAULT 5 CHECK (low_stock_threshold BETWEEN 0 AND 1000000),
    timezone TEXT NOT NULL DEFAULT 'America/Caracas' CHECK (timezone = 'America/Caracas'),
    max_devices INTEGER NOT NULL DEFAULT 5 CHECK (max_devices BETWEEN 1 AND 100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE business_counters (
    business_id UUID PRIMARY KEY REFERENCES businesses (id) ON DELETE CASCADE,
    invoice_number BIGINT NOT NULL DEFAULT 0 CHECK (invoice_number >= 0),
    event_seq BIGINT NOT NULL DEFAULT 0 CHECK (event_seq >= 0)
);

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE CASCADE,
    email TEXT NOT NULL CHECK (char_length(email) BETWEEN 3 AND 254),
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('owner', 'cashier')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (business_id, id)
);

CREATE UNIQUE INDEX users_email_key ON users (lower(email));

CREATE TABLE devices (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE CASCADE,
    user_id UUID,
    name TEXT NOT NULL CHECK (char_length(btrim(name)) BETWEEN 1 AND 60),
    platform TEXT NOT NULL CHECK (platform IN ('web', 'windows', 'android')),
    origin TEXT NOT NULL CHECK (origin IN ('activation', 'login', 'link')),
    token_hash BYTEA NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at TIMESTAMPTZ,
    UNIQUE (business_id, id),
    FOREIGN KEY (business_id, user_id) REFERENCES users (business_id, id) ON DELETE CASCADE
);

CREATE INDEX devices_active_idx ON devices (business_id) WHERE revoked_at IS NULL;

CREATE TABLE activation_keys (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    key_hash BYTEA NOT NULL UNIQUE CHECK (octet_length(key_hash) = 32),
    email TEXT CHECK (email IS NULL OR char_length(email) BETWEEN 3 AND 254),
    max_devices INTEGER NOT NULL DEFAULT 5 CHECK (max_devices BETWEEN 1 AND 100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at TIMESTAMPTZ,
    used_at TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    business_id UUID REFERENCES businesses (id) ON DELETE SET NULL,
    CHECK (business_id IS NULL OR used_at IS NOT NULL)
);

CREATE TABLE link_codes (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE CASCADE,
    created_by_device_id UUID NOT NULL,
    code_hash BYTEA NOT NULL UNIQUE CHECK (octet_length(code_hash) = 32),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    used_by_device_id UUID,
    FOREIGN KEY (business_id, created_by_device_id) REFERENCES devices (business_id, id) ON DELETE CASCADE,
    FOREIGN KEY (business_id, used_by_device_id) REFERENCES devices (business_id, id) ON DELETE CASCADE
);

CREATE UNIQUE INDEX link_codes_open_per_device ON link_codes (created_by_device_id) WHERE used_at IS NULL;

CREATE TABLE business_events (
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE CASCADE,
    seq BIGINT NOT NULL CHECK (seq > 0),
    type TEXT NOT NULL CHECK (type IN (
        'stock.moved', 'product.changed', 'invoice.created', 'invoice.voided', 'payment.created',
        'payment.deleted', 'customer.changed', 'rate.changed', 'settings.changed', 'device.linked',
        'device.revoked'
    )),
    payload JSONB NOT NULL DEFAULT '{}'::JSONB,
    device_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (business_id, seq)
);

CREATE INDEX business_events_created_idx ON business_events (created_at);

CREATE TABLE idempotency_keys (
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE CASCADE,
    key UUID NOT NULL,
    request_hash BYTEA NOT NULL CHECK (octet_length(request_hash) = 32),
    status_code SMALLINT NOT NULL CHECK (status_code BETWEEN 100 AND 599),
    response JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (business_id, key)
);

CREATE INDEX idempotency_keys_created_idx ON idempotency_keys (created_at);
