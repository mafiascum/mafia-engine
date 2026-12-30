use crate::engine::{Engine, plugin::Plugin};

pub mod calculated;
pub mod event;
pub mod events;

pub struct VoteCountPlugin;
impl Plugin for VoteCountPlugin {
    fn build(&self, engine: &mut Engine) {
        engine
            // General Settings
            .add_vc_event::<events::day_set::SetDay>()
            .add_vc_event::<events::game_majority::SetMajority>()
            .add_vc_event::<events::game_vote_locking::SetVoteLocking>()
            .add_vc_event::<events::game_vote_skipping::SetVoteSkipping>()
            // Player Stuff
            .add_vc_event::<events::player_add::AddPlayer>()
            .add_vc_event::<events::player_change_vote_ability::ChangeVoteAbility>()
            .add_vc_event::<events::player_change_vote_weight::ChangeVoteWeight>()
            .add_vc_event::<events::player_living_status::SetLivingStatus>()
            .add_vc_event::<events::player_unvote::Unvote>()
            .add_vc_event::<events::player_vote::Vote>();
    }
}
