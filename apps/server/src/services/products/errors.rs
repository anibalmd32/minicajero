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

pub fn in_use(sales: i64) -> ApiError {
    let reason = match sales {
        1 => "1 venta registrada".to_owned(),
        sales => format!("{sales} ventas registradas"),
    };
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
