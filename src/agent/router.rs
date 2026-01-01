use crate::models::intent::Intent;
use chrono::{Duration, Local, NaiveTime, TimeZone};

pub fn route(command: &str) -> Intent {
    let cmd = command.to_lowercase();

    if cmd.contains("time") {
        return Intent::GetTime;
    }

    if cmd.contains("alarm") {
        if let Some(minutes) = extract_number(&cmd) {
            if cmd.contains("minute") {
                let trigger_at = Local::now() + Duration::minutes(minutes as i64);
                return Intent::SetAlarm(trigger_at);
            }
            if cmd.contains("hour") {
                let trigger_at = Local::now() + Duration::hours(minutes as i64);
                return Intent::SetAlarm(trigger_at);
            }
        }

        if let Some(time) = extract_time(&cmd) {
            let today = Local::now().date_naive();
            let trigger_at = Local
                .from_local_datetime(&today.and_time(time))
                .single()
                .unwrap_or_else(|| Local::now() + Duration::days(1));
            return Intent::SetAlarm(trigger_at);
            /*let at = today.and_time(time)
                .map(|t| Local.from_local_datetime(&t).unwrap());
            if let Some(at) = at {
                return Intent::SetAlarm (at);
            }*/
        }
    }

    Intent::Unknown
}

fn extract_number(cmd: &str) -> Option<i64> {
    cmd.split_whitespace().find_map(|w| w.parse().ok())
}

fn extract_time(cmd: &str) -> Option<NaiveTime> {
    for part in cmd.split_whitespace() {
        if let Ok(t) = NaiveTime::parse_from_str(part, "%H:%M") {
            return Some(t);
        }
    }
    None
}
