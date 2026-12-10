//! Las rutas públicas que reciben JSON (`activate`, `login`, `link`) se declaran con `format = "json"`.
//! Una petición con otro `Content-Type` (o sin él) cae en estas rutas de menor prioridad y recibe 400.

use rocket::post;

use crate::errors::ApiError;

fn not_json() -> ApiError {
    ApiError::BadRequest {
        message: "El cuerpo debe enviarse como application/json".into(),
        details: None,
    }
}

#[post("/auth/activate", rank = 20)]
pub fn activate_not_json() -> ApiError {
    not_json()
}

#[post("/auth/login", rank = 20)]
pub fn login_not_json() -> ApiError {
    not_json()
}

#[post("/auth/link", rank = 20)]
pub fn link_not_json() -> ApiError {
    not_json()
}
