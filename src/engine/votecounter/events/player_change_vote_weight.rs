use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ChangeVoteWeight {
    pub id: u64,
    pub vote_weight: Option<u16>,
    pub vote_penalty: Option<u16>,
}

impl VoteCountEvent for ChangeVoteWeight {
    const ID: &'static str = "player.change_vote_weight";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        let Some(player) = vc.players.get_mut(&self.id) else {
            return;
        };

        player.vote_weight = self.vote_weight.unwrap_or(player.vote_weight);
        player.vote_penalty = self.vote_penalty.unwrap_or(player.vote_penalty);
    }
}
