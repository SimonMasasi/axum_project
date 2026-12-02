use axum::{
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    error::{AppJson, AppResult, ErrorResponse},
    modules::settings::{
        dtos::user_settings::{UpdateUserSettingsDto, UserSettingsDto, UserSettingsInputDto},
        services::user_settings as user_settings_service,
    },
    state::AppState,
};

/// List all user settings, ordered by id.
#[utoipa::path(
    get,
    path = "/user_settings",
    tag = "user_settings",
    responses(
        (status = 200, description = "All user settings", body = Vec<UserSettingsDto>),
    )
)]
pub async fn list_user_settings(
    State(state): State<AppState>,
) -> AppResult<AppJson<Vec<UserSettingsDto>>> {
    let settings = user_settings_service::list(&state.db).await?;
    Ok(AppJson(settings.into_iter().map(Into::into).collect()))
}

/// Get one user settings record by id.
#[utoipa::path(
    get,
    path = "/user_settings/{id}",
    tag = "user_settings",
    params(
        ("id" = i32, Path, description = "User settings id"),
    ),
    responses(
        (status = 200, description = "The user settings", body = UserSettingsDto),
        (status = 404, description = "User settings not found", body = ErrorResponse),
    )
)]
pub async fn get_user_settings(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<AppJson<UserSettingsDto>> {
    let settings = user_settings_service::get(&state.db, id).await?;
    Ok(AppJson(settings.into()))
}

/// Create settings for a user. Each user can have only one settings record.
#[utoipa::path(
    post,
    path = "/user_settings",
    tag = "user_settings",
    request_body = UserSettingsInputDto,
    responses(
        (status = 201, description = "User settings created", body = UserSettingsDto),
        (status = 400, description = "Validation failed or user does not exist", body = ErrorResponse),
        (status = 409, description = "This user already has settings", body = ErrorResponse),
        (status = 422, description = "Body is not valid JSON for this schema", body = ErrorResponse),
    )
)]
pub async fn create_user_settings(
    State(state): State<AppState>,
    AppJson(input): AppJson<UserSettingsInputDto>,
) -> AppResult<(StatusCode, AppJson<UserSettingsDto>)> {
    let created = user_settings_service::create(&state.db, input).await?;
    Ok((StatusCode::CREATED, AppJson(created.into())))
}

/// Update some or all fields of a user's settings.
#[utoipa::path(
    patch,
    path = "/user_settings/{id}",
    tag = "user_settings",
    params(
        ("id" = i32, Path, description = "User settings id"),
    ),
    request_body = UpdateUserSettingsDto,
    responses(
        (status = 200, description = "Updated user settings", body = UserSettingsDto),
        (status = 400, description = "Validation failed", body = ErrorResponse),
        (status = 404, description = "User settings not found", body = ErrorResponse),
        (status = 422, description = "Body is not valid JSON for this schema", body = ErrorResponse),
    )
)]
pub async fn update_user_settings(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    AppJson(input): AppJson<UpdateUserSettingsDto>,
) -> AppResult<AppJson<UserSettingsDto>> {
    let updated = user_settings_service::update(&state.db, id, input).await?;
    Ok(AppJson(updated.into()))
}

/// Delete a user's settings.
#[utoipa::path(
    delete,
    path = "/user_settings/{id}",
    tag = "user_settings",
    params(
        ("id" = i32, Path, description = "User settings id"),
    ),
    responses(
        (status = 204, description = "User settings deleted"),
        (status = 404, description = "User settings not found", body = ErrorResponse),
    )
)]
pub async fn delete_user_settings(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<StatusCode> {
    user_settings_service::delete(&state.db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
