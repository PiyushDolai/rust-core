use chrono::{DateTime, Local};
use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Alarm {
    pub id: Uuid,
    pub trigger_at: DateTime<Local>,
}