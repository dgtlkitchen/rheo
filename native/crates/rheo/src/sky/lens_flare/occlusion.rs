//! How the lens flare answers the sun being hidden (WI-133): one easing state per view, kept in
//! the kernel's `Visible` buffer, and the easing step each frame. The kernel's visibility pass
//! measures the open share of the sun's disc and the centre of its open part, and eases both
//! towards the new values by the step given here; its draw pass shapes each element's strength
//! from the eased share (`response` in `lens_flare.glsl`).

/// Views with their own easing state: a viewport's view, or each eye of a stereo viewport.
pub const SLOTS: usize = 8;

/// Bytes of the kernel's `Visible` buffer: two `vec4`s per slot.
pub const VISIBLE_BYTES: usize = SLOTS * 2 * 16;

/// Which view a slot belongs to: the render buffers' instance id and the view's index.
pub type ViewKey = (i64, u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry {
    key: ViewKey,
    /// The frame (process tick) the slot was last drawn in.
    tick: u64,
}

/// The views the flare draws in, each with its slot in the `Visible` buffer. Render thread.
#[derive(Clone, Debug, Default)]
pub struct ViewSlots {
    entries: [Option<Entry>; SLOTS],
}

impl ViewSlots {
    /// The slot of `key` for the frame `tick`, and the easing step to take in it: 1 (take the new
    /// value at once) for a view new to the flare or not drawn last frame, else [`easing_step`]
    /// for `dt` seconds and the flare's `seconds`.
    pub fn claim(&mut self, key: ViewKey, tick: u64, dt: f32, seconds: f32) -> (usize, f32) {
        if let Some(i) = self
            .entries
            .iter()
            .position(|e| e.is_some_and(|e| e.key == key))
        {
            let last = self.entries[i].map_or(0, |e| e.tick);
            self.entries[i] = Some(Entry { key, tick });
            // The same frame again (a second draw, or a paused tree whose views still draw) eases
            // as a frame would, so the flare keeps answering what it sees.
            let step = if last == tick || last.checked_add(1) == Some(tick) {
                easing_step(dt, seconds)
            } else {
                1.0
            };
            return (i, step);
        }
        // A free slot, else the one drawn longest ago.
        let i = self
            .entries
            .iter()
            .position(Option::is_none)
            .or_else(|| {
                self.entries
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, e)| e.map_or(0, |e| e.tick))
                    .map(|(i, _)| i)
            })
            .unwrap_or(0);
        self.entries[i] = Some(Entry { key, tick });
        (i, 1.0)
    }
}

/// How far the eased visibility moves towards the new one in a frame of `dt` seconds, when it
/// takes `seconds` to cover about two thirds of a change: `1 - e^(-dt / seconds)`. 1 when easing
/// is off (`seconds` 0) or the step is not a usable time.
#[must_use]
pub fn easing_step(dt: f32, seconds: f32) -> f32 {
    if seconds.is_nan() || seconds <= 0.0 || !dt.is_finite() || dt < 0.0 {
        return 1.0;
    }
    (1.0 - (-dt / seconds).exp()).clamp(0.0, 1.0)
}

/// The slot index as the float the kernel reads.
#[must_use]
pub fn slot_float(slot: usize) -> f32 {
    u8::try_from(slot.min(SLOTS - 1)).map_or(0.0, f32::from)
}

#[cfg(test)]
mod tests {
    use super::{SLOTS, ViewSlots, easing_step, slot_float};

    #[test]
    fn no_easing_takes_the_new_value_at_once() {
        assert!((easing_step(1.0 / 60.0, 0.0) - 1.0).abs() < f32::EPSILON);
        assert!((easing_step(f32::NAN, 0.1) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn easing_follows_the_frame_step() {
        let s = easing_step(1.0 / 60.0, 0.1);
        assert!((s - (1.0 - (-1.0f32 / 6.0).exp())).abs() < 1e-6, "step {s}");
        // Two half frames cover what one whole frame does.
        let h = easing_step(1.0 / 120.0, 0.1);
        let two = 1.0 - (1.0 - h) * (1.0 - h);
        assert!((two - s).abs() < 1e-6, "{two} vs {s}");
        assert!(easing_step(10.0, 0.1) > 0.999);
    }

    #[test]
    fn a_new_view_snaps_and_then_eases() {
        let mut slots = ViewSlots::default();
        let (a, step) = slots.claim((1, 0), 10, 1.0 / 60.0, 0.1);
        assert!((step - 1.0).abs() < f32::EPSILON);
        let (b, step) = slots.claim((1, 0), 11, 1.0 / 60.0, 0.1);
        assert_eq!(a, b);
        assert!((step - easing_step(1.0 / 60.0, 0.1)).abs() < f32::EPSILON);
        // Drawn again in the same frame (a paused tree): it still eases, and without easing it
        // takes the new value.
        let (_, step) = slots.claim((1, 0), 11, 1.0 / 60.0, 0.1);
        assert!((step - easing_step(1.0 / 60.0, 0.1)).abs() < f32::EPSILON);
        let (_, step) = slots.claim((1, 0), 11, 1.0 / 60.0, 0.0);
        assert!((step - 1.0).abs() < f32::EPSILON);
        // Skipped frames (the flare was off): snap.
        let (_, step) = slots.claim((1, 0), 15, 1.0 / 60.0, 0.1);
        assert!((step - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn views_keep_their_own_slots() {
        let mut slots = ViewSlots::default();
        let (a, _) = slots.claim((1, 0), 1, 0.0, 0.1);
        let (b, _) = slots.claim((1, 1), 1, 0.0, 0.1);
        let (c, _) = slots.claim((2, 0), 1, 0.0, 0.1);
        assert!(a != b && b != c && a != c);
        assert_eq!(slots.claim((1, 1), 2, 0.0, 0.1).0, b);
    }

    #[test]
    fn a_full_table_gives_up_the_oldest_slot() {
        let mut slots = ViewSlots::default();
        for k in 0..SLOTS {
            let tick = u64::try_from(k).unwrap_or(0) + 100;
            slots.claim((i64::try_from(k).unwrap_or(0), 0), tick, 0.0, 0.1);
        }
        let (i, step) = slots.claim((99, 0), 200, 0.0, 0.1);
        assert_eq!(i, 0, "slot 0 was drawn longest ago");
        assert!((step - 1.0).abs() < f32::EPSILON);
        assert!((slot_float(i) - 0.0).abs() < f32::EPSILON);
        assert!((slot_float(SLOTS + 4) - 7.0).abs() < f32::EPSILON);
    }
}
