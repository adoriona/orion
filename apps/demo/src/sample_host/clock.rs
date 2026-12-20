use serde_json::{Value as Json, json};

const REAL_MS_PER_MINUTE: f64 = 250.0;
const START_MINUTE: f64 = 8.0 * 60.0;
const MINUTES_PER_DAY: f64 = 24.0 * 60.0;
const MINUTES_PER_HOUR: u32 = 60;

#[derive(Default)]
pub struct Clock {
    elapsed_ms: f64,
}

impl Clock {
    pub fn advance(&mut self, elapsed_ms: f64) {
        self.elapsed_ms += elapsed_ms;
    }

    pub fn state(&self) -> Vec<(&'static str, Json)> {
        let minutes = START_MINUTE + self.elapsed_ms / REAL_MS_PER_MINUTE;
        let day = (minutes / MINUTES_PER_DAY).floor() as u32 + 1;
        let minute_of_day = (minutes % MINUTES_PER_DAY) as u32;
        let time = format!(
            "{:02}:{:02}",
            minute_of_day / MINUTES_PER_HOUR,
            minute_of_day % MINUTES_PER_HOUR
        );
        vec![("clock.time", json!(time)), ("clock.day", json!(day))]
    }
}
