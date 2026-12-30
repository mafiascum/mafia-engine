use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SetVoteSkipping {
    pub enabled: bool,
}

impl VoteCountEvent for SetVoteSkipping {
    const ID: &'static str = "game.vote_skipping";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        vc.vote_skipping_enabled = self.enabled;
    }
}
