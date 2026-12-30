use crate::{engine::Engine, models::Database, routes::state::AppState};
use axum::{Router, http::StatusCode, response::IntoResponse, routing::get};
use std::sync::Arc;

pub mod games;
pub mod state;

pub fn router(database: Database) -> Router {
    let engine = Engine::new();
    let state: AppState = Arc::new(state::State { engine, database });
    Router::new()
        .nest("/games", games::router())
        .route("/healthcheck", get(healthcheck))
        .route("/teapot", get(teapot))
        .fallback(not_found)
        .with_state(state)
}

async fn healthcheck() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

async fn not_found() -> impl IntoResponse {
    StatusCode::NOT_FOUND
}

/// 'cuz why not.
async fn teapot() -> impl IntoResponse {
    StatusCode::IM_A_TEAPOT
}
