use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Serialize)]
pub struct CalculatedVoteCount {
    pub players: HashMap<u64, CalculatedPlayer>,

    pub current_day: u32,
    pub majority_enabled: bool,
    pub vote_skipping_enabled: bool,
    pub vote_locking_enabled: bool,

    pub wagons: HashMap<u64, HashSet<u64>>,
    pub skipping: HashSet<u64>,
}

#[derive(Debug, Serialize)]
pub struct CalculatedPlayer {
    pub id: u64,
    pub is_alive: bool,
    pub vote_weight: u16,
    pub vote_penalty: u16,
    pub can_be_voted: bool,
    pub can_vote: bool,
    pub counts_for_majority: bool,
}

impl CalculatedPlayer {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            is_alive: true,
            vote_weight: 1,
            vote_penalty: 0,
            can_be_voted: true,
            can_vote: true,
            counts_for_majority: true,
        }
    }
}

impl CalculatedVoteCount {
    pub fn new() -> Self {
        Self {
            players: HashMap::new(),
            current_day: 1,
            majority_enabled: true,
            vote_skipping_enabled: true,
            vote_locking_enabled: false,
            wagons: HashMap::new(),
            skipping: HashSet::new(),
        }
    }

    pub fn has_majority(&self) -> bool {
        if !self.majority_enabled {
            return false;
        }

        let player_count = self
            .players
            .values()
            .filter(|player| player.is_alive && player.counts_for_majority)
            .count();
        let majority = (player_count / 2 + 1) as u64;

        (self.vote_skipping_enabled && self.total_vote_weight(&self.skipping) >= majority)
            || self.players.iter().any(|(id, player)| {
                if !player.is_alive || !player.can_be_voted {
                    return false;
                }

                let vote_weight = self
                    .wagons
                    .get(id)
                    .map_or(0, |voters| self.total_vote_weight(voters));

                vote_weight + u64::from(player.vote_penalty) >= majority
            })
    }

    fn total_vote_weight(&self, voters: &HashSet<u64>) -> u64 {
        voters
            .iter()
            .filter_map(|id| self.players.get(id))
            .filter(|player| player.is_alive)
            .map(|player| u64::from(player.vote_weight))
            .sum()
    }

    pub fn has_vote(&self, id: u64) -> bool {
        self.skipping.contains(&id) || self.wagons.values().any(|voters| voters.contains(&id))
    }

    pub fn remove_vote(&mut self, id: u64) {
        self.wagons.retain(|_, voters| {
            voters.remove(&id);
            !voters.is_empty()
        });
        self.skipping.remove(&id);
    }
}
