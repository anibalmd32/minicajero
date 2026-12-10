use super::document_of;
use super::validation::CustomerData;
use crate::errors::{ApiError, ErrorDetails};

/// 409: el documento ya es de otro cliente del negocio.
pub fn duplicate_document(data: &CustomerData) -> ApiError {
    let document = document_of(data.doc_type, &data.doc_number);
    ApiError::Conflict {
        message: format!("Ya existe un cliente con el documento {document}"),
        details: Some(ErrorDetails::from([(
            "doc_number".to_owned(),
            format!("El documento {document} ya está registrado"),
        )])),
    }
}

/// 409: el cliente tiene facturas (0 cuando se detecta por la clave foránea y no se sabe cuántas).
pub fn has_invoices(count: i64) -> ApiError {
    let label = match count {
        0 => "facturas registradas".to_owned(),
        1 => "1 factura registrada".to_owned(),
        count => format!("{count} facturas registradas"),
    };
    ApiError::Conflict {
        message: format!("No se puede eliminar el cliente porque tiene {label}"),
        details: None,
    }
}
