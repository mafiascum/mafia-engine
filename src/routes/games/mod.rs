use crate::{
    engine::votecounter::{event::VCEvent, events::player_add::AddPlayer},
    routes::state::AppState,
};
use axum::{Json, Router, extract::State, http::StatusCode, response::IntoResponse, routing::get};

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(test))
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
