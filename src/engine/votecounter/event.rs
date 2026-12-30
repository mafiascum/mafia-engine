use crate::engine::votecounter::calculated::CalculatedVoteCount;
use serde::{Serialize, de::DeserializeOwned};

pub struct VCEvent {
    pub post_number: u64,
    pub id: String,
    pub version: u16,
    pub data: serde_json::Value,
}

pub trait VoteCountEvent: Serialize + DeserializeOwned {
    const ID: &'static str;
    const VERSION: u16 = 1;

    fn process(&self, vc: &mut CalculatedVoteCount);

    fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string(self)
    }

    fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }
}
