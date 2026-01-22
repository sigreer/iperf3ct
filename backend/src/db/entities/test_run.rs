use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "test_runs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub client_host_id: Uuid,
    pub server_host_id: Uuid,
    pub preset_id: Option<Uuid>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub custom_args: Option<serde_json::Value>,
    pub status: String,
    pub error_message: Option<String>,
    pub started_at: Option<DateTimeUtc>,
    pub completed_at: Option<DateTimeUtc>,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::host::Entity",
        from = "Column::ClientHostId",
        to = "super::host::Column::Id"
    )]
    ClientHost,
    #[sea_orm(
        belongs_to = "super::host::Entity",
        from = "Column::ServerHostId",
        to = "super::host::Column::Id"
    )]
    ServerHost,
    #[sea_orm(
        belongs_to = "super::test_preset::Entity",
        from = "Column::PresetId",
        to = "super::test_preset::Column::Id"
    )]
    Preset,
    #[sea_orm(has_one = "super::test_result::Entity")]
    TestResult,
}

impl Related<super::test_preset::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Preset.def()
    }
}

impl Related<super::test_result::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::TestResult.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
