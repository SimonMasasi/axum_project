use axum::{Json, Router, routing::get};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;

use crate::{
    modules::{auth, files, health, settings},
    state::AppState,
};

/// Path the generated OpenAPI document is served at.
pub const OPENAPI_PATH: &str = "/api-docs/openapi.json";

/// Top-level OpenAPI info. Each module documents its own paths in its
/// `routes::ApiDoc`; [`openapi`] nests them under the module's prefix.
#[derive(OpenApi)]
#[openapi(info(title = "axum_project API", description = "User management API"))]
pub struct ApiDoc;

/// The full OpenAPI document, with every module nested under its prefix.
///
/// To add a module: give it a `routes.rs` with `PREFIX`, `router()` and
/// `ApiDoc`, then add one line here and one in [`router`].
pub fn openapi() -> utoipa::openapi::OpenApi {
    ApiDoc::openapi()
        .nest_with_path_composer(health::routes::PREFIX, health::routes::ApiDoc::openapi(), join)
        .nest_with_path_composer(auth::routes::PREFIX, auth::routes::ApiDoc::openapi(), join)
        .nest_with_path_composer(settings::routes::PREFIX, settings::routes::ApiDoc::openapi(), join)
        .nest_with_path_composer(files::routes::PREFIX, files::routes::ApiDoc::openapi(), join)
}

pub fn router(state: AppState) -> Router {
    let spec = openapi();

    Router::new()
        .nest(health::routes::PREFIX, health::routes::router())
        .nest(auth::routes::PREFIX, auth::routes::router())
        .nest(settings::routes::PREFIX, settings::routes::router())
        .nest(files::routes::PREFIX, files::routes::router())
        .route(OPENAPI_PATH, get(move || async move { Json(spec) }))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Joins a module prefix and a route path the same way axum's `nest` does:
/// a nested `/` maps to the prefix itself (`/files` + `/` = `/files`).
fn join(prefix: &str, path: &str) -> String {
    if path == "/" {
        prefix.to_string()
    } else {
        format!("{prefix}{path}")
    }
}
