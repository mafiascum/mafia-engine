use crate::engine::votecounter::{
    calculated::CalculatedVoteCount,
    event::{VCEvent, VoteCountEvent},
};
use std::collections::HashMap;

pub mod plugin;
pub mod votecounter;

type VoteCountEventHandler =
    fn(serde_json::Value, &mut CalculatedVoteCount) -> serde_json::Result<()>;

#[derive(Debug)]
pub struct Engine {
    pub vc_events: HashMap<(&'static str, u16), VoteCountEventHandler>,
}

impl Engine {
    pub fn empty() -> Self {
        Self {
            vc_events: HashMap::new(),
        }
    }

    pub fn new() -> Self {
        let mut engine = Self::empty();
        engine.add_plugin(votecounter::VoteCountPlugin);
        engine
    }

    pub fn add_plugin<P: plugin::Plugin>(&mut self, plugin: P) -> &mut Self {
        plugin.build(self);
        self
    }

    pub fn add_vc_event<E: VoteCountEvent + 'static>(&mut self) -> &mut Self {
        let apply: VoteCountEventHandler = |data, calculated| {
            let event = serde_json::from_value::<E>(data)?;
            event.process(calculated);
            Ok(())
        };
        self.vc_events.insert((E::ID, E::VERSION), apply);
        self
    }

    pub fn process_vc(
        &self,
        target_post_num: Option<u32>,
        mut events: Vec<VCEvent>,
    ) -> CalculatedVoteCount {
        events.sort_by_key(|e| e.post_number);
        let mut calculated = CalculatedVoteCount::new();

        for event in events {
            if target_post_num.is_some_and(|target| event.post_number > u64::from(target)) {
                break;
            }

            let key = (event.id.as_str(), event.version);
            let Some(&apply) = self.vc_events.get(&key) else {
                eprintln!(
                    "Unknown event {} version {} at post {}",
                    event.id, event.version, event.post_number
                );
                continue;
            };

            if let Err(error) = apply(event.data, &mut calculated) {
                eprintln!(
                    "Invalid payload for {} at post {}: {error}",
                    event.id, event.post_number
                );
            }
        }

        calculated
    }
}
