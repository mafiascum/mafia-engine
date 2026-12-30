use crate::routes::state::AppState;
use axum::{Router, routing::get};

pub mod state;

pub fn router() -> Router {
    let state = AppState {};
    Router::new()
        .route("/", get(test_endpoint))
        .with_state(state)
}

async fn test_endpoint() -> &'static str {
    "Wow"
}
