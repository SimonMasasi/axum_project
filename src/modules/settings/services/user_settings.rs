use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ConnectionTrait, DbErr, EntityTrait, IntoActiveModel,
    QueryOrder,
};

use crate::{
    error::{AppError, AppResult},
    modules::{
        auth::{models::users, services::users as users_service},
        settings::{
            dtos::user_settings::{UpdateUserSettingsDto, UserSettingsInputDto},
            models::user_settings,
        },
    },
};

/// A settings row together with the user it belongs to.
pub type UserSettingsWithUser = (user_settings::Model, users::Model);

pub async fn list(db: &impl ConnectionTrait) -> AppResult<Vec<UserSettingsWithUser>> {
    // One query with a JOIN on users, instead of one query per row.
    let rows = user_settings::Entity::find()
        .find_also_related(users::Entity)
        .order_by_asc(user_settings::Column::Id)
        .all(db)
        .await?;

    rows.into_iter()
        .map(|(settings, user)| with_user(settings, user))
        .collect()
}

pub async fn get(db: &impl ConnectionTrait, id: i32) -> AppResult<UserSettingsWithUser> {
    let (settings, user) = user_settings::Entity::find_by_id(id)
        .find_also_related(users::Entity)
        .one(db)
        .await?
        .ok_or_else(|| not_found(id))?;

    with_user(settings, user)
}

pub async fn create(
    db: &impl ConnectionTrait,
    input: UserSettingsInputDto,
) -> AppResult<UserSettingsWithUser> {
    let input = input.validate()?;

    // The user must exist. A missing user is a problem with the request body,
    // so report it as 400 rather than 404.
    let user = users_service::get(db, input.user_id).await.map_err(|err| match err {
        AppError::NotFound(_) => {
            AppError::BadRequest(format!("user {} does not exist", input.user_id))
        }
        other => other,
    })?;

    let new_settings = user_settings::ActiveModel {
        theme: Set(input.theme),
        system_name: Set(input.system_name),
        user_id: Set(input.user_id),
        // id, is_active and created_at are filled in by the database defaults
        ..Default::default()
    };

    // A user who already has settings hits the unique user_id column,
    // which becomes a 409 Conflict (see error.rs).
    let settings = new_settings.insert(db).await?;
    Ok((settings, user))
}

pub async fn update(
    db: &impl ConnectionTrait,
    id: i32,
    input: UpdateUserSettingsDto,
) -> AppResult<UserSettingsWithUser> {
    let input = input.validate()?;
    let (settings, user) = get(db, id).await?;
    let mut settings = settings.into_active_model();

    if let Some(theme) = input.theme {
        settings.theme = Set(theme);
    }
    if let Some(system_name) = input.system_name {
        settings.system_name = Set(system_name);
    }
    if let Some(is_active) = input.is_active {
        settings.is_active = Set(is_active);
    }

    Ok((settings.update(db).await?, user))
}

pub async fn delete(db: &impl ConnectionTrait, id: i32) -> AppResult<()> {
    let result = user_settings::Entity::delete_by_id(id).exec(db).await?;
    if result.rows_affected == 0 {
        return Err(not_found(id));
    }
    Ok(())
}

/// The foreign key (with cascade delete) means every settings row has a user,
/// so a missing one is a data integrity problem: report it as a 500, not a 404.
fn with_user(
    settings: user_settings::Model,
    user: Option<users::Model>,
) -> AppResult<UserSettingsWithUser> {
    let user = user.ok_or_else(|| {
        DbErr::RecordNotFound(format!(
            "user {} for user settings {} is missing",
            settings.user_id, settings.id
        ))
    })?;
    Ok((settings, user))
}

fn not_found(id: i32) -> AppError {
    AppError::NotFound(format!("user settings {id} not found"))
}
