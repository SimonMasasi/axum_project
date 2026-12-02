//! Every route of the settings module, served under [`PREFIX`].

use axum::{Router, routing::get};
use utoipa::OpenApi;

use super::views::{email_settings, user_settings};
use crate::state::AppState;

/// All settings routes start with this prefix.
pub const PREFIX: &str = "/settings";

/// Paths here are relative to [`PREFIX`]: `/email_settings` is served at
/// `/settings/email_settings`, `/user_settings` at `/settings/user_settings`.
pub fn router() -> Router<AppState> {
    Router::new()
        // Email settings
        .route(
            "/email_settings",
            get(email_settings::list_all_email_settings)
                .post(email_settings::create_email_settings),
        )
        .route(
            "/email_settings/{id}",
            get(email_settings::find_email_settings)
                .put(email_settings::update_email_setting)
                .delete(email_settings::delete_email_setting),
        )
        // User settings
        .route(
            "/user_settings",
            get(user_settings::list_user_settings).post(user_settings::create_user_settings),
        )
        .route(
            "/user_settings/{id}",
            get(user_settings::get_user_settings)
                .patch(user_settings::update_user_settings)
                .delete(user_settings::delete_user_settings),
        )
}

/// OpenAPI docs for the settings module. Paths are relative to [`PREFIX`].
#[derive(OpenApi)]
#[openapi(
    paths(
        email_settings::list_all_email_settings,
        email_settings::find_email_settings,
        email_settings::create_email_settings,
        email_settings::update_email_setting,
        email_settings::delete_email_setting,
        user_settings::list_user_settings,
        user_settings::get_user_settings,
        user_settings::create_user_settings,
        user_settings::update_user_settings,
        user_settings::delete_user_settings,
    ),
    tags(
        (name = "email_settings", description = "Create, read, update and delete email settings"),
        (name = "user_settings", description = "Create, read, update and delete per-user settings"),
    )
)]
pub struct ApiDoc;
