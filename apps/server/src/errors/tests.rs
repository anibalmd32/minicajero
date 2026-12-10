use super::*;

#[test]
fn cada_variante_tiene_su_estado() {
    let bad = ApiError::BadRequest {
        message: "Datos inválidos".into(),
        details: None,
    };
    assert_eq!(bad.status(), Status::BadRequest);
    assert_eq!(ApiError::Unauthorized("x".into()).status(), Status::Unauthorized);
    assert_eq!(ApiError::NotFound("x".into()).status(), Status::NotFound);
    assert_eq!(ApiError::TooManyRequests("x".into()).status(), Status::TooManyRequests);
    assert_eq!(ApiError::Internal("x".into()).status(), Status::InternalServerError);
}

#[test]
fn el_error_interno_no_expone_la_causa() {
    let body = ApiError::Internal("contraseña de la base".into()).body();
    assert_eq!(body.error, "Error interno del servidor");
}

#[test]
fn omite_detalles_vacios() {
    let conflict = ApiError::Conflict {
        message: "Ya existe".into(),
        details: Some(ErrorDetails::new()),
    };
    let json = serde_json::to_value(conflict.body()).unwrap();
    assert_eq!(json, serde_json::json!({ "error": "Ya existe" }));
}

#[test]
fn una_clave_en_curso_responde_409_y_pide_reintentar_en_un_segundo() {
    let busy = ApiError::IdempotencyInProgress;
    assert_eq!(busy.status(), Status::Conflict);
    assert_eq!(busy.retry_after_seconds(), Some(1));
    assert_eq!(ApiError::NotFound("x".into()).retry_after_seconds(), None);
}
