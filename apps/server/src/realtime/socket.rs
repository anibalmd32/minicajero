//! Bucle de una conexión: entrega eventos, latidos cada 25 s y cierre al revocar el dispositivo.

use std::time::Duration;

use rocket::futures::{SinkExt, StreamExt};
use rocket_ws::Message;
use rocket_ws::stream::DuplexStream;
use sqlx::PgPool;

use super::connections::ConnectionRegistry;
use super::feed::{Feed, FeedItem, Signal};
use super::handshake::{
    CloseReason, PROTOCOL, SERVER_ERROR, SESSION_CLOSED, TOO_MANY, await_hello, close, parse_client,
};
use crate::events::{EventBus, ServerMessage};
use crate::repositories::devices;
use crate::services::device_sessions::AuthenticatedDevice;

/// Intervalo del latido.
pub const PING_INTERVAL: Duration = Duration::from_secs(25);

type WsResult = rocket_ws::result::Result<()>;

/// Lo que necesita una conexión.
pub struct SocketContext {
    pub pool: PgPool,
    pub bus: EventBus,
    pub connections: ConnectionRegistry,
    pub device: Option<AuthenticatedDevice>,
    pub since: Option<i64>,
}

fn to_message(item: &FeedItem) -> ServerMessage {
    match item {
        FeedItem::Ready(seq) => ServerMessage::Ready { seq: *seq },
        FeedItem::Event(event) => event.to_message(),
        FeedItem::Resync(seq) => ServerMessage::Resync { seq: *seq },
    }
}

async fn send(stream: &mut DuplexStream, message: &ServerMessage) -> WsResult {
    let text = serde_json::to_string(message).unwrap_or_default();
    stream.send(Message::Text(text)).await
}

/// Envía los elementos; devuelve `true` si alguno revoca a este dispositivo.
async fn deliver(
    stream: &mut DuplexStream,
    items: Vec<FeedItem>,
    device: &AuthenticatedDevice,
) -> rocket_ws::result::Result<bool> {
    let mut revoked = false;
    for item in items {
        send(stream, &to_message(&item)).await?;
        revoked |= matches!(&item, FeedItem::Event(event) if event.event.revokes(device.device_id));
    }
    Ok(revoked)
}

async fn still_active(pool: &PgPool, device: &AuthenticatedDevice) -> bool {
    let Ok(mut conn) = pool.acquire().await else {
        return true;
    };
    devices::is_active(&mut conn, &device.scope, device.device_id)
        .await
        .unwrap_or(true)
}

/// Atiende una conexión de principio a fin.
pub async fn serve(mut stream: DuplexStream, context: SocketContext) -> WsResult {
    let device = match context.device {
        Some(device) => device,
        None => match await_hello(&mut stream, &context.pool, &context.connections).await {
            Ok(device) => device,
            Err(reason) => return close(&mut stream, reason).await,
        },
    };
    let Some(_slot) = context.connections.acquire(device.device_id) else {
        return close(&mut stream, TOO_MANY).await;
    };
    let Ok((feed, items)) = Feed::open(&context.pool, &context.bus, device.scope, context.since).await else {
        return close(&mut stream, SERVER_ERROR).await;
    };
    if deliver(&mut stream, items, &device).await? {
        return close(&mut stream, SESSION_CLOSED).await;
    }
    run(stream, feed, &context.pool, &device).await
}

enum Step {
    Continue,
    Stop,
    Close(CloseReason),
}

fn on_incoming(incoming: Option<rocket_ws::result::Result<Message>>) -> Step {
    match incoming {
        None | Some(Err(_)) | Some(Ok(Message::Close(_))) => Step::Stop,
        Some(Ok(message @ Message::Text(_))) if parse_client(&message).is_none() => Step::Close(PROTOCOL),
        Some(Ok(_)) => Step::Continue,
    }
}

async fn on_signal(
    stream: &mut DuplexStream,
    feed: &mut Feed,
    signal: Signal,
    device: &AuthenticatedDevice,
) -> rocket_ws::result::Result<Step> {
    let Ok(items) = feed.resolve(signal).await else {
        return Ok(Step::Close(SERVER_ERROR));
    };
    let revoked = deliver(stream, items, device).await?;
    Ok(if revoked {
        Step::Close(SESSION_CLOSED)
    } else {
        Step::Continue
    })
}

async fn on_ping(
    stream: &mut DuplexStream,
    pool: &PgPool,
    device: &AuthenticatedDevice,
) -> rocket_ws::result::Result<Step> {
    if !still_active(pool, device).await {
        return Ok(Step::Close(SESSION_CLOSED));
    }
    send(stream, &ServerMessage::Ping).await?;
    Ok(Step::Continue)
}

async fn run(mut stream: DuplexStream, mut feed: Feed, pool: &PgPool, device: &AuthenticatedDevice) -> WsResult {
    let start = rocket::tokio::time::Instant::now() + PING_INTERVAL;
    let mut ping = rocket::tokio::time::interval_at(start, PING_INTERVAL);
    loop {
        let step = rocket::tokio::select! {
            incoming = stream.next() => on_incoming(incoming),
            signal = feed.signal() => on_signal(&mut stream, &mut feed, signal, device).await?,
            _ = ping.tick() => on_ping(&mut stream, pool, device).await?,
        };
        match step {
            Step::Continue => {}
            Step::Stop => return Ok(()),
            Step::Close(reason) => return close(&mut stream, reason).await,
        }
    }
}
