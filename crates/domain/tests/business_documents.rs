#![allow(clippy::unwrap_used)]

use minicajero_domain::documents::{is_business_phone, normalize_business_rif};
use minicajero_domain::text::{is_js_whitespace, js_trim};

#[test]
fn normaliza_el_rif_del_negocio_al_formato_l_nnnnnnnn_d() {
    for rif in ["j123456789", "J-123456789", "J12345678-9", "j-12345678-9"] {
        assert_eq!(normalize_business_rif(rif).as_deref(), Some("J-12345678-9"), "{rif}");
    }
    assert_eq!(normalize_business_rif("v-5123456-7").as_deref(), Some("V-05123456-7"));
    assert_eq!(normalize_business_rif("G-12345-6").as_deref(), Some("G-00012345-6"));
}

#[test]
fn rechaza_rif_sin_verificador_con_demasiados_digitos_o_letra_ajena() {
    for rif in [
        "J-1234",
        "J-1234567890",
        "X123",
        "J--12345678-9",
        "J-12345678--9",
        "J-1234ñ5678-9",
        "",
    ] {
        assert_eq!(normalize_business_rif(rif), None, "{rif}");
    }
}

#[test]
fn el_telefono_del_negocio_exige_siete_digitos() {
    for phone in ["((((((((", "12-34-56", "abc", "+", "123456789012345678901"] {
        assert!(!is_business_phone(phone), "{phone}");
    }
    for phone in ["+58 (412) 123.45.67", "0412-1234567", "1234567"] {
        assert!(is_business_phone(phone), "{phone}");
    }
}

#[test]
fn js_trim_recorta_como_javascript() {
    assert_eq!(js_trim("\u{FEFF} hola \t\n"), "hola");
    assert_eq!(js_trim("\u{85}hola\u{85}"), "\u{85}hola\u{85}");
    assert_eq!(js_trim("\u{3000}\u{2028}x\u{A0}"), "x");
    assert!(is_js_whitespace('\u{FEFF}'));
    assert!(!is_js_whitespace('\u{85}'));
}
