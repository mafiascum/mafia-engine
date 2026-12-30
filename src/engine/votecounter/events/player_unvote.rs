use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Unvote {
    pub id: u64,
}

impl VoteCountEvent for Unvote {
    const ID: &'static str = "player.unvote";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        if !vc.vote_locking_enabled && !vc.has_majority() {
            vc.remove_vote(self.id);
        }
    }
}
