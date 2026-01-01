use chrono::Local;

pub fn current_time_spoken() -> String {
    let now = Local::now();
    format!("The current time is {}", now.format("%I:%M %p"))
}