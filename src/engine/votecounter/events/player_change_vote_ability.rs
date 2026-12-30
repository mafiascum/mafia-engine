use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ChangeVoteAbility {
    pub id: u64,
    pub can_be_voted: Option<bool>,
    pub can_vote: Option<bool>,
    pub counts_for_majority: Option<bool>,
}

impl VoteCountEvent for ChangeVoteAbility {
    const ID: &'static str = "player.change_vote_ability";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        let Some(player) = vc.players.get_mut(&self.id) else {
            return;
        };

        player.can_be_voted = self.can_be_voted.unwrap_or(player.can_be_voted);
        player.can_vote = self.can_vote.unwrap_or(player.can_vote);
        player.counts_for_majority = self
            .counts_for_majority
            .unwrap_or(player.counts_for_majority);
    }
}
