use chrono::{DateTime, Local};

#[derive(Debug)]
pub enum Intent {
    GetTime,
    SetAlarm(DateTime<Local>),
    Unknown,
}