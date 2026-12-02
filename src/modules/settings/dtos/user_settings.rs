use sea_orm::entity::prelude::DateTime;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    error::AppError,
    modules::{
        auth::{dtos::users::UserResponse, models::users},
        settings::models::user_settings::{self, Theme},
    },
};

const SYSTEM_NAME_MAX_LEN: usize = 64;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserSettingsDto {
    pub id: i32,

    pub theme: Theme,

    pub system_name: String,

    /// The user these settings belong to.
    pub user: UserResponse,

    pub is_active: bool,

    pub created_at: DateTime,
}

/// Built from a settings row together with the user it belongs to.
impl From<(user_settings::Model, users::Model)> for UserSettingsDto {
    fn from((settings, user): (user_settings::Model, users::Model)) -> Self {
        Self {
            id: settings.id,
            theme: settings.theme,
            system_name: settings.system_name,
            user: user.into(),
            is_active: settings.is_active,
            created_at: settings.created_at,
        }
    }
}

/// Body for creating a user's settings.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserSettingsInputDto {
    pub theme: Theme,

    #[schema(example = "My Workspace", min_length = 1, max_length = 64)]
    pub system_name: String,

    #[schema(example = 1)]
    pub user_id: i32,
}

impl UserSettingsInputDto {
    pub fn validate(self) -> Result<Self, AppError> {
        Ok(Self {
            system_name: validate_system_name(&self.system_name)?,
            ..self
        })
    }
}

/// Body for updating a user's settings. Send only the fields you want to change.
/// The owning user can't be changed.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserSettingsDto {
    pub theme: Option<Theme>,

    #[schema(example = "My Workspace", min_length = 1, max_length = 64)]
    pub system_name: Option<String>,

    pub is_active: Option<bool>,
}

impl UpdateUserSettingsDto {
    pub fn validate(self) -> Result<Self, AppError> {
        let system_name = self
            .system_name
            .as_deref()
            .map(validate_system_name)
            .transpose()?;

        Ok(Self { system_name, ..self })
    }
}

fn validate_system_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim();

    if name.is_empty() {
        return Err(AppError::BadRequest("systemName must not be empty".to_string()));
    }
    if name.chars().count() > SYSTEM_NAME_MAX_LEN {
        return Err(AppError::BadRequest(format!(
            "systemName must be at most {SYSTEM_NAME_MAX_LEN} characters"
        )));
    }

    Ok(name.to_string())
}
