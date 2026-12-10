CREATE INDEX customers_business_order_c_idx
    ON customers (business_id, first_name_key COLLATE "C", last_name_key COLLATE "C", id);

CREATE INDEX products_business_order_c_idx ON products (business_id, name_key COLLATE "C", id);
