use crate::routes::state::AppState;
use axum::{
    extract::{Query, State},
    http::StatusCode,
};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use sqlx::types::Json;

#[derive(Deserialize)]
pub struct CreateEventQuery {
    pub votecounter_id: u64,
    pub post_number: u32,
    pub event_id: String,
    pub event_version: u32,
    #[serde(deserialize_with = "deserialize_data")]
    pub data: Value,
}

fn deserialize_data<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Value, D::Error> {
    let data = String::deserialize(deserializer)?;
    serde_json::from_str(&data).map_err(serde::de::Error::custom)
}

pub async fn create_event(
    State(state): State<AppState>,
    Query(event): Query<CreateEventQuery>,
) -> StatusCode {
    if event.event_id.chars().count() > 32 || u16::try_from(event.event_version).is_err() {
        return StatusCode::BAD_REQUEST;
    }

    let result = sqlx::query(
        "INSERT INTO mafia_engine_events (votecounter_id, post_number, event_type, version, data)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(event.votecounter_id)
    .bind(event.post_number)
    .bind(event.event_id)
    .bind(event.event_version)
    .bind(Json(event.data))
    .execute(&state.database)
    .await;

    match result {
        Ok(_) => StatusCode::CREATED,
        Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation() => {
            StatusCode::NOT_FOUND
        }
        Err(error) => {
            eprintln!("Failed to create event: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
