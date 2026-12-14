//! Independent motion primitives. The UI owner supplies elapsed time and owns
//! every animated object. No timer, allocation, or firmware dependency lives here.

/// First-pass timings approved for Chaos. These are not Apple's private values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Press,
    Release,
    Selection,
    SelectionMark,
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
            Self::SelectionMark => 120,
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

/// Q15 units. ONE represents 1.0 or one pixel, depending on the property.
pub const ONE: i32 = 1 << 15;

// Exact signed division by 1000 using Cortex-M33's 32-bit divide. Large values
// use a bounded remainder loop; ordinary normalized UI motion takes the fast
// path. This keeps the native object independent of __aeabi_ldivmod.
fn milliseconds(value: i64) -> i64 {
    let magnitude = value.unsigned_abs();
    let high = (magnitude >> 32) as u32;
    let low = magnitude as u32;
    let mut remainder = high % 1_000;
    let mut quotient = 0_u32;
    if high == 0 {
        quotient = low / 1_000;
    } else {
        for bit in (0..32).rev() {
            remainder = (remainder << 1) | ((low >> bit) & 1);
            if remainder >= 1_000 {
                remainder -= 1_000;
                quotient |= 1 << bit;
            }
        }
    }
    let result = (((high / 1_000) as u64) << 32 | quotient as u64) as i64;
    if value < 0 {
        -result
    } else {
        result
    }
}

/// A critically damped spring. Position and velocity use Q15 fixed point,
/// with velocity measured per second. Device code needs no floating runtime.
/// Retargeting preserves both position and velocity, including during a reversal.
/// Applications normally animate a normalized 0..1 fraction or screen pixels.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    value: i64,
    target: i64,
    velocity: i64,
    omega: i64,
}

impl Spring {
    pub const fn new(value: i32) -> Self {
        Self {
            value: value as i64,
            target: value as i64,
            velocity: 0,
            omega: 25 * ONE as i64,
        }
    }

    pub const fn value(&self) -> i32 {
        self.value as i32
    }

    pub const fn velocity(&self) -> i64 {
        self.velocity
    }

    pub const fn target(&self) -> i32 {
        self.target as i32
    }

    pub fn retarget(&mut self, target: i32, preset: Preset, mode: Mode) {
        self.target = target as i64;
        self.omega = (5_000 * ONE / preset.duration_ms() as i32) as i64;
        if mode == Mode::Reduced {
            self.finish();
        }
    }

    /// Track a pointer directly, then call retarget when the gesture ends.
    pub fn follow(&mut self, value: i32, velocity: i32) {
        self.value = value as i64;
        self.target = value as i64;
        self.velocity = velocity as i64;
    }

    pub fn active(&self) -> bool {
        self.value != self.target || self.velocity != 0
    }

    pub fn finish(&mut self) {
        self.value = self.target;
        self.velocity = 0;
    }

    /// Advance by wall-clock time, independently of display refresh rate.
    /// A long suspended interval settles immediately instead of replaying stale
    /// motion. Small analytical substeps keep the exponential approximation
    /// accurate at both 30 and 60 Hz without requiring libm on the wearable.
    pub fn advance(&mut self, elapsed_ms: u32) -> i32 {
        if elapsed_ms >= 4_000 {
            self.finish();
            return self.value();
        }
        let mut remaining = elapsed_ms;
        while remaining > 0 && self.active() {
            let step = remaining.min(4);
            remaining -= step;
            let dt = step as i64;
            let x = self.omega as i32 * step as i32 / 1_000;
            let x2 = x * x / ONE;
            let denominator = ONE + x + x2 / 2 + x2 * x / (6 * ONE) + x2 * x2 / (24 * ONE);
            // ONE squared fits i32, so Cortex-M33 uses its native division.
            let decay = ((ONE * ONE) / denominator) as i64;
            let displacement = self.value - self.target;
            let coefficient = self.velocity + ((self.omega * displacement) >> 15);
            self.value = (self.target
                + (((displacement + milliseconds(coefficient * dt)) * decay) >> 15))
                .clamp(i32::MIN as i64, i32::MAX as i64);
            self.velocity =
                ((self.velocity - milliseconds(((self.omega * coefficient) >> 15) * dt)) * decay)
                    >> 15;
            // Quantized substeps can rest within a fraction of a pixel. These
            // thresholds are below 1/1000 position unit and 1/64 unit/second.
            if (self.value - self.target).abs() < (ONE / 1_024) as i64
                && self.velocity.abs() < (ONE / 64) as i64
            {
                self.finish();
            }
        }
        self.value()
    }
}

