//! Turns times into the texts the UI shows.

use chrono::{DateTime, Local};

fn local(at: i64) -> DateTime<Local> {
    DateTime::from_timestamp(at, 0)
        .unwrap_or_default()
        .with_timezone(&Local)
}

/// "15:50" today, "tomorrow 15:50", otherwise "Fri 12/03 15:50".
pub fn when(at: i64, now: i64) -> String {
    let (time, today) = (local(at), local(now).date_naive());
    let clock = time.format("%H:%M");
    match (time.date_naive() - today).num_days() {
        0 => clock.to_string(),
        1 => format!("tomorrow {clock}"),
        _ => {
            use chrono::Datelike;
            let day = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
                [time.weekday().num_days_from_monday() as usize];
            format!("{day} {} {clock}", time.format("%m/%d"))
        }
    }
}

pub fn duration(seconds: i64) -> String {
    let minutes = seconds.max(0) / 60;
    match (minutes / 1440, minutes / 60 % 24, minutes % 60) {
        (0, 0, m) => format!("{m} min"),
        (0, h, 0) => format!("{h} h"),
        (0, h, m) => format!("{h} h {m} min"),
        (d, 0, _) => format!("{d} d"),
        (d, h, _) => format!("{d} d {h} h"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration(59), "0 min");
        assert_eq!(duration(3 * 3600 + 120), "3 h 2 min");
        assert_eq!(duration(2 * 86_400 + 3600), "2 d 1 h");
    }
}
