use sea_orm::entity::prelude::*;
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, FromJsonQueryResult)]
#[serde(transparent)]
pub struct CrosswordGridWrapper(pub shared_models::CrosswordGrid);

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "crosswords")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub publisher_id: i32,
    pub setter_id: i32,
    pub publication_date: DateTimeWithTimeZone,
    pub num_rows: i32,
    pub num_cols: i32,
    pub grid_data: CrosswordGridWrapper,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::publishers::Entity",
        from = "Column::PublisherId",
        to = "super::publishers::Column::Id",
        on_update = "Cascade",
        on_delete = "Cascade"
    )]
    Publishers,
    #[sea_orm(
        belongs_to = "super::setters::Entity",
        from = "Column::SetterId",
        to = "super::setters::Column::Id",
        on_update = "Cascade",
        on_delete = "Cascade"
    )]
    Setters,
    #[sea_orm(has_many = "super::user_progress::Entity")]
    UserProgress,
}

impl Related<super::publishers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Publishers.def()
    }
}

impl Related<super::setters::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Setters.def()
    }
}

impl Related<super::user_progress::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UserProgress.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
