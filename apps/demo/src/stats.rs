use std::time::Instant;

use orion_core::Ui;

use crate::messages;

const TARGET_FRAME_MS: f64 = 1000.0 / 60.0;
const LATE_FACTOR: f64 = 1.5;

#[derive(Default)]
pub struct Stats {
    pub update_ms: Vec<f64>,
    pub render_ms: Vec<f64>,
    pub interval_ms: Vec<f64>,
}

impl Stats {
    pub fn report(&self, frames: u64, ui: &Ui) {
        eprintln!("frames: {frames}, nodes: {}", ui.node_count());
        eprintln!("  {}", summary(messages::UPDATE_LABEL, &self.update_ms));
        eprintln!("  {}", summary(messages::RENDER_LABEL, &self.render_ms));
        if self.interval_ms.is_empty() {
            return;
        }
        let late_ms = TARGET_FRAME_MS * LATE_FACTOR;
        let late = self.interval_ms.iter().filter(|&&i| i > late_ms).count();
        let fps = 1000.0 / average(&self.interval_ms);
        let interval = summary(messages::INTERVAL_LABEL, &self.interval_ms);
        eprintln!("  {interval}  -> {fps:.1} fps, {late} frames over {late_ms:.0} ms");
    }

    pub fn write_csv(&self, path: &std::path::Path) {
        let rows = self
            .update_ms
            .iter()
            .zip(&self.render_ms)
            .enumerate()
            .map(|(frame, (update, render))| format!("{frame},{update:.4},{render:.4}\n"));
        let csv = std::iter::once(messages::TIMINGS_HEADER.to_owned())
            .chain(rows)
            .collect::<String>();
        std::fs::write(path, csv).expect(messages::NO_TIMINGS);
    }
}

pub fn elapsed_ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

fn average(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn summary(label: &str, values: &[f64]) -> String {
    if values.is_empty() {
        return format!("{label}: -");
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let percentile = |q: f64| sorted[((sorted.len() - 1) as f64 * q).round() as usize];
    let (avg, p50, p99, max) = (
        average(&sorted),
        percentile(0.5),
        percentile(0.99),
        sorted[sorted.len() - 1],
    );
    format!("{label}: avg {avg:.3} ms, p50 {p50:.3}, p99 {p99:.3}, max {max:.3}")
}

#[derive(Default)]
pub struct FrameClock {
    pub frame: u64,
    pub stats: Stats,
    last_present: Option<Instant>,
}

impl FrameClock {
    pub fn count_frame(&mut self) {
        let now = Instant::now();
        if let Some(last) = self.last_present {
            self.stats
                .interval_ms
                .push((now - last).as_secs_f64() * 1000.0);
        }
        self.last_present = Some(now);
        self.frame += 1;
    }
}
