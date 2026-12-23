use crate::style::{AnimValue, Animatable, Animation, ComputedStyle, Keyframes, StyleSheet, Track};

/// An `animation` of an element and how far it is.
#[derive(Debug, Clone)]
struct Playback {
    animation: Animation,
    tracks: Vec<Track>,
    elapsed: f32,
}

impl Playback {
    fn end(&self) -> f32 {
        let Animation {
            duration,
            iterations,
            ..
        } = self.animation;
        if duration == 0.0 {
            0.0
        } else {
            duration * iterations
        }
    }

    fn running(&self, reduced: bool) -> bool {
        !reduced && !self.animation.paused && self.elapsed < self.end()
    }

    fn advance(&mut self, dt_ms: f32) {
        self.elapsed += dt_ms;
        // Going there and back is the longest cycle; the clock stays small on endless ones.
        let cycle = self.animation.duration * 2.0;
        if self.end().is_infinite() && self.elapsed > cycle {
            self.elapsed %= cycle;
        }
    }

    /// How far it is between the keyframes; `None` while it changes nothing.
    fn progress(&self, reduced: bool) -> Option<f32> {
        let Animation {
            duration,
            iterations,
            fill,
            ..
        } = self.animation;
        let end = self.end();
        if reduced && end.is_infinite() {
            return None;
        }
        let times = if reduced || self.elapsed >= end {
            fill.after.then_some(iterations)?
        } else if self.elapsed < 0.0 {
            return fill.before.then(|| self.directed(0.0, 0.0));
        } else {
            let times = self.elapsed / duration;
            return Some(self.directed(times.floor(), times.fract()));
        };
        let whole = !times.is_finite() || times.fract() == 0.0;
        Some(match whole && times > 0.0 {
            true => self.directed(iterations - 1.0, 1.0),
            false => self.directed(times.floor(), times.fract()),
        })
    }

    fn directed(&self, iteration: f32, progress: f32) -> f32 {
        let direction = self.animation.direction;
        let odd = direction.alternate && iteration % 2.0 == 1.0;
        match direction.reverse != odd {
            true => 1.0 - progress,
            false => progress,
        }
    }
}

/// The animations of an element, over the style it has without them.
#[derive(Debug, Clone, Default)]
pub(super) struct Playing {
    list: Vec<Playback>,
    base: Vec<(Animatable, AnimValue)>,
}

impl Playing {
    /// The animations `style` asks for; those that were already going keep their place.
    pub fn follow(
        before: Option<Self>,
        style: &ComputedStyle,
        sheets: &[(String, StyleSheet)],
    ) -> Option<Self> {
        let mut before = before.unwrap_or_default().list;
        let mut playing = Self::default();
        for animation in style.animation.iter().flat_map(|lists| lists.each()) {
            let Some(keyframes) = Keyframes::find(sheets, &animation.name) else {
                continue;
            };
            let same = |old: &Playback| old.animation.name == animation.name;
            let elapsed = match before.iter().position(same) {
                Some(index) => before.remove(index).elapsed,
                None => -animation.delay,
            };
            playing.list.push(Playback {
                tracks: keyframes.tracks(style),
                animation,
                elapsed,
            });
        }
        let tracks = playing.list.iter().flat_map(|playback| &playback.tracks);
        for track in tracks {
            if !playing.base.iter().any(|(own, _)| *own == track.property) {
                let base = (track.property, track.property.read(style));
                playing.base.push(base);
            }
        }
        (!playing.list.is_empty()).then_some(playing)
    }

    /// The value of a property without the animations; `None` when they do not touch it.
    pub fn base(&self, property: Animatable) -> Option<&AnimValue> {
        let own = self.base.iter().find(|(own, _)| *own == property);
        own.map(|(_, value)| value)
    }

    pub fn set_base(&mut self, property: Animatable, value: AnimValue) -> bool {
        let own = self.base.iter_mut().find(|(own, _)| *own == property);
        own.map(|(_, base)| *base = value).is_some()
    }

    pub fn running(&self, reduced: bool) -> bool {
        self.list.iter().any(|playback| playback.running(reduced))
    }

    pub fn moves(&self, reduced: bool) -> bool {
        let running = self.list.iter().filter(|p| p.running(reduced));
        let mut tracks = running.flat_map(|playback| &playback.tracks);
        tracks.any(|track| track.property == Animatable::Transform)
    }

    pub fn touches(&self, matches: fn(Animatable) -> bool) -> bool {
        self.base.iter().any(|&(property, _)| matches(property))
    }

    pub fn advance(&mut self, dt_ms: f32) {
        for playback in self.list.iter_mut().filter(|p| p.running(false)) {
            playback.advance(dt_ms);
        }
    }

    /// Later animations win over earlier ones, and all of them over the style.
    pub fn show(&self, style: &mut ComputedStyle, reduced: bool) {
        for (property, value) in &self.base {
            property.write(style, value.clone());
        }
        for playback in &self.list {
            let Some(progress) = playback.progress(reduced) else {
                continue;
            };
            for track in &playback.tracks {
                let value = track.at(progress, playback.animation.easing);
                track.property.write(style, value);
            }
        }
    }
}
