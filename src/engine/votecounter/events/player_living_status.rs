use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SetLivingStatus {
    pub id: u64,
    pub is_alive: bool,
}

impl VoteCountEvent for SetLivingStatus {
    const ID: &'static str = "player.living_status";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        let Some(player) = vc.players.get_mut(&self.id) else {
            return;
        };

        player.is_alive = self.is_alive;
        if !self.is_alive {
            vc.remove_vote(self.id);
            vc.wagons.remove(&self.id);
        }
    }
}
