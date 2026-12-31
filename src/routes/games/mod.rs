use crate::{
    engine::votecounter::{event::VCEvent, events::player_add::AddPlayer},
    models::votecounter::MafiaEngineVotecounter,
    routes::state::AppState,
};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

pub mod calculate;
pub mod create;
pub mod event;

pub fn router() -> Router<AppState> {
    let router = Router::new()
        .route("/", get(root))
        .route("/individual", get(individual))
        .route("/create", post(create::create_vc))
        .route("/create_event", post(event::create_event))
        .route("/calculate", get(calculate::calculate_vc));

    #[cfg(debug_assertions)]
    let router = router.route("/test", get(test));

    router
}

#[derive(Deserialize)]
struct ListVotecountersQuery {
    page: Option<u64>,
    per_page: Option<u16>,
}

#[derive(Serialize)]
struct VotecounterPage {
    items: Vec<MafiaEngineVotecounter>,
    page: u64,
    per_page: u16,
    has_more: bool,
}

async fn root(
    State(state): State<AppState>,
    Query(query): Query<ListVotecountersQuery>,
) -> Result<Json<VotecounterPage>, StatusCode> {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(20);
    if page == 0 || !(1..=100).contains(&per_page) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let offset = (page - 1)
        .checked_mul(u64::from(per_page))
        .ok_or(StatusCode::BAD_REQUEST)?;

    let mut items = sqlx::query_as::<_, MafiaEngineVotecounter>(
        "SELECT id, created_at, updated_at FROM mafia_engine_votecounters
         ORDER BY id LIMIT ? OFFSET ?",
    )
    .bind(u64::from(per_page) + 1)
    .bind(offset)
    .fetch_all(&state.database)
    .await
    .map_err(|error| {
        eprintln!("Failed to list votecounters: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let has_more = items.len() > usize::from(per_page);
    items.truncate(usize::from(per_page));

    Ok(Json(VotecounterPage {
        items,
        page,
        per_page,
        has_more,
    }))
}

#[derive(Deserialize)]
struct IndividualVotecounterQuery {
    id: u64,
}

async fn individual(
    State(state): State<AppState>,
    Query(query): Query<IndividualVotecounterQuery>,
) -> Result<Json<MafiaEngineVotecounter>, StatusCode> {
    let votecounter = sqlx::query_as::<_, MafiaEngineVotecounter>(
        "SELECT id, created_at, updated_at FROM mafia_engine_votecounters WHERE id = ?",
    )
    .bind(query.id)
    .fetch_optional(&state.database)
    .await
    .map_err(|error| {
        eprintln!("Failed to get votecounter {}: {error}", query.id);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    votecounter.map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn test(State(state): State<AppState>) -> impl IntoResponse {
    let Ok(data) = serde_json::to_value(AddPlayer { id: 42 }) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let calculated = state.engine.process_vc(
        None,
        vec![VCEvent {
            post_number: 1,
            version: 1,
            id: "player.add".into(),
            data,
        }],
    );

    Json(calculated).into_response()
}
