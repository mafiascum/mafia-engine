use crate::engine::votecounter::{
    calculated::{CalculatedPlayer, CalculatedVoteCount},
    event::VoteCountEvent,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct AddPlayer {
    pub id: u64,
}

impl VoteCountEvent for AddPlayer {
    const ID: &'static str = "player.add";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        vc.players.insert(self.id, CalculatedPlayer::new(self.id));
    }
}
