use crate::engine::votecounter::event::VCEvent;
use serde_json::Value;
use sqlx::{FromRow, types::time::OffsetDateTime};
use std::num::TryFromIntError;

#[derive(Debug, FromRow)]
pub struct MafiaEngineEvent {
    pub id: u64,
    pub votecounter_id: u64,
    pub post_number: u32,
    pub event_type: String,
    pub version: u32,
    pub data: Value,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl TryFrom<MafiaEngineEvent> for VCEvent {
    type Error = TryFromIntError;

    fn try_from(row: MafiaEngineEvent) -> Result<Self, Self::Error> {
        Ok(Self {
            post_number: u64::from(row.post_number),
            id: row.event_type,
            version: u16::try_from(row.version)?,
            data: row.data,
        })
    }
}
