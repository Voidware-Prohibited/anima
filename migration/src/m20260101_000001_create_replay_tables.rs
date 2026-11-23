use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. Create `users` table
        manager
            .create_table(
                Table::create()
                    .table(Users::Table)
                    .if_not_exists()
                    .col(pk_uuid(Users::Id))
                    .col(string_null(Users::OauthProviderId).unique_key())
                    .col(string_uniq(Users::Username))
                    .col(string_null(Users::PasswordHash))
                    .col(string_null(Users::AvatarUrl))
                    .col(string_len(Users::Role, 16).default("User"))
                    .to_owned(),
            )
            .await?;

        // 2. Create `replays` table
        manager
            .create_table(
                Table::create()
                    .table(Replays::Table)
                    .if_not_exists()
                    .col(pk_uuid(Replays::Id))
                    .col(uuid(Replays::UploaderId))
                    .col(string(Replays::Title))
                    .col(string(Replays::MapName))
                    .col(string(Replays::StoragePath))
                    .col(boolean(Replays::IsPublic).default(true))
                    .col(boolean(Replays::SyncedExternal).default(false))
                    .col(timestamp_with_time_zone(Replays::CreatedAt))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-replays-uploader_id")
                            .from(Replays::Table, Replays::UploaderId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Replays::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Users::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
    OauthProviderId,
    Username,
    PasswordHash,
    AvatarUrl,
    Role,
}

#[derive(DeriveIden)]
enum Replays {
    Table,
    Id,
    UploaderId,
    Title,
    MapName,
    StoragePath,
    IsPublic,
    SyncedExternal,
    CreatedAt,
}
