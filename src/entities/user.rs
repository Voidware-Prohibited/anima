use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize, PartialOrd, Ord)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(16))")]
pub enum Role {
    #[sea_orm(string_value = "User")]
    User = 1,
    #[sea_orm(string_value = "Moderator")]
    Moderator = 2,
    #[sea_orm(string_value = "Admin")]
    Admin = 3,
}

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub oauth_provider_id: Option<String>,
    pub username: String,
    pub password_hash: Option<String>,
    pub avatar_url: Option<String>,
    pub role: Role,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::replay::Entity")]
    Replays,
}

impl Related<super::replay::Entity> for Entity {
    fn to() -> RelationDef { Relation::Replays.def() }
}
impl ActiveModelBehavior for ActiveModel {}
