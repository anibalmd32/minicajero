//! Acceso a datos: el único lugar con SQL.
//!
//! Convenciones:
//! - Cada función recibe la conexión o la transacción que abrió el servicio; ningún repositorio abre transacciones.
//! - Toda función que lee o escribe datos de un negocio recibe `&BusinessScope` y filtra por su `business_id`.
//!   Las únicas búsquedas globales son las que descubren el negocio (token de dispositivo, correo al entrar,
//!   claves y códigos por su hash) y las de `mc-admin`; su nombre y su documentación lo dicen.

pub mod activation_keys;
pub mod app_meta;
pub mod business_events;
pub mod businesses;
pub mod counters;
pub mod customers;
pub mod dashboard;
pub mod devices;
pub mod exchange_rates;
pub mod export;
pub mod health;
pub mod idempotency_keys;
pub mod invoices;
pub mod legacy_import;
pub mod legacy_import_checks;
pub mod link_codes;
pub mod manual_rates;
pub mod payments;
pub mod products;
pub mod settings;
pub mod snapshots;
pub mod stock;
pub mod stock_movements;
pub mod users;
