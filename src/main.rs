mod agent;
mod backends;
mod ipc;
mod models;
mod services;

use agent::{router, scheduler, state::AlarmStore};
use services::alarm::Alarm;
use services::time;
use std::sync::Arc;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    println!("🤖 Irona core started");

    let store = Arc::new(AlarmStore::new().expect("Failed to open alarm store"));

    // Reload alarms
    for alarm in store.load_all().unwrap() {
    let store_clone = Arc::clone(&store);
    tokio::spawn(
        scheduler::schedule_alarm(alarm.id, alarm.trigger_at, store_clone)
    );
}

    println!("Type a command (e.g. 'What time is it', 'set alarm'):");

    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    match router::route(&input) {
        models::intent::Intent::GetTime => {
            let current_time = time::current_time_spoken();
            println!("[IRONA] {}", current_time);
        }
        models::intent::Intent::SetAlarm(at) => {
            let alarm = Alarm {
                id: Uuid::new_v4(),
                trigger_at: at,
            };

            store.save(&alarm).unwrap();
            println!("[IRONA] Alarm set for {}", at.format("%I:%M %p"));

            let store_clone = Arc::clone(&store);
            tokio::spawn(
                scheduler::schedule_alarm(alarm.id, alarm.trigger_at, store_clone)
            );
        }
        _ => {
            println!("[IRONA] Sorry, I didn’t understand.");
        }
    }
}
