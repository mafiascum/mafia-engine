use crate::engine::Engine;

pub trait Plugin: Send + Sync + 'static {
    fn build(&self, engine: &mut Engine);
}
