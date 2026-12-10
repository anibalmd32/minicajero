CREATE TABLE stock_movements (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    business_id UUID NOT NULL REFERENCES businesses (id) ON DELETE RESTRICT,
    product_id UUID NOT NULL,
    delta INTEGER NOT NULL CONSTRAINT stock_movements_delta_nonzero CHECK (delta <> 0),
    stock_after INTEGER NOT NULL CONSTRAINT stock_movements_stock_after_nonnegative CHECK (stock_after >= 0),
    reason TEXT NOT NULL CONSTRAINT stock_movements_reason_valid
        CHECK (reason IN ('sale', 'void', 'adjustment', 'initial', 'import')),
    note TEXT CONSTRAINT stock_movements_note_length CHECK (note IS NULL OR char_length(note) <= 200),
    invoice_id UUID,
    device_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT stock_movements_business_id_id_key UNIQUE (business_id, id),
    CONSTRAINT stock_movements_product_fkey FOREIGN KEY (business_id, product_id)
        REFERENCES products (business_id, id) ON DELETE RESTRICT,
    CONSTRAINT stock_movements_device_fkey FOREIGN KEY (business_id, device_id)
        REFERENCES devices (business_id, id) ON DELETE RESTRICT
);

CREATE INDEX stock_movements_business_created_idx ON stock_movements (business_id, created_at DESC, id DESC);
CREATE INDEX stock_movements_product_created_idx ON stock_movements (product_id, created_at DESC, id DESC);

CREATE VIEW stock_movement_details AS
SELECT m.id, m.business_id, m.product_id, p.name AS product_name, m.delta, m.stock_after, m.reason, m.note,
       m.invoice_id, m.device_id, d.name AS device_name, m.created_at
FROM stock_movements m
JOIN products p ON p.business_id = m.business_id AND p.id = m.product_id
LEFT JOIN devices d ON d.business_id = m.business_id AND d.id = m.device_id;
