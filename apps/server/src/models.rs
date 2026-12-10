//! Valores enumerados de la plataforma, con su forma de texto en la base y en la API.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

macro_rules! text_enum {
    ($(#[$doc:meta])* $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
        #[ts(export)]
        pub enum $name {
            $(#[serde(rename = $text)] $variant),+
        }

        impl $name {
            /// Todos los valores, en el orden en que se muestran en los errores.
            pub const ALL: &'static [&'static str] = &[$($text),+];

            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            pub fn parse(text: &str) -> Option<Self> {
                match text {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

text_enum!(
    /// Plataforma de un dispositivo.
    Platform { Web => "web", Windows => "windows", Android => "android" }
);

text_enum!(
    /// Rol de un usuario. La primera versión solo crea dueños.
    UserRole { Owner => "owner", Cashier => "cashier" }
);

text_enum!(
    /// Cómo se dio de alta un dispositivo.
    DeviceOrigin { Activation => "activation", Login => "login", Link => "link" }
);

text_enum!(
    /// Moneda en la que se muestra el monto principal.
    DisplayCurrency { Usd => "USD", Ves => "VES" }
);

text_enum!(
    /// Modo de tasa: `auto` usa la oficial sincronizada; `manual`, la fijada por el negocio.
    RateMode { Auto => "auto", Manual => "manual" }
);

text_enum!(
    /// Origen de una tasa registrada.
    RateSource { Api => "api", Manual => "manual" }
);

text_enum!(
    /// Tipo de documento: cédula venezolana (V), extranjera (E) o RIF jurídico (J).
    DocType { V => "V", E => "E", J => "J" }
);

text_enum!(
    /// Qué le pasó a un registro en un evento `*.changed`.
    ChangeAction { Created => "created", Updated => "updated", Deleted => "deleted" }
);

text_enum!(
    /// Motivo de un movimiento de stock.
    StockReason { Sale => "sale", Void => "void", Adjustment => "adjustment", Initial => "initial", Import => "import" }
);

text_enum!(
    /// Estado de una factura: `paid` pagada, `pending` fiada con saldo, `void` anulada.
    InvoiceStatus { Paid => "paid", Pending => "pending", Void => "void" }
);

text_enum!(
    /// Condición de pago: `cash` contado, `credit` fiado.
    PaymentType { Cash => "cash", Credit => "credit" }
);

text_enum!(
    /// Moneda en que se recibió un abono.
    PaymentCurrency { Usd => "USD", Ves => "VES" }
);
