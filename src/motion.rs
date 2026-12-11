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
        let value = if value.is_finite() && value.abs() <= 1_000_000.0 { value } else { 0.0 };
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

/// A page instance. Increment the generation whenever a page tree is rebuilt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    pub page: usize,
    pub generation: u32,
}

/// Host-defined property IDs keep this scheduler independent of LVGL versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub owner: Owner,
    pub object: usize,
    pub property: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub key: Key,
    pub value: f32,
}

#[derive(Clone, Copy)]
struct Track {
    key: Key,
    spring: Spring,
}

/// Bounded storage supplied by the host. Completed tracks are returned once,
/// then released. Cancellation never calls a renderer for a destroyed object.
pub struct Tracks<const N: usize> {
    entries: [Option<Track>; N],
}

impl<const N: usize> Default for Tracks<N> {
    fn default() -> Self { Self::new() }
}

impl<const N: usize> Tracks<N> {
    pub const fn new() -> Self {
        Self { entries: [None; N] }
    }

    pub fn pending(&self) -> bool {
        self.entries.iter().any(Option::is_some)
    }

    /// Existing tracks retain their velocity. A full pool refuses a new track
    /// so the caller can apply its final value immediately, preserving function.
    pub fn animate(&mut self, key: Key, from: f32, to: f32, preset: Preset, mode: Mode) -> bool {
        if key.owner.page == 0 || key.object == 0 || !from.is_finite() || from.abs() > 1_000_000.0 {
            return false;
        }
        if let Some(track) = self.entries.iter_mut().flatten().find(|track| track.key == key) {
            return track.spring.retarget(to, preset, mode);
        }
        let mut spring = Spring::new(from);
        if !spring.retarget(to, preset, mode) { return false; }
        let Some(slot) = self.entries.iter_mut().find(|slot| slot.is_none()) else { return false; };
        *slot = Some(Track { key, spring });
        true
    }

    pub fn cancel_owner(&mut self, owner: Owner) {
        for slot in &mut self.entries {
            if slot.is_some_and(|track| track.key.owner == owner) { *slot = None; }
        }
    }

    pub fn cancel_object(&mut self, object: usize) {
        for slot in &mut self.entries {
            if slot.is_some_and(|track| track.key.object == object) { *slot = None; }
        }
    }

    /// Produce a batch before invoking any firmware renderer. The output must
    /// have capacity N so no track loses elapsed time or its terminal frame.
    pub fn advance(&mut self, elapsed_ms: u32, frames: &mut [Option<Frame>; N]) -> usize {
        frames.fill(None);
        let mut count = 0;
        for slot in &mut self.entries {
            if let Some(track) = slot {
                frames[count] = Some(Frame { key: track.key, value: track.spring.advance(elapsed_ms) });
                count += 1;
                if !track.spring.active() { *slot = None; }
            }
        }
        count
    }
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
        assert_eq!(Spring::new(f32::NAN).value(), 0.0);
    }

    fn key(generation: u32, object: usize) -> Key {
        Key { owner: Owner { page: 1, generation }, object, property: 0 }
    }

    #[test]
    fn page_generation_cancellation_keeps_the_new_tree_alive() {
        let mut tracks = Tracks::<3>::new();
        tracks.animate(key(1, 10), 0.0, 1.0, Preset::Press, Mode::Full);
        tracks.animate(key(2, 10), 0.0, 1.0, Preset::Press, Mode::Full);
        tracks.cancel_owner(key(1, 10).owner);
        let mut frames = [None; 3];
        assert_eq!(tracks.advance(16, &mut frames), 1);
        assert_eq!(frames[0].unwrap().key, key(2, 10));
        tracks.cancel_object(10);
        assert!(!tracks.pending());
        assert_eq!(tracks.advance(16, &mut frames), 0);
        assert!(frames.iter().all(Option::is_none));
    }

    #[test]
    fn full_pool_retargets_existing_objects_and_reclaims_completed_slots() {
        let mut tracks = Tracks::<1>::new();
        assert!(tracks.animate(key(1, 10), 0.0, 1.0, Preset::Press, Mode::Full));
        assert!(!tracks.animate(key(1, 11), 0.0, 1.0, Preset::Press, Mode::Full));
        let mut frames = [None; 1];
        tracks.advance(40, &mut frames);
        let before = frames[0].unwrap().value;
        assert!(tracks.animate(key(1, 10), 0.0, 0.0, Preset::Release, Mode::Full));
        tracks.advance(0, &mut frames);
        assert_eq!(frames[0].unwrap().value, before);
        tracks.advance(4_000, &mut frames);
        assert_eq!(frames[0].unwrap().value, 0.0);
        assert!(!tracks.pending());
        assert!(tracks.animate(key(1, 11), 0.0, 1.0, Preset::Press, Mode::Reduced));
        tracks.advance(0, &mut frames);
        assert_eq!(frames[0].unwrap().value, 1.0);
        assert!(!tracks.pending());
    }
}
