CREATE TABLE exchange_rates (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    rate NUMERIC(14, 4) NOT NULL CONSTRAINT exchange_rates_rate_positive CHECK (rate > 0),
    api_date TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_checked_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX exchange_rates_created_idx ON exchange_rates (created_at DESC, id DESC);

CREATE TABLE manual_rates (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE RESTRICT,
    rate NUMERIC(14, 4) NOT NULL CONSTRAINT manual_rates_rate_range CHECK (rate BETWEEN 0.0001 AND 1000000000),
    device_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT manual_rates_business_id_id_key UNIQUE (business_id, id),
    CONSTRAINT manual_rates_device_fkey FOREIGN KEY (business_id, device_id)
        REFERENCES devices (business_id, id) ON DELETE RESTRICT
);

CREATE INDEX manual_rates_business_created_idx ON manual_rates (business_id, created_at DESC, id DESC);

CREATE TABLE rate_sync_status (
    id BOOLEAN PRIMARY KEY DEFAULT true CONSTRAINT rate_sync_status_single_row CHECK (id),
    last_attempt_at TIMESTAMPTZ,
    last_success_at TIMESTAMPTZ,
    last_error TEXT CONSTRAINT rate_sync_status_error_length CHECK (char_length(last_error) <= 500)
);

INSERT INTO rate_sync_status (id) VALUES (true);
