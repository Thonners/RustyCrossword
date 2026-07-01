use sea_orm::entity::prelude::*;
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, FromJsonQueryResult)]
#[serde(transparent)]
pub struct ProgressGridWrapper(pub shared_models::ProgressGrid);

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "user_progress")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(unique_key = "user_crossword_unique")]
    pub user_id: i32,
    #[sea_orm(unique_key = "user_crossword_unique")]
    pub crossword_id: i32,
    pub current_board_state: ProgressGridWrapper,
    pub elapsed_seconds: i32,
    pub is_completed: bool,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::UserId",
        to = "super::users::Column::Id",
        on_update = "Cascade",
        on_delete = "Cascade"
    )]
    Users,
    #[sea_orm(
        belongs_to = "super::crosswords::Entity",
        from = "Column::CrosswordId",
        to = "super::crosswords::Column::Id",
        on_update = "Cascade",
        on_delete = "Cascade"
    )]
    Crosswords,
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Users.def()
    }
}

impl Related<super::crosswords::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Crosswords.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
