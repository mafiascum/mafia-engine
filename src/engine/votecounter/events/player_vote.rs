use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Vote {
    pub id: u64,
    pub target: VoteTarget,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoteTarget {
    Player(u64),
    Skip,
}

impl VoteCountEvent for Vote {
    const ID: &'static str = "player.vote";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        if vc.has_majority()
            || !vc
                .players
                .get(&self.id)
                .is_some_and(|player| player.is_alive && player.can_vote)
        {
            return;
        }

        let already_voting = match self.target {
            VoteTarget::Player(target) => {
                if !vc
                    .players
                    .get(&target)
                    .is_some_and(|player| player.is_alive && player.can_be_voted)
                {
                    return;
                }

                vc.wagons
                    .get(&target)
                    .is_some_and(|voters| voters.contains(&self.id))
            }
            VoteTarget::Skip => {
                if !vc.vote_skipping_enabled {
                    return;
                }

                vc.skipping.contains(&self.id)
            }
        };

        if already_voting || (vc.vote_locking_enabled && vc.has_vote(self.id)) {
            return;
        }

        vc.remove_vote(self.id);
        match self.target {
            VoteTarget::Player(target) => {
                vc.wagons.entry(target).or_default().insert(self.id);
            }
            VoteTarget::Skip => {
                vc.skipping.insert(self.id);
            }
        }
    }
}
