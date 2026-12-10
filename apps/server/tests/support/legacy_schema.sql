CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, name TEXT NOT NULL, applied_at TEXT NOT NULL DEFAULT '2026-01-01T00:00:00.000Z') STRICT;
INSERT INTO schema_migrations (version, name) VALUES (1, 'esquema_inicial'), (2, 'clientes_claves_busqueda'),
  (3, 'inventario_busqueda_movimientos_stock_bajo'), (4, 'texto_busqueda_normalizado'), (5, 'facturas_motivo_anulacion'),
  (6, 'abonos_sin_reutilizar_ids'), (7, 'acceso_usuario_sesiones');
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL DEFAULT '') STRICT, WITHOUT ROWID;
CREATE TABLE exchange_rates (id INTEGER PRIMARY KEY, rate REAL NOT NULL, source TEXT NOT NULL, api_date TEXT,
  created_at TEXT NOT NULL DEFAULT '', last_checked_at TEXT NOT NULL DEFAULT '') STRICT;
CREATE TABLE customers (id INTEGER PRIMARY KEY, first_name TEXT NOT NULL, last_name TEXT NOT NULL, doc_type TEXT NOT NULL,
  doc_number TEXT NOT NULL, phone TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
  first_name_key TEXT NOT NULL DEFAULT '', last_name_key TEXT NOT NULL DEFAULT '', search_text TEXT NOT NULL DEFAULT '',
  UNIQUE (doc_type, doc_number)) STRICT;
CREATE TABLE products (id INTEGER PRIMARY KEY, code TEXT UNIQUE COLLATE NOCASE, name TEXT NOT NULL,
  price_usd_cents INTEGER NOT NULL, stock INTEGER NOT NULL DEFAULT 0, active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL, updated_at TEXT NOT NULL, name_key TEXT NOT NULL DEFAULT '', search_text TEXT NOT NULL DEFAULT '') STRICT;
CREATE TABLE invoices (id INTEGER PRIMARY KEY, number INTEGER NOT NULL UNIQUE, customer_id INTEGER REFERENCES customers (id),
  status TEXT NOT NULL, payment_type TEXT NOT NULL, rate REAL NOT NULL, tax_percent REAL NOT NULL DEFAULT 0,
  subtotal_usd_cents INTEGER NOT NULL, tax_usd_cents INTEGER NOT NULL, total_usd_cents INTEGER NOT NULL,
  subtotal_bs_cents INTEGER NOT NULL, tax_bs_cents INTEGER NOT NULL, total_bs_cents INTEGER NOT NULL, notes TEXT,
  created_at TEXT NOT NULL, voided_at TEXT, void_reason TEXT) STRICT;
CREATE TABLE invoice_items (id INTEGER PRIMARY KEY, invoice_id INTEGER NOT NULL REFERENCES invoices (id),
  product_id INTEGER NOT NULL REFERENCES products (id), product_name TEXT NOT NULL, quantity INTEGER NOT NULL,
  unit_price_usd_cents INTEGER NOT NULL, unit_price_bs_cents INTEGER NOT NULL, line_total_usd_cents INTEGER NOT NULL,
  line_total_bs_cents INTEGER NOT NULL) STRICT;
CREATE TABLE payments (id INTEGER PRIMARY KEY AUTOINCREMENT, invoice_id INTEGER NOT NULL REFERENCES invoices (id),
  amount_usd_cents INTEGER NOT NULL, amount_bs_cents INTEGER NOT NULL, currency TEXT NOT NULL, rate REAL NOT NULL,
  notes TEXT, created_at TEXT NOT NULL) STRICT;
CREATE TABLE stock_movements (id INTEGER PRIMARY KEY, product_id INTEGER NOT NULL REFERENCES products (id),
  delta INTEGER NOT NULL, stock_after INTEGER NOT NULL, reason TEXT, created_at TEXT NOT NULL) STRICT;
CREATE TABLE app_user (id INTEGER PRIMARY KEY, username TEXT NOT NULL, password_hash TEXT NOT NULL, password_salt TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '') STRICT;
CREATE TABLE app_session (token_hash TEXT PRIMARY KEY, created_at TEXT NOT NULL DEFAULT '', expires_at TEXT NOT NULL) STRICT, WITHOUT ROWID;
