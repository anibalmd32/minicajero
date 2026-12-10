use crate::errors::{ApiError, ErrorDetails};

pub fn duplicate_code(code: &str) -> ApiError {
    ApiError::Conflict {
        message: format!("Ya existe un producto con el código {code}"),
        details: Some(ErrorDetails::from([(
            "code".to_owned(),
            format!("El código {code} ya está registrado"),
        )])),
    }
}

fn cannot_delete(reason: &str) -> ApiError {
    ApiError::Conflict {
        message: format!(
            "No se puede eliminar el producto porque tiene {reason}. Desactívalo para que no aparezca en nuevas ventas."
        ),
        details: Some(ErrorDetails::from([(
            "active".to_owned(),
            "Desactiva el producto en lugar de eliminarlo".to_owned(),
        )])),
    }
}

/// 409: el producto aparece en ventas.
pub fn in_use(sales: i64) -> ApiError {
    match sales {
        0 => cannot_delete("ventas registradas"),
        1 => cannot_delete("1 venta registrada"),
        sales => cannot_delete(&format!("{sales} ventas registradas")),
    }
}

/// 409: el producto tiene movimientos de stock (el historial no se borra).
pub fn has_movements() -> ApiError {
    cannot_delete("movimientos de stock registrados")
}
