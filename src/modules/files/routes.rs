//! Every route of the files module, served under [`PREFIX`].

use axum::{Router, extract::DefaultBodyLimit, routing::get};
use utoipa::OpenApi;

use super::views;
use crate::state::AppState;

/// All files routes start with this prefix.
pub const PREFIX: &str = "/files";

/// Biggest file we accept (axum's default is only 2 MB).
const MAX_UPLOAD_SIZE: usize = 10 * 1024 * 1024; // 10 MB

/// Paths here are relative to [`PREFIX`]: `/` is served at `/files`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(views::list_files).post(views::upload_file))
        .route("/{id}", get(views::get_file))
        .route("/{id}/download", get(views::download_file))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_SIZE))
}

/// OpenAPI docs for the files module. Paths are relative to [`PREFIX`].
#[derive(OpenApi)]
#[openapi(
    paths(
        views::upload_file,
        views::list_files,
        views::get_file,
        views::download_file,
    ),
    tags(
        (name = "files", description = "Upload and download files (stored in RustFS)"),
    )
)]
pub struct ApiDoc;
