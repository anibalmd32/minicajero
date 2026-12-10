CREATE TABLE invoices (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE RESTRICT,
    number BIGINT NOT NULL CONSTRAINT invoices_number_positive CHECK (number > 0),
    customer_id UUID,
    status TEXT NOT NULL CONSTRAINT invoices_status_valid CHECK (status IN ('paid', 'pending', 'void')),
    payment_type TEXT NOT NULL CONSTRAINT invoices_payment_type_valid CHECK (payment_type IN ('cash', 'credit')),
    rate NUMERIC(14, 4) NOT NULL CONSTRAINT invoices_rate_positive CHECK (rate > 0),
    tax_percent NUMERIC(5, 2) NOT NULL DEFAULT 0 CONSTRAINT invoices_tax_percent_range CHECK (tax_percent BETWEEN 0 AND 100),
    subtotal_usd_cents BIGINT NOT NULL CONSTRAINT invoices_subtotal_usd_nonnegative CHECK (subtotal_usd_cents >= 0),
    tax_usd_cents BIGINT NOT NULL CONSTRAINT invoices_tax_usd_nonnegative CHECK (tax_usd_cents >= 0),
    total_usd_cents BIGINT NOT NULL CONSTRAINT invoices_total_usd_nonnegative CHECK (total_usd_cents >= 0),
    subtotal_bs_cents BIGINT NOT NULL CONSTRAINT invoices_subtotal_bs_nonnegative CHECK (subtotal_bs_cents >= 0),
    tax_bs_cents BIGINT NOT NULL CONSTRAINT invoices_tax_bs_nonnegative CHECK (tax_bs_cents >= 0),
    total_bs_cents BIGINT NOT NULL CONSTRAINT invoices_total_bs_nonnegative CHECK (total_bs_cents >= 0),
    notes TEXT CONSTRAINT invoices_notes_length CHECK (notes IS NULL OR char_length(notes) <= 500),
    device_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    voided_at TIMESTAMPTZ,
    void_reason TEXT CONSTRAINT invoices_void_reason_length
        CHECK (void_reason IS NULL OR char_length(btrim(void_reason)) BETWEEN 1 AND 200),
    CONSTRAINT invoices_business_id_id_key UNIQUE (business_id, id),
    CONSTRAINT invoices_number_key UNIQUE (business_id, number),
    CONSTRAINT invoices_credit_requires_customer CHECK (payment_type = 'cash' OR customer_id IS NOT NULL),
    CONSTRAINT invoices_cash_is_paid_or_void CHECK (payment_type = 'credit' OR status IN ('paid', 'void')),
    CONSTRAINT invoices_void_has_date CHECK ((status = 'void') = (voided_at IS NOT NULL)),
    CONSTRAINT invoices_usd_total CHECK (total_usd_cents = subtotal_usd_cents + tax_usd_cents),
    CONSTRAINT invoices_bs_total CHECK (total_bs_cents = subtotal_bs_cents + tax_bs_cents),
    CONSTRAINT invoices_customer_fkey FOREIGN KEY (business_id, customer_id)
        REFERENCES customers (business_id, id) ON DELETE RESTRICT,
    CONSTRAINT invoices_device_fkey FOREIGN KEY (business_id, device_id)
        REFERENCES devices (business_id, id) ON DELETE RESTRICT
);

CREATE INDEX invoices_business_created_idx ON invoices (business_id, created_at DESC, id DESC);
CREATE INDEX invoices_business_customer_idx ON invoices (business_id, customer_id, created_at, id);
CREATE INDEX invoices_business_status_idx ON invoices (business_id, status, created_at, id);

