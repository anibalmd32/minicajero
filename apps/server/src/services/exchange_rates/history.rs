use sqlx::PgPool;

use crate::dto::exchange_rates::{RateHistoryItem, RateHistoryPage};
use crate::dto::numbers::RateValue;
use crate::errors::ApiError;
use crate::models::RateSource;
use crate::repositories::manual_rates;
use crate::scope::BusinessScope;
use crate::services::pagination::Pagination;

/// Historial de tasas del negocio, paginado.
pub async fn history(pool: &PgPool, scope: &BusinessScope, page: Pagination) -> Result<RateHistoryPage, ApiError> {
    let mut conn = pool.acquire().await?;
    let rows = manual_rates::history(&mut conn, scope, page.limit, page.offset).await?;
    let items = rows.into_iter().filter_map(|stored| {
        Some(RateHistoryItem {
            id: stored.id,
            rate: RateValue(minicajero_domain::Rate::from_scaled(stored.rate_scaled).ok()?),
            source: if stored.manual {
                RateSource::Manual
            } else {
                RateSource::Api
            },
            api_date: stored.api_date,
            created_at: stored.created_at,
            last_checked_at: stored.last_checked_at,
        })
    });
    Ok(RateHistoryPage {
        items: items.collect(),
        total: manual_rates::history_total(&mut conn, scope).await?,
        limit: page.limit,
        offset: page.offset,
    })
}
