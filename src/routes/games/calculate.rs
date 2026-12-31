use crate::{
    engine::votecounter::{calculated::CalculatedVoteCount, event::VCEvent},
    models::vc_events::MafiaEngineEvent,
    routes::state::AppState,
};
use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CalculateVotecountQuery {
    votecounter_id: u64,
    post_num: Option<u32>,
}

pub async fn calculate_vc(
    State(state): State<AppState>,
    Query(query): Query<CalculateVotecountQuery>,
) -> Result<Json<CalculatedVoteCount>, StatusCode> {
    let votecounter_id = query.votecounter_id;
    let rows = sqlx::query_as::<_, MafiaEngineEvent>(
        "SELECT id, votecounter_id, post_number, event_type, version, data, created_at, updated_at
         FROM mafia_engine_events WHERE votecounter_id = ? ORDER BY post_number, id",
    )
    .bind(votecounter_id)
    .fetch_all(&state.database)
    .await
    .map_err(|error| {
        eprintln!("Failed to load events for votecounter {votecounter_id}: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if rows.is_empty() {
        sqlx::query_scalar::<_, u64>("SELECT id FROM mafia_engine_votecounters WHERE id = ?")
            .bind(votecounter_id)
            .fetch_optional(&state.database)
            .await
            .map_err(|error| {
                eprintln!("Failed to get votecounter {votecounter_id}: {error}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?
            .ok_or(StatusCode::NOT_FOUND)?;
    }

    let events = rows
        .into_iter()
        .filter_map(|row| {
            let event_id = row.id;
            let version = row.version;
            match VCEvent::try_from(row) {
                Ok(event) => Some(event),
                Err(error) => {
                    eprintln!(
                        "Invalid version {version} for event {event_id} in votecounter {votecounter_id}: {error}"
                    );
                    None
                }
            }
        })
        .collect();

    Ok(Json(state.engine.process_vc(query.post_num, events)))
}
