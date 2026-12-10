INSERT INTO settings (key, value) VALUES ('business_name', 'Bodega Vieja'), ('business_rif', 'J-12345678-9'),
  ('business_address', ''), ('business_phone', ''), ('tax_percent', '16'), ('display_currency', 'VES'),
  ('rate_mode', 'manual'), ('low_stock_threshold', '3');
INSERT INTO app_user (id, username, password_hash, password_salt) VALUES (1, 'admin', 'secreto-hash', 'sal');
INSERT INTO exchange_rates (rate, source) VALUES (36.5, 'manual');
INSERT INTO customers (id, first_name, last_name, doc_type, doc_number, phone, created_at, updated_at, search_text) VALUES
  (1, 'José', 'Núñez', 'V', '12345678', '04141234567', '2026-01-02T10:00:00.000Z', '2026-01-02T10:00:00.000Z', 'clave vieja'),
  (2, 'Ana', 'Pérez', 'E', '87654321', NULL, '2026-01-03T10:00:00.000Z', '2026-01-03T10:00:00.000Z', '');
INSERT INTO products (id, code, name, price_usd_cents, stock, active, created_at, updated_at) VALUES
  (1, 'HAR-1', 'Harina PAN', 125, 7, 1, '2026-01-01T09:00:00.000Z', '2026-01-05T09:00:00.000Z'),
  (2, NULL, 'Queso', 500, 1, 1, '2026-01-01T09:00:00.000Z', '2026-01-05T09:00:00.000Z'),
  (3, '7591234567890', 'Arroz viejo', 99, 0, 0, '2026-01-01T09:00:00.000Z', '2026-01-01T09:00:00.000Z');
INSERT INTO invoices VALUES
  (1, 1, NULL, 'paid', 'cash', 36.5, 16, 375, 60, 435, 13688, 2190, 15878, 'Mostrador', '2026-01-04T23:30:00.000Z', NULL, NULL),
  (2, 2, 1, 'pending', 'credit', 36.5021, 0, 1000, 0, 1000, 36502, 0, 36502, NULL, '2026-01-05T12:00:00.000Z', NULL, NULL),
  (3, 3, 2, 'void', 'credit', 40, 0, 500, 0, 500, 20000, 0, 20000, NULL, '2026-01-06T12:00:00.000Z', '2026-01-06T13:00:00.000Z', 'Error');
INSERT INTO invoice_items (invoice_id, product_id, product_name, quantity, unit_price_usd_cents, unit_price_bs_cents,
  line_total_usd_cents, line_total_bs_cents) VALUES
  (1, 1, 'Harina PAN', 3, 125, 4563, 375, 13688),
  (2, 2, 'Queso', 2, 500, 18251, 1000, 36502),
  (3, 2, 'Queso', 1, 500, 20000, 500, 20000);
INSERT INTO payments (invoice_id, amount_usd_cents, amount_bs_cents, currency, rate, notes, created_at) VALUES
  (2, 400, 14600, 'VES', 36.5, 'Pago móvil', '2026-01-07T12:00:00.000Z'),
  (3, 100, 4000, 'USD', 40, NULL, '2026-01-06T12:30:00.000Z');
INSERT INTO stock_movements (product_id, delta, stock_after, reason, created_at) VALUES
  (1, 10, 10, 'Stock inicial', '2026-01-01T09:00:00.000Z'),
  (2, 3, 3, 'Stock inicial', '2026-01-01T09:00:00.000Z'),
  (1, -3, 7, 'Venta factura #1', '2026-01-04T23:30:00.000Z'),
  (2, -2, 1, 'Venta factura #2', '2026-01-05T12:00:00.000Z'),
  (2, -1, 0, 'Venta factura #3', '2026-01-06T12:00:00.000Z'),
  (2, 1, 1, 'Anulación factura #3', '2026-01-06T13:00:00.000Z'),
  (3, 5, 5, NULL, '2026-01-01T09:00:00.000Z'),
  (3, -5, 0, 'Merma por humedad', '2026-01-02T09:00:00.000Z');