/// Interpolate RGB channels with an exact endpoint and a clamped fraction.
pub fn mix_color(from: u32, to: u32, fraction: i32) -> u32 {
    let fraction = fraction.clamp(0, ONE);
    let mut result = 0;
    for shift in [0, 8, 16] {
        let start = ((from >> shift) & 255) as i32;
        let end = ((to >> shift) & 255) as i32;
        let channel = ((start * ONE + (end - start) * fraction + ONE / 2) / ONE) as u32;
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
    pub value: i32,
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
    fn default() -> Self {
        Self::new()
    }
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
    pub fn animate(&mut self, key: Key, from: i32, to: i32, preset: Preset, mode: Mode) -> bool {
        if key.owner.page == 0 || key.object == 0 {
            return false;
        }
        if let Some(track) = self
            .entries
            .iter_mut()
            .flatten()
            .find(|track| track.key == key)
        {
            track.spring.retarget(to, preset, mode);
            return true;
        }
        let mut spring = Spring::new(from);
        spring.retarget(to, preset, mode);
        let Some(slot) = self.entries.iter_mut().find(|slot| slot.is_none()) else {
            return false;
        };
        *slot = Some(Track { key, spring });
        true
    }

    pub fn cancel_owner(&mut self, owner: Owner) {
        for slot in &mut self.entries {
            if slot.is_some_and(|track| track.key.owner == owner) {
                *slot = None;
            }
        }
    }

    pub fn cancel_object(&mut self, object: usize) {
        for slot in &mut self.entries {
            if slot.is_some_and(|track| track.key.object == object) {
                *slot = None;
            }
        }
    }

    /// Produce a batch before invoking any firmware renderer. The output must
    /// have capacity N so no track loses elapsed time or its terminal frame.
    pub fn advance(&mut self, elapsed_ms: u32, frames: &mut [Option<Frame>; N]) -> usize {
        frames.fill(None);
        let mut count = 0;
        for slot in &mut self.entries {
            if let Some(track) = slot {
                frames[count] = Some(Frame {
                    key: track.key,
                    value: track.spring.advance(elapsed_ms),
                });
                count += 1;
                if !track.spring.active() {
                    *slot = None;
                }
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
        let mut spring = Spring::new(0);
        spring.retarget(ONE, Preset::Selection, Mode::Full);
        spring.advance(70);
        let before = (spring.value(), spring.velocity());
        spring.retarget(0, Preset::Selection, Mode::Full);
        assert_eq!(before, (spring.value(), spring.velocity()));
        spring.advance(1);
        assert!(spring.value() >= before.0);
        spring.advance(2_000);
        assert_eq!(spring.value(), 0);
        assert!(!spring.active());
    }

    #[test]
    fn pointer_velocity_continues_after_release() {
        let mut spring = Spring::new(0);
        spring.follow(ONE * 2 / 5, ONE * 2);
        spring.retarget(ONE, Preset::Release, Mode::Full);
        assert_eq!(spring.velocity(), (ONE * 2) as i64);
        let step = spring.advance(1) - ONE * 2 / 5;
        assert!((step - ONE / 500).abs() < 12);
    }

    #[test]
    fn frame_rate_does_not_change_the_motion() {
        let mut fast = Spring::new(0);
        fast.retarget(ONE, Preset::Navigation, Mode::Full);
        let mut slow = fast;
        for _ in 0..20 {
            fast.advance(16);
        }
        for _ in 0..10 {
            slow.advance(32);
        }
        assert!((fast.value() - slow.value()).abs() < 4);
        assert!((fast.velocity() - slow.velocity()).abs() < 4);
    }

    #[test]
    fn rest_to_rest_is_monotonic_and_settles_exactly() {
        let mut spring = Spring::new(0);
        spring.retarget(ONE, Preset::Selection, Mode::Full);
        let mut previous = 0;
        for _ in 0..180 {
            let value = spring.advance(16);
            assert!(value >= previous && value <= ONE);
            previous = value;
        }
        assert_eq!(spring.value(), ONE);
        assert_eq!(spring.velocity(), 0);
        assert!(!spring.active());
    }

    #[test]
    fn reduced_motion_and_suspend_finish_pending_motion() {
        let mut spring = Spring::new(0);
        spring.retarget(ONE, Preset::Navigation, Mode::Reduced);
        assert_eq!(spring.value(), ONE);
        assert!(!spring.active());
        spring.retarget(0, Preset::Navigation, Mode::Full);
        spring.advance(10_000);
        assert_eq!(spring.value(), 0);
        assert!(!spring.active());
    }

    #[test]
    fn full_fixed_point_range_and_color_endpoints_are_bounded() {
        let mut spring = Spring::new(i32::MIN);
        spring.retarget(i32::MAX, Preset::Press, Mode::Full);
        for _ in 0..200 {
            spring.advance(16);
        }
        spring.advance(4_000);
        assert_eq!(spring.value(), i32::MAX);
        assert_eq!(mix_color(0, 0xffffff, ONE / 2), 0x808080);
        assert_eq!(mix_color(0x2478f5, 0x262626, ONE * 2), 0x262626);
        assert_eq!(mix_color(0x2478f5, 0x262626, -ONE), 0x2478f5);
    }

    #[test]
    fn millisecond_conversion_matches_signed_division_at_word_boundaries() {
        for value in [
            i64::MIN,
            -i64::MAX,
            -(u32::MAX as i64),
            -1_001,
            -1,
            0,
            1,
            999,
            1_000,
            1_001,
            u32::MAX as i64,
            u32::MAX as i64 + 1,
            i64::MAX,
        ] {
            assert_eq!(milliseconds(value), value / 1_000);
        }
    }

    fn key(generation: u32, object: usize) -> Key {
        Key {
            owner: Owner {
                page: 1,
                generation,
            },
            object,
            property: 0,
        }
    }

    #[test]
    fn page_generation_cancellation_keeps_the_new_tree_alive() {
        let mut tracks = Tracks::<3>::new();
        tracks.animate(key(1, 10), 0, ONE, Preset::Press, Mode::Full);
        tracks.animate(key(2, 10), 0, ONE, Preset::Press, Mode::Full);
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
        assert!(tracks.animate(key(1, 10), 0, ONE, Preset::Press, Mode::Full));
        assert!(!tracks.animate(key(1, 11), 0, ONE, Preset::Press, Mode::Full));
        let mut frames = [None; 1];
        tracks.advance(40, &mut frames);
        let before = frames[0].unwrap().value;
        assert!(tracks.animate(key(1, 10), 0, 0, Preset::Release, Mode::Full));
        tracks.advance(0, &mut frames);
        assert_eq!(frames[0].unwrap().value, before);
        tracks.advance(4_000, &mut frames);
        assert_eq!(frames[0].unwrap().value, 0);
        assert!(!tracks.pending());
        assert!(tracks.animate(key(1, 11), 0, ONE, Preset::Press, Mode::Reduced));
        tracks.advance(0, &mut frames);
        assert_eq!(frames[0].unwrap().value, ONE);
        assert!(!tracks.pending());
    }
}
