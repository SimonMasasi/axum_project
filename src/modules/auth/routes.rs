//! Every route of the auth module, served under [`PREFIX`].

use axum::{Router, routing::get};
use utoipa::OpenApi;

use super::views::{roles, users};
use crate::state::AppState;

/// All auth routes start with this prefix.
pub const PREFIX: &str = "/auth";

/// Paths here are relative to [`PREFIX`]: `/users` is served at `/auth/users`.
pub fn router() -> Router<AppState> {
    Router::new()
        // Users
        .route("/users", get(users::list_users).post(users::create_user))
        .route(
            "/users/{id}",
            get(users::get_user)
                .patch(users::update_user)
                .delete(users::delete_user),
        )
        // Roles
        .route("/roles", get(roles::list_all_roles).post(roles::create_role))
        .route(
            "/roles/{id}",
            get(roles::find_role_by_id)
                .patch(roles::update_role)
                .delete(roles::delete_role),
        )
}

/// OpenAPI docs for the auth module. Paths are relative to [`PREFIX`].
#[derive(OpenApi)]
#[openapi(
    paths(
        users::list_users,
        users::get_user,
        users::create_user,
        users::update_user,
        users::delete_user,
        roles::list_all_roles,
        roles::find_role_by_id,
        roles::create_role,
        roles::update_role,
        roles::delete_role,
    ),
    tags(
        (name = "users", description = "Create, read, update and delete users"),
        (name = "roles", description = "Create, read, update and delete roles"),
    )
)]
pub struct ApiDoc;
