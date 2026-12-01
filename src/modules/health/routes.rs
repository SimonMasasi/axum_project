//! Every route of the health module, served under [`PREFIX`].

use axum::{Router, routing::get};
use utoipa::OpenApi;

use super::views;
use crate::state::AppState;

/// All health routes start with this prefix.
pub const PREFIX: &str = "/health";

/// Paths here are relative to [`PREFIX`]: `/` is served at `/health`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(views::health))
}

/// OpenAPI docs for the health module. Paths are relative to [`PREFIX`].
#[derive(OpenApi)]
#[openapi(
    paths(views::health),
    tags(
        (name = "health", description = "Service health"),
    )
)]
pub struct ApiDoc;
