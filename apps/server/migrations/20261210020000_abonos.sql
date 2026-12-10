CREATE TABLE payments (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE RESTRICT,
    invoice_id UUID NOT NULL,
    amount_usd_cents BIGINT NOT NULL CONSTRAINT payments_amount_usd_positive CHECK (amount_usd_cents > 0),
    amount_bs_cents BIGINT NOT NULL CONSTRAINT payments_amount_bs_positive CHECK (amount_bs_cents > 0),
    currency TEXT NOT NULL CONSTRAINT payments_currency_valid CHECK (currency IN ('USD', 'VES')),
    rate NUMERIC(14, 4) NOT NULL CONSTRAINT payments_rate_positive CHECK (rate > 0),
    notes TEXT CONSTRAINT payments_notes_length CHECK (notes IS NULL OR char_length(notes) <= 200),
    device_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT payments_business_id_id_key UNIQUE (business_id, id),
    CONSTRAINT payments_invoice_fkey FOREIGN KEY (business_id, invoice_id)
        REFERENCES invoices (business_id, id) ON DELETE RESTRICT,
    CONSTRAINT payments_device_fkey FOREIGN KEY (business_id, device_id)
        REFERENCES devices (business_id, id) ON DELETE RESTRICT
);

CREATE INDEX payments_business_invoice_idx ON payments (business_id, invoice_id, created_at, id);

CREATE OR REPLACE VIEW invoice_summaries AS
SELECT i.id, i.business_id, i.number, i.customer_id, i.status, i.payment_type,
       (i.rate * 10000)::BIGINT AS rate_scaled, (i.tax_percent * 100)::BIGINT AS tax_percent_scaled,
       i.subtotal_usd_cents, i.tax_usd_cents, i.total_usd_cents, i.subtotal_bs_cents, i.tax_bs_cents, i.total_bs_cents,
       i.notes, i.device_id, i.created_at, i.voided_at, i.void_reason,
       pay.usd AS payments_usd_cents,
       pay.bs AS payments_bs_cents,
       CASE WHEN i.status = 'pending' THEN GREATEST(i.total_usd_cents - pay.usd, 0) ELSE 0 END::BIGINT
           AS balance_usd_cents,
       CASE WHEN i.payment_type = 'cash' THEN i.total_usd_cents ELSE pay.usd END::BIGINT AS collected_usd_cents,
       (SELECT count(*) FROM invoice_items it WHERE it.business_id = i.business_id AND it.invoice_id = i.id)
           AS items_count,
       c.first_name AS customer_first_name, c.last_name AS customer_last_name, c.doc_type AS customer_doc_type,
       c.doc_number AS customer_doc_number, c.search_text AS customer_search_text
FROM invoices i
LEFT JOIN customers c ON c.business_id = i.business_id AND c.id = i.customer_id
CROSS JOIN LATERAL (
    SELECT COALESCE(sum(p.amount_usd_cents), 0)::BIGINT AS usd, COALESCE(sum(p.amount_bs_cents), 0)::BIGINT AS bs
    FROM payments p WHERE p.business_id = i.business_id AND p.invoice_id = i.id
) pay;

CREATE OR REPLACE FUNCTION customer_balance_usd_cents(p_business_id UUID, p_customer_id UUID) RETURNS BIGINT
    LANGUAGE sql STABLE AS $$
    SELECT COALESCE(sum(GREATEST(i.total_usd_cents - COALESCE((
        SELECT sum(p.amount_usd_cents) FROM payments p WHERE p.business_id = i.business_id AND p.invoice_id = i.id
    ), 0), 0)), 0)::BIGINT
    FROM invoices i
    WHERE i.business_id = p_business_id AND i.customer_id = p_customer_id AND i.status = 'pending'
$$;
