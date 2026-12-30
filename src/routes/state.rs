use crate::engine::Engine;
use std::sync::Arc;

pub type AppState = Arc<State>;

#[derive(Debug)]
pub struct State {
    pub engine: Engine,
}