CREATE TABLE invoice_items (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE RESTRICT,
    invoice_id UUID NOT NULL,
    line_number INTEGER NOT NULL CONSTRAINT invoice_items_line_number_range CHECK (line_number BETWEEN 1 AND 200),
    product_id UUID NOT NULL,
    product_name TEXT NOT NULL CONSTRAINT invoice_items_product_name_length
        CHECK (char_length(product_name) BETWEEN 1 AND 120),
    quantity INTEGER NOT NULL CONSTRAINT invoice_items_quantity_positive CHECK (quantity > 0),
    unit_price_usd_cents BIGINT NOT NULL CONSTRAINT invoice_items_unit_usd_nonnegative CHECK (unit_price_usd_cents >= 0),
    unit_price_bs_cents BIGINT NOT NULL CONSTRAINT invoice_items_unit_bs_nonnegative CHECK (unit_price_bs_cents >= 0),
    line_total_usd_cents BIGINT NOT NULL CONSTRAINT invoice_items_line_usd_nonnegative CHECK (line_total_usd_cents >= 0),
    line_total_bs_cents BIGINT NOT NULL CONSTRAINT invoice_items_line_bs_nonnegative CHECK (line_total_bs_cents >= 0),
    CONSTRAINT invoice_items_business_id_id_key UNIQUE (business_id, id),
    CONSTRAINT invoice_items_line_key UNIQUE (business_id, invoice_id, line_number),
    CONSTRAINT invoice_items_invoice_fkey FOREIGN KEY (business_id, invoice_id)
        REFERENCES invoices (business_id, id) ON DELETE RESTRICT,
    CONSTRAINT invoice_items_product_fkey FOREIGN KEY (business_id, product_id)
        REFERENCES products (business_id, id) ON DELETE RESTRICT
);

CREATE INDEX invoice_items_business_product_idx ON invoice_items (business_id, product_id);

ALTER TABLE stock_movements
    ADD CONSTRAINT stock_movements_invoice_fkey FOREIGN KEY (business_id, invoice_id)
        REFERENCES invoices (business_id, id) ON DELETE RESTRICT;

CREATE INDEX stock_movements_business_invoice_idx ON stock_movements (business_id, invoice_id)
    WHERE invoice_id IS NOT NULL;

CREATE OR REPLACE FUNCTION customer_invoice_count(p_business_id UUID, p_customer_id UUID) RETURNS BIGINT
    LANGUAGE sql STABLE AS $$
    SELECT count(*) FROM invoices WHERE business_id = p_business_id AND customer_id = p_customer_id
$$;

CREATE OR REPLACE FUNCTION product_sales_count(p_business_id UUID, p_product_id UUID) RETURNS BIGINT
    LANGUAGE sql STABLE AS $$
    SELECT count(*) FROM invoice_items WHERE business_id = p_business_id AND product_id = p_product_id
$$;

CREATE OR REPLACE FUNCTION customer_balance_usd_cents(p_business_id UUID, p_customer_id UUID) RETURNS BIGINT
    LANGUAGE sql STABLE AS $$
    SELECT COALESCE(sum(i.total_usd_cents), 0)::BIGINT
    FROM invoices i
    WHERE i.business_id = p_business_id AND i.customer_id = p_customer_id AND i.status = 'pending'
$$;


CREATE VIEW invoice_summaries AS
SELECT i.id, i.business_id, i.number, i.customer_id, i.status, i.payment_type,
       (i.rate * 10000)::BIGINT AS rate_scaled, (i.tax_percent * 100)::BIGINT AS tax_percent_scaled,
       i.subtotal_usd_cents, i.tax_usd_cents, i.total_usd_cents, i.subtotal_bs_cents, i.tax_bs_cents, i.total_bs_cents,
       i.notes, i.device_id, i.created_at, i.voided_at, i.void_reason,
       0::BIGINT AS payments_usd_cents,
       0::BIGINT AS payments_bs_cents,
       CASE WHEN i.status = 'pending' THEN i.total_usd_cents ELSE 0 END::BIGINT AS balance_usd_cents,
       CASE WHEN i.payment_type = 'cash' THEN i.total_usd_cents ELSE 0 END::BIGINT AS collected_usd_cents,
       (SELECT count(*) FROM invoice_items it WHERE it.business_id = i.business_id AND it.invoice_id = i.id)
           AS items_count,
       c.first_name AS customer_first_name, c.last_name AS customer_last_name, c.doc_type AS customer_doc_type,
       c.doc_number AS customer_doc_number, c.search_text AS customer_search_text
