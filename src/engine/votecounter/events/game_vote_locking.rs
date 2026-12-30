use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SetVoteLocking {
    pub enabled: bool,
}

impl VoteCountEvent for SetVoteLocking {
    const ID: &'static str = "game.vote_locking";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        vc.vote_locking_enabled = self.enabled;
    }
}
