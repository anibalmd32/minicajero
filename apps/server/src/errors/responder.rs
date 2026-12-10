use rocket::Request;
use rocket::http::Header;
use rocket::response::{self, Responder};
use rocket::serde::json::Json;

use super::ApiError;

impl<'r> Responder<'r, 'static> for ApiError {
    fn respond_to(self, request: &'r Request<'_>) -> response::Result<'static> {
        if let Self::Internal(cause) = &self {
            tracing::error!(cause = %cause, path = %request.uri(), "error interno");
        }
        let mut response = (self.status(), Json(self.body())).respond_to(request)?;
        if let Self::RateLimited { retry_after_seconds } = self {
            response.set_header(Header::new("Retry-After", retry_after_seconds.to_string()));
        }
        Ok(response)
    }
}
