use axum::{
    extract::State,
    Json,
};
use sea_orm::EntityTrait;
use crate::database::setting;
use crate::AppState;

pub async fn get_all_settings(
    State(state): State<AppState>,
) -> Result<Json<Vec<setting::Model>>, String> {
    let settings = setting::Entity::find()
        .all(&state.db)
        .await
        .map_err(|e| e.to_string())?;

    Ok(Json(settings))
}
