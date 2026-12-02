use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Stored in the database as "dark" / "light", and sent in JSON the same way.
#[derive(EnumIter, DeriveActiveEnum, Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::None)")]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[sea_orm(string_value = "dark")]
    Dark,
    #[sea_orm(string_value = "light")]
    Light,
}

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "user_settings")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,

    pub theme: Theme,

    pub system_name: String,

    pub user_id: i32,

    pub is_active: bool,

    pub created_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// Each settings row belongs to one user.
    #[sea_orm(
        belongs_to = "crate::modules::auth::models::users::Entity",
        from = "Column::UserId",
        to = "crate::modules::auth::models::users::Column::Id",
        on_delete = "Cascade"
    )]
    User,
}

impl Related<crate::modules::auth::models::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
