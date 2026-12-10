//! IP del cliente para los límites de intentos.

use std::convert::Infallible;
use std::net::IpAddr;

use rocket::Request;
use rocket::request::{FromRequest, Outcome};

use crate::config::AppConfig;

/// IP de quien hace la petición, como texto. `desconocida` si no se sabe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientIp(pub String);

/// IP real: si la conexión viene de un proxy de confianza, la última IP de `X-Forwarded-For` que no sea
/// de un proxy de confianza; si no, la del socket. Rocket no lee `X-Real-IP` (desactivado en `build`).
pub fn real_ip(remote: Option<IpAddr>, forwarded_for: Option<&str>, trusted: &[IpAddr]) -> Option<IpAddr> {
    let remote = remote?;
    if !trusted.contains(&remote) {
        return Some(remote);
    }
    let chain = forwarded_for.unwrap_or_default().split(',').rev();
    let first_untrusted = chain
        .filter_map(|ip| ip.trim().parse::<IpAddr>().ok())
        .find(|ip| !trusted.contains(ip));
    Some(first_untrusted.unwrap_or(remote))
}

impl ClientIp {
    pub fn of(request: &Request<'_>) -> Self {
        let trusted = request
            .rocket()
            .state::<AppConfig>()
            .map(|config| config.trusted_proxies.as_slice())
            .unwrap_or_default();
        let forwarded = request.headers().get_one("X-Forwarded-For");
        let ip = real_ip(request.remote().map(|remote| remote.ip()), forwarded, trusted);
        Self(ip.map_or_else(|| "desconocida".to_owned(), |ip| ip.to_string()))
    }
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for ClientIp {
    type Error = Infallible;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        Outcome::Success(Self::of(request))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn solo_cree_en_x_forwarded_for_si_viene_del_proxy() {
        let proxy = [ip("172.18.0.2")];
        let spoofed = Some("1.1.1.1");
        assert_eq!(real_ip(Some(ip("8.8.8.8")), spoofed, &proxy), Some(ip("8.8.8.8")));
        assert_eq!(
            real_ip(Some(ip("172.18.0.2")), Some("1.1.1.1, 9.9.9.9"), &proxy),
            Some(ip("9.9.9.9"))
        );
        assert_eq!(real_ip(Some(ip("172.18.0.2")), None, &proxy), Some(ip("172.18.0.2")));
        assert_eq!(
            real_ip(Some(ip("172.18.0.2")), Some("basura"), &proxy),
            Some(ip("172.18.0.2"))
        );
    }
}
