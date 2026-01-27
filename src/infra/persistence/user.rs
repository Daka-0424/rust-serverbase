use sea_orm::entity::prelude::*;
use sea_orm::ActiveValue::Set;
use crate::domain::entity::user::User as DomainUser;

/// SeaORMエンティティ - DB永続化用
#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "Users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: u32,
    pub name: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

// ドメインエンティティとの変換
impl From<Model> for DomainUser {
    fn from(model: Model) -> Self {
        DomainUser::new(model.id, model.name)
    }
}

impl From<DomainUser> for ActiveModel {
    fn from(user: DomainUser) -> Self {
        ActiveModel {
            id: Set(user.id),
            name: Set(user.name),
        }
    }
}
