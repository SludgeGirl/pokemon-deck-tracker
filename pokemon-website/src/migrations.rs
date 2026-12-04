use welds::errors::Result;

use welds::migrations::create_table;
use welds::migrations::types::{OnDelete, Type};
use welds::{
    TransactStart,
    connections::any::AnyClient,
    migrations::{MigrationStep, TableState, up},
};

pub(crate) async fn run_migrations(client: AnyClient) -> Result<()>
where
    AnyClient: TransactStart,
{
    up(
        &client,
        &[
            create_cards,
            create_deck,
            create_official_cards,
            create_users,
            create_sessions,
        ],
    )
    .await?;

    Ok(())
}

fn create_cards(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("cards")
        .id(|c| c("id", Type::Int))
        .column(|c| c("code", Type::String))
        .column(|c| c("quantity", Type::IntSmall))
        .column(|c| c("deck_id", Type::Int).create_foreign_key("decks", "id", OnDelete::Restrict))
        .column(|c| {
            c("official_card_id", Type::Int).create_foreign_key(
                "offical_cards",
                "id",
                OnDelete::Restrict,
            )
        });

    Ok(MigrationStep::new("create_cards_table", m))
}

fn create_deck(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("decks")
        .id(|c| c("id", Type::Int))
        .column(|c| c("name", Type::String));

    Ok(MigrationStep::new("create_decks_table", m))
}

fn create_official_cards(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("official_cards")
        .id(|c| c("id", Type::Int))
        .column(|c| c("set", Type::String))
        .column(|c| c("name", Type::String))
        .column(|c| c("number", Type::String).is_null())
        .column(|c| c("rarity", Type::String).is_null())
        .column(|c| c("released", Type::Date))
        .column(|c| c("picture", Type::String).is_null())
        .column(|c| c("card_type", Type::String));

    Ok(MigrationStep::new("create_official_cards", m))
}

fn create_users(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("users")
        .id(|c| c("id", Type::Int))
        .column(|c| c("email", Type::String).create_unique_index())
        .column(|c| c("password", Type::String))
        .column(|c| c("salt", Type::String));

    Ok(MigrationStep::new("create_users", m))
}

fn create_sessions(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("sessions")
        .id(|c| c("id", Type::Int))
        .column(|c| c("session_id", Type::StringSized(64)))
        .column(|c| c("expiry", Type::Datetime))
        .column(|c| c("user_id", Type::Int).create_foreign_key("users", "id", OnDelete::Cascade))
        .column(|c| c("ip", Type::String));

    Ok(MigrationStep::new("create_sessions", m))
}
