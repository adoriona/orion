use crate::style::{AnimValue, Animatable, Easing, Timing};

#[derive(Debug, Clone)]
pub(super) struct Transition {
    pub property: Animatable,
    pub to: AnimValue,
    from: AnimValue,
    elapsed: f32,
    duration: f32,
    easing: Easing,
}

impl Transition {
    pub fn new(property: Animatable, from: AnimValue, to: AnimValue, timing: Timing) -> Self {
        Self {
            property,
            from,
            to,
            elapsed: -timing.delay,
            duration: timing.duration,
            easing: timing.easing,
        }
    }

    pub fn advance(&mut self, dt_ms: f32) {
        self.elapsed += dt_ms;
    }

    pub fn done(&self) -> bool {
        self.elapsed >= self.duration
    }

    pub fn value(&self) -> AnimValue {
        if self.done() {
            return self.to.clone();
        }
        if self.elapsed <= 0.0 {
            return self.from.clone();
        }
        let progress = self.easing.at(self.elapsed / self.duration);
        self.from.mix(&self.to, progress)
    }
}
