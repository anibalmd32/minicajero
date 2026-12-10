CREATE TABLE customers (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE RESTRICT,
    first_name TEXT NOT NULL CONSTRAINT customers_first_name_length CHECK (char_length(first_name) BETWEEN 1 AND 60),
    last_name TEXT NOT NULL CONSTRAINT customers_last_name_length CHECK (char_length(last_name) BETWEEN 1 AND 60),
    first_name_key TEXT NOT NULL,
    last_name_key TEXT NOT NULL,
    search_text TEXT NOT NULL,
    doc_type TEXT NOT NULL CONSTRAINT customers_doc_type_valid CHECK (doc_type IN ('V', 'E', 'J')),
    doc_number TEXT NOT NULL CONSTRAINT customers_doc_number_digits CHECK (doc_number ~ '^[0-9]{5,10}$'),
    phone TEXT CONSTRAINT customers_phone_length CHECK (phone IS NULL OR char_length(phone) BETWEEN 7 AND 16),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT customers_business_id_id_key UNIQUE (business_id, id),
    CONSTRAINT customers_document_key UNIQUE (business_id, doc_type, doc_number)
);

CREATE INDEX customers_business_order_idx ON customers (business_id, first_name_key, last_name_key, id);

CREATE FUNCTION customer_balance_usd_cents(p_business_id UUID, p_customer_id UUID) RETURNS BIGINT
    LANGUAGE sql STABLE AS $$ SELECT 0::BIGINT $$;

CREATE FUNCTION customer_invoice_count(p_business_id UUID, p_customer_id UUID) RETURNS BIGINT
    LANGUAGE sql STABLE AS $$ SELECT 0::BIGINT $$;

CREATE FUNCTION customer_matches_terms(
    p_doc_type TEXT, p_doc_number TEXT, p_search_text TEXT, p_phone TEXT,
    p_doc_types TEXT[], p_doc_prefixes TEXT[], p_text_patterns TEXT[], p_doc_digits TEXT[], p_phone_digits TEXT[]
) RETURNS BOOLEAN LANGUAGE sql IMMUTABLE AS $$
    SELECT NOT EXISTS (
        SELECT 1 FROM unnest(p_doc_types, p_doc_prefixes, p_text_patterns, p_doc_digits, p_phone_digits)
            AS t(doc_type, doc_prefix, text_pattern, doc_digits, phone_digits)
        WHERE NOT CASE WHEN t.doc_type <> ''
            THEN p_doc_type = t.doc_type AND ltrim(p_doc_number, '0') LIKE t.doc_prefix
            ELSE p_search_text LIKE t.text_pattern
                OR (t.doc_digits <> '' AND p_doc_number LIKE t.doc_digits)
                OR (t.phone_digits <> '' AND COALESCE(p_phone LIKE t.phone_digits, false))
        END
    )
$$;
