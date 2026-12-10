use minicajero_domain::Decimal;

use super::STOCK_MAX;
use crate::errors::{ApiError, ErrorDetails};

fn units(count: i32) -> String {
    match count {
        1 => "1 unidad".to_owned(),
        count => format!("{count} unidades"),
    }
}

/// 409: el stock quedaría negativo.
pub fn insufficient_stock(available: i32, requested: i32) -> ApiError {
    ApiError::Conflict {
        message: format!(
            "Stock insuficiente: hay {} y se intentan retirar {}",
            units(available),
            units(requested)
        ),
        details: Some(ErrorDetails::from([(
            "delta".to_owned(),
            format!("Como máximo puedes retirar {}", units(available)),
        )])),
    }
}

/// 400: el stock superaría el máximo.
pub fn stock_max_exceeded() -> ApiError {
    let max = Decimal::from_integer(STOCK_MAX.into()).to_es_ve();
    ApiError::BadRequest {
        message: "Revisa el ajuste de stock".into(),
        details: Some(ErrorDetails::from([(
            "delta".to_owned(),
            format!("El stock resultante no puede superar {max} unidades"),
        )])),
    }
}

/// 400: un cambio de stock de 0 unidades.
pub fn zero_delta() -> ApiError {
    ApiError::BadRequest {
        message: "Revisa el ajuste de stock".into(),
        details: Some(ErrorDetails::from([(
            "delta".to_owned(),
            "Debe ser distinto de 0".to_owned(),
        )])),
    }
}
