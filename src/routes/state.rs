use crate::{engine::Engine, models::Database};
use std::sync::Arc;

pub type AppState = Arc<State>;

#[derive(Debug)]
pub struct State {
    pub engine: Engine,
    pub database: Database,
}
