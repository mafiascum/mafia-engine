use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SetMajority {
    pub enabled: bool,
}

impl VoteCountEvent for SetMajority {
    const ID: &'static str = "game.majority";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        vc.majority_enabled = self.enabled;
    }
}
