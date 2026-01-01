use chrono::{DateTime, Local};
use tokio::time::{sleep, Duration};
use uuid::Uuid;
use std::sync::Arc;
use crate::agent::state::AlarmStore;

pub async fn schedule_alarm(
    id: Uuid,
    at: DateTime<Local>,
    store: Arc<AlarmStore>,
) {
    let now = Local::now();

    if at <= now {
        return;
    }

    let delay = (at - now).to_std().unwrap_or(Duration::from_secs(0));
    sleep(delay).await;

    println!("[IRONA] ⏰ Alarm! It is {}", Local::now().format("%I:%M %p"));

    let _ = store.remove(id).ok();
}