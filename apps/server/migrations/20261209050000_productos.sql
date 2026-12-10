CREATE TABLE products (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE RESTRICT,
    code TEXT CONSTRAINT products_code_format CHECK (
        code IS NULL OR (char_length(code) BETWEEN 1 AND 64 AND code = upper(code) AND code ~ '^[!-~]([ -~]*[!-~])?$')
    ),
    name TEXT NOT NULL CONSTRAINT products_name_length CHECK (char_length(name) BETWEEN 1 AND 120),
    name_key TEXT NOT NULL,
    search_text TEXT NOT NULL,
    price_usd_cents BIGINT NOT NULL CONSTRAINT products_price_range CHECK (price_usd_cents BETWEEN 0 AND 100000000),
    stock INTEGER NOT NULL DEFAULT 0 CONSTRAINT products_stock_range CHECK (stock BETWEEN 0 AND 1000000000),
    active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT products_business_id_id_key UNIQUE (business_id, id)
);

CREATE UNIQUE INDEX products_code_key ON products (business_id, upper(code)) WHERE code IS NOT NULL;

CREATE INDEX products_business_order_idx ON products (business_id, name_key, id);

CREATE FUNCTION product_sales_count(p_business_id UUID, p_product_id UUID) RETURNS BIGINT
    LANGUAGE sql STABLE AS $$ SELECT 0::BIGINT $$;
