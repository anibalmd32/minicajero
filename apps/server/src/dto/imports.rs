use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Resumen de una importación desde 1.x (respuesta de `POST /import/legacy` y contenido de `data.imported`):
/// cuántas filas se importaron. Al recibir el evento, los clientes recargan todos sus datos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportSummary {
    pub customers: i64,
    pub products: i64,
    pub invoices: i64,
    pub invoice_items: i64,
    pub payments: i64,
    pub stock_movements: i64,
}
