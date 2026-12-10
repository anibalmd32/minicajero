//! IP del cliente para los límites de intentos.

use std::convert::Infallible;

use rocket::Request;
use rocket::request::{FromRequest, Outcome};

/// IP de quien hace la petición, como texto. `desconocida` si no se sabe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientIp(pub String);

impl ClientIp {
    /// IP del socket. Rocket no lee `X-Real-IP` (está desactivado en `build`), así que no se puede falsificar.
    pub fn of(request: &Request<'_>) -> Self {
        let ip = request.remote().map(|remote| remote.ip().to_string());
        Self(ip.unwrap_or_else(|| "desconocida".to_owned()))
    }
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for ClientIp {
    type Error = Infallible;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        Outcome::Success(Self::of(request))
    }
}
