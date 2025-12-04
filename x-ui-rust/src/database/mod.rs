pub mod setting;

use sea_orm::{Database, DatabaseConnection, DbErr};
use crate::config;

pub async fn init_db() -> Result<DatabaseConnection, DbErr> {
    let db_path = config::get_db_path();
    let db_url = format!("sqlite://{}?mode=rwc", db_path);

    let db = Database::connect(&db_url).await?;

    Ok(db)
}
