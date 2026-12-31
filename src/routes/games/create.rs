use crate::routes::state::AppState;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde_json::json;

pub async fn create_vc(State(state): State<AppState>) -> Result<impl IntoResponse, StatusCode> {
    let result = sqlx::query("INSERT INTO mafia_engine_votecounters () VALUES ()")
        .execute(&state.database)
        .await
        .map_err(|error| {
            eprintln!("Failed to create votecounter: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "id": result.last_insert_id() })),
    ))
}
