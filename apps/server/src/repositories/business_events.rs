use sqlx::PgConnection;
use time::OffsetDateTime;

use crate::events::{Event, RecordedEvent};
use crate::scope::BusinessScope;

/// Inserta un evento con su `seq` y devuelve su fecha.
pub async fn insert(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    seq: i64,
    event: &Event,
) -> Result<OffsetDateTime, sqlx::Error> {
    sqlx::query_scalar!(
        "INSERT INTO business_events (business_id, seq, type, payload, device_id) VALUES ($1, $2, $3, $4, $5)
         RETURNING created_at",
        scope.business_id() as _,
        seq,
        event.type_name(),
        event.payload(),
        scope.device_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Eventos del negocio con `after < seq <= until`, en orden. Los de tipo desconocido se omiten.
pub async fn list_between(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    after: i64,
    until: i64,
) -> Result<Vec<RecordedEvent>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT seq, type, payload, created_at FROM business_events
         WHERE business_id = $1 AND seq > $2 AND seq <= $3 ORDER BY seq",
        scope.business_id() as _,
        after,
        until
    )
    .fetch_all(conn)
    .await?;
    let events = rows.into_iter().filter_map(|row| {
        Event::from_stored(&row.r#type, row.payload).map(|event| RecordedEvent {
            business_id: scope.business_id(),
            seq: row.seq,
            event,
            created_at: row.created_at,
        })
    });
    Ok(events.collect())
}

/// Último `seq` emitido y el más viejo que sigue guardado.
pub async fn bounds(conn: &mut PgConnection, scope: &BusinessScope) -> Result<(i64, Option<i64>), sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT c.event_seq AS "current!",
                  (SELECT min(e.seq) FROM business_events e WHERE e.business_id = c.business_id) AS oldest
           FROM business_counters c WHERE c.business_id = $1"#,
        scope.business_id() as _
    )
    .fetch_optional(conn)
    .await?;
    Ok(row.map_or((0, None), |row| (row.current, row.oldest)))
}

/// Borra, en todos los negocios, los eventos con más de 7 días (tarea periódica).
pub async fn delete_expired(conn: &mut PgConnection) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!("DELETE FROM business_events WHERE created_at < now() - interval '7 days'")
        .execute(conn)
        .await?;
    Ok(result.rows_affected())
}
