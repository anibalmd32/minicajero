//! Reglas puras de MiniCajero, sin dependencias de Rocket ni de la base de datos.
//! Ninguna función usa coma flotante: los montos son enteros y los decimales se leen como texto.

pub mod dates;
pub mod decimal;
pub mod documents;
pub mod money;
pub mod payments;
pub mod product_code;
pub mod sales;
pub mod text;
pub mod validation;

pub use decimal::Decimal;
pub use money::{BsCents, MoneyError, Percent, Rate, UsdCents};
