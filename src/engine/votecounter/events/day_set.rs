use crate::engine::votecounter::{calculated::CalculatedVoteCount, event::VoteCountEvent};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SetDay {
    pub day_num: u32,
}

impl VoteCountEvent for SetDay {
    const ID: &'static str = "day.set";

    fn process(&self, vc: &mut CalculatedVoteCount) {
        if vc.current_day != self.day_num {
            vc.current_day = self.day_num;
            vc.wagons.clear();
            vc.skipping.clear();
        }
    }
}
