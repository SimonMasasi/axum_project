use axum::{
    Router,
    extract::{Path, State},
    routing::get,
};

use crate::{
    error::{AppJson, AppResult, ErrorResponse},
    modules::settings::{
        dtos::email_settings::{EmailSettingsResponse , EmailSettingsInputDto},
        services::email_settings as email_settings_service,
    },
    state::AppState,
};


pub fn  email_settings_router() -> Router<AppState>
{

    Router::new()
    .route("/" , get(list_all_email_settings)
        .post(create_email_settings))
        .route("/{id}", get(find_email_settings)
            .delete(delete_email_setting)
            .put(update_email_setting))


}


#[utoipa::path(
    get,
    path = "/email_settings",
    tag = "email_settings",
    responses(
    (status = 200 , description= "all email settings found" , body = Vec<EmailSettingsResponse> ),
    )
)]
async  fn list_all_email_settings(State(state):State<AppState>) -> AppResult<AppJson<Vec<EmailSettingsResponse>>>{

    let email_settings = email_settings_service::list(&state.db).await?;

    Ok(AppJson(email_settings.into_iter().map(EmailSettingsResponse::from).collect::<Vec<EmailSettingsResponse>>()))

}



#[utoipa::path(
get,
path = "/email_settings/{id}",
    params (
("id" =i32 , Path , description = "email settings id")
    ),
tag = "email_settings",
responses (
(status = 200,  description="all email settings found" ,  body = EmailSettingsResponse),
(status = 400 , description= "email settings not found" , body = ErrorResponse)
)
)]
async  fn find_email_settings(
    State(state):State<AppState>,
    Path(id):Path<i32>
) -> AppResult<AppJson<EmailSettingsResponse>> {

    let email_setting = email_settings_service::get(&state.db, id).await?;

    Ok(AppJson(EmailSettingsResponse::from(email_setting)))
}


#[utoipa::path(
post,
path = "/email_settings",
request_body = EmailSettingsInputDto,
tag = "email_settings",
    responses (
    (status = 200,  description="all email settings found" ,  body = EmailSettingsResponse),
    (status = 500 , description= "internal error" , body = ErrorResponse)
)
)]
async  fn create_email_settings(
    State(state):State<AppState>,
    AppJson(input): AppJson<EmailSettingsInputDto>
) -> AppResult<AppJson<EmailSettingsResponse>> {
    let new_email_setting = email_settings_service::create(&state.db , input).await?;

    Ok(AppJson(EmailSettingsResponse::from(new_email_setting)))
}


#[utoipa::path(
patch,
path = "/email_settings/{id}",
params (
("id" =i32 , Path , description = "email settings id")
),
tag = "email_settings",
responses(
(status = 200,  description = "all email settings found" ,  body = EmailSettingsResponse),
(status = 400, description = "Not found" , body = ErrorResponse),
(status = 500, description = "internal error" , body = ErrorResponse)
)
)]
async  fn update_email_setting(
    State(state):State<AppState>,
    Path(id):Path<i32>,
    AppJson(input): AppJson<EmailSettingsInputDto>
) -> AppResult<AppJson<EmailSettingsResponse>> {
    let email_setting = email_settings_service::update(&state.db, id, input).await?;

    Ok(AppJson(EmailSettingsResponse::from(email_setting)))
}


#[utoipa::path(
delete,
path = "/email_settings/{id}",
tag = "email_settings",
    params (
("id" =i32 , Path , description = "email settings id")
    ),
responses(
(status = 200,  description = "delete sucussfully" ,  body = EmailSettingsResponse),
)
)]
async  fn delete_email_setting(
    State(state):State<AppState>,
    Path(id):Path<i32>
) -> AppResult<()> {
    email_settings_service::delete(&state.db, id).await?;
    Ok(())
}