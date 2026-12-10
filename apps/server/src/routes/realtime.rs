use rocket::request::{FromRequest, Outcome};
use rocket::{Request, State, get};
use rocket_ws::{Channel, WebSocket};
use sqlx::PgPool;

use crate::config::AppConfig;
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::guards::request_origin::is_allowed_origin;
use crate::realtime::connections::ConnectionRegistry;
use crate::realtime::handshake::socket_config;
use crate::realtime::socket::{SocketContext, serve};

/// Un navegador de otro sitio no puede abrir el WebSocket: si llega `Origin`, debe estar permitido.
pub struct AllowedOrigin;

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AllowedOrigin {
    type Error = ApiError;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let config = request.rocket().state::<AppConfig>();
        let allowed = match (request.headers().get_one("Origin"), config) {
            (None, _) => true,
            (Some(origin), Some(config)) => is_allowed_origin(request, config, origin),
            (Some(_), None) => false,
        };
        if allowed {
            return Outcome::Success(Self);
        }
        let error = ApiError::Forbidden("Origen no permitido".into());
        crate::guards::guard_error::GuardError::remember(request, error.clone());
        Outcome::Error((error.status(), error))
    }
}

#[get("/realtime?<since>")]
pub fn get_realtime(
    ws: WebSocket,
    _origin: AllowedOrigin,
    since: Option<i64>,
    session: Option<DeviceSession>,
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    connections: &State<ConnectionRegistry>,
) -> Channel<'static> {
    let context = SocketContext {
        pool: pool.inner().clone(),
        bus: bus.inner().clone(),
        connections: connections.inner().clone(),
        device: session.map(|session| session.0),
        since,
    };
    ws.config(socket_config())
        .channel(move |stream| Box::pin(serve(stream, context)))
}
