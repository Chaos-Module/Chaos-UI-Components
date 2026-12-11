//! Independent motion primitives. The UI owner supplies elapsed time and owns
//! every animated object. No timer, allocation, or firmware dependency lives here.

/// First-pass timings approved for Chaos. These are not Apple's private values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Press,
    Release,
    Selection,
    Layout,
    Navigation,
    Keyboard,
    Text,
}

impl Preset {
    pub const fn duration_ms(self) -> u32 {
        match self {
            Self::Press => 80,
            Self::Release => 180,
            Self::Selection => 220,
            Self::Layout => 240,
            Self::Navigation => 320,
            Self::Keyboard => 300,
            Self::Text => 120,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Full,
    Reduced,
}

/// A critically damped spring. Velocity is measured in value units per second.
/// Retargeting preserves both position and velocity, including during a reversal.
/// Applications normally animate a normalized 0..1 fraction or screen pixels.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    value: f32,
    target: f32,
    velocity: f32,
    omega: f32,
}

impl Spring {
    pub const fn new(value: f32) -> Self {
        Self { value, target: value, velocity: 0.0, omega: 25.0 }
    }

    pub const fn value(&self) -> f32 {
        self.value
    }

    pub const fn velocity(&self) -> f32 {
        self.velocity
    }

    pub const fn target(&self) -> f32 {
        self.target
    }

    /// Reject invalid input without damaging an in-flight animation.
    pub fn retarget(&mut self, target: f32, preset: Preset, mode: Mode) -> bool {
        if !target.is_finite() || target.abs() > 1_000_000.0 {
            return false;
        }
        self.target = target;
        self.omega = 5_000.0 / preset.duration_ms() as f32;
        if mode == Mode::Reduced {
            self.finish();
        }
        true
    }

    /// Track a pointer directly, then call retarget when the gesture ends.
    pub fn follow(&mut self, value: f32, velocity: f32) -> bool {
        if !value.is_finite() || !velocity.is_finite()
            || value.abs() > 1_000_000.0 || velocity.abs() > 1_000_000.0
        {
            return false;
        }
        self.value = value;
        self.target = value;
        self.velocity = velocity;
        true
    }

    pub fn active(&self) -> bool {
        self.value != self.target || self.velocity != 0.0
    }

    pub fn finish(&mut self) {
        self.value = self.target;
        self.velocity = 0.0;
    }

    /// Advance by wall-clock time, independently of display refresh rate.
    /// A long suspended interval settles immediately instead of replaying stale
    /// motion. Small analytical substeps keep the exponential approximation
    /// accurate at both 30 and 60 Hz without requiring libm on the wearable.
    pub fn advance(&mut self, elapsed_ms: u32) -> f32 {
        if elapsed_ms >= 4_000 {
            self.finish();
            return self.value;
        }
        let mut remaining = elapsed_ms;
        while remaining > 0 && self.active() {
            let step = remaining.min(4);
            remaining -= step;
            let dt = step as f32 * 0.001;
            let x = self.omega * dt;
            let x2 = x * x;
            let decay = 1.0 / (1.0 + x + x2 * 0.5 + x2 * x / 6.0 + x2 * x2 / 24.0);
            let displacement = self.value - self.target;
            let coefficient = self.velocity + self.omega * displacement;
            self.value = self.target + (displacement + coefficient * dt) * decay;
            self.velocity = (self.velocity - self.omega * coefficient * dt) * decay;
            if (self.value - self.target).abs() < 0.00025 && self.velocity.abs() < 0.001 {
                self.finish();
            }
        }
        self.value
    }
}

/// Interpolate RGB channels with an exact endpoint and a clamped fraction.
pub fn mix_color(from: u32, to: u32, fraction: f32) -> u32 {
    let fraction = if fraction.is_finite() { fraction.clamp(0.0, 1.0) } else { 0.0 };
    let mut result = 0;
    for shift in [0, 8, 16] {
        let start = ((from >> shift) & 255) as f32;
        let end = ((to >> shift) & 255) as f32;
        let channel = (start + (end - start) * fraction + 0.5) as u32;
        result |= channel << shift;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversal_keeps_position_and_velocity() {
        let mut spring = Spring::new(0.0);
        spring.retarget(1.0, Preset::Selection, Mode::Full);
        spring.advance(70);
        let before = (spring.value(), spring.velocity());
        spring.retarget(0.0, Preset::Selection, Mode::Full);
        assert_eq!(before, (spring.value(), spring.velocity()));
        spring.advance(1);
        assert!(spring.value() >= before.0);
        spring.advance(2_000);
        assert_eq!(spring.value(), 0.0);
        assert!(!spring.active());
    }

    #[test]
    fn pointer_velocity_continues_after_release() {
        let mut spring = Spring::new(0.0);
        assert!(spring.follow(0.4, 2.0));
        spring.retarget(1.0, Preset::Release, Mode::Full);
        assert_eq!(spring.velocity(), 2.0);
        let step = spring.advance(1) - 0.4;
        assert!((step - 0.002).abs() < 0.0003);
    }

    #[test]
    fn frame_rate_does_not_change_the_motion() {
        let mut fast = Spring::new(0.0);
        fast.retarget(1.0, Preset::Navigation, Mode::Full);
        let mut slow = fast;
        for _ in 0..20 { fast.advance(16); }
        for _ in 0..10 { slow.advance(32); }
        assert!((fast.value() - slow.value()).abs() < 0.00001);
        assert!((fast.velocity() - slow.velocity()).abs() < 0.00001);
    }

    #[test]
    fn rest_to_rest_is_monotonic_and_settles_exactly() {
        let mut spring = Spring::new(0.0);
        spring.retarget(1.0, Preset::Selection, Mode::Full);
        let mut previous = 0.0;
        for _ in 0..180 {
            let value = spring.advance(16);
            assert!(value >= previous && value <= 1.0);
            previous = value;
        }
        assert_eq!(spring.value(), 1.0);
        assert_eq!(spring.velocity(), 0.0);
        assert!(!spring.active());
    }

    #[test]
    fn reduced_motion_and_suspend_finish_pending_motion() {
        let mut spring = Spring::new(0.0);
        spring.retarget(1.0, Preset::Navigation, Mode::Reduced);
        assert_eq!(spring.value(), 1.0);
        assert!(!spring.active());
        spring.retarget(0.0, Preset::Navigation, Mode::Full);
        spring.advance(10_000);
        assert_eq!(spring.value(), 0.0);
        assert!(!spring.active());
    }

    #[test]
    fn invalid_updates_leave_the_animation_intact() {
        let mut spring = Spring::new(0.0);
        spring.retarget(1.0, Preset::Press, Mode::Full);
        assert!(!spring.retarget(f32::NAN, Preset::Press, Mode::Full));
        assert!(!spring.follow(1.0, f32::INFINITY));
        assert_eq!(spring.target(), 1.0);
        assert_eq!(mix_color(0x000000, 0xffffff, 0.5), 0x808080);
        assert_eq!(mix_color(0x2478f5, 0x262626, 2.0), 0x262626);
        assert_eq!(mix_color(0x2478f5, 0x262626, f32::NAN), 0x2478f5);
    }
}