FROM invoices i
LEFT JOIN customers c ON c.business_id = i.business_id AND c.id = i.customer_id;

CREATE FUNCTION invoice_matches_terms(
    p_number BIGINT, p_doc_type TEXT, p_doc_number TEXT, p_search_text TEXT, p_terms JSONB
) RETURNS BOOLEAN LANGUAGE sql IMMUTABLE AS $$
    SELECT NOT EXISTS (
        SELECT 1 FROM jsonb_to_recordset(p_terms) AS t(kind TEXT, num BIGINT, doc_type TEXT, pattern TEXT)
        WHERE NOT COALESCE(CASE t.kind
            WHEN 'number' THEN p_number = t.num OR p_doc_number LIKE t.pattern
            WHEN 'document' THEN p_doc_type = t.doc_type AND ltrim(p_doc_number, '0') LIKE t.pattern
            ELSE p_search_text LIKE t.pattern
        END, false)
    )
$$;

CREATE FUNCTION filtered_invoices(
    p_business_id UUID, p_terms JSONB, p_status TEXT, p_payment_type TEXT, p_customer_id UUID,
    p_from TIMESTAMPTZ, p_until TIMESTAMPTZ
) RETURNS SETOF invoice_summaries LANGUAGE sql STABLE AS $$
    SELECT s.* FROM invoice_summaries s
    WHERE s.business_id = p_business_id
      AND invoice_matches_terms(s.number, s.customer_doc_type, s.customer_doc_number, s.customer_search_text, p_terms)
      AND (p_status IS NULL OR s.status = p_status)
      AND (p_payment_type IS NULL OR s.payment_type = p_payment_type)
      AND (p_customer_id IS NULL OR s.customer_id = p_customer_id)
      AND (p_from IS NULL OR s.created_at >= p_from)
      AND (p_until IS NULL OR s.created_at < p_until)
$$;

CREATE FUNCTION filtered_invoice_amounts(
    p_business_id UUID, p_terms JSONB, p_status TEXT, p_payment_type TEXT, p_customer_id UUID,
    p_from TIMESTAMPTZ, p_until TIMESTAMPTZ
) RETURNS TABLE (
    voided BOOLEAN, subtotal_usd BIGINT, tax_usd BIGINT, total_usd BIGINT, subtotal_bs BIGINT, tax_bs BIGINT,
    total_bs BIGINT, payments_usd BIGINT, collected_usd BIGINT, balance_usd_cents BIGINT
) LANGUAGE sql STABLE AS $$
    SELECT f.status = 'void',
           CASE WHEN f.status = 'void' THEN 0 ELSE f.subtotal_usd_cents END,
           CASE WHEN f.status = 'void' THEN 0 ELSE f.tax_usd_cents END,
           CASE WHEN f.status = 'void' THEN 0 ELSE f.total_usd_cents END,
           CASE WHEN f.status = 'void' THEN 0 ELSE f.subtotal_bs_cents END,
           CASE WHEN f.status = 'void' THEN 0 ELSE f.tax_bs_cents END,
           CASE WHEN f.status = 'void' THEN 0 ELSE f.total_bs_cents END,
           CASE WHEN f.status = 'void' THEN 0 ELSE f.payments_usd_cents END,
           CASE WHEN f.status = 'void' THEN 0 ELSE f.collected_usd_cents END,
           f.balance_usd_cents
    FROM filtered_invoices(p_business_id, p_terms, p_status, p_payment_type, p_customer_id, p_from, p_until) f
$$;
