use sqlx::{FromRow, types::time::OffsetDateTime};

#[derive(Debug, FromRow)]
pub struct MafiaEngineVotecounter {
    pub id: u64,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}
