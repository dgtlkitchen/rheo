//! `state_at(seed, day, time_of_day)`: the entry point behind `RheoCore` (spec §2.3), plus the
//! fixed phases of one update, view anchors and seek (WI-011, WI-013, WI-025).
//!
//! The state is a pure function of its inputs, so a seek is free: [`Core::seek`] drops the cached
//! timeline and the next update recomputes from the new time. Any seek order lands on the same
//! values (WI-025). No save data is needed: the state is recomputed from the clock (WI-024).

use crate::core::clock::WorldClock;
use crate::core::state::RheoState;
use crate::core::timeline::DayTimeline;
use crate::core::world_time::WorldTime;
use crate::error::SimError;
use crate::units::{Mm, WorldMs};

/// The global weather state at a day and time of day for `seed`.
///
/// `time_of_day` may lie outside one day: it rolls into the previous or next days, so
/// `state_at(s, d, DAY + x) == state_at(s, d + 1, x)`. Input range: any seed; any day and time
/// whose normalised day lies in `i64::MIN..i64::MAX` (the top day has no next day for its
/// timeline).
///
/// ```
/// use rheo_sim::core::state_at::state_at;
/// use rheo_sim::units::WorldMs;
/// let a = state_at(42, 3, WorldMs(43_200_000));
/// assert!(a.is_ok());
/// assert_eq!(a, state_at(42, 3, WorldMs(43_200_000)));
/// ```
///
/// # Errors
///
/// [`SimError::Overflow`] when the normalised day overflows or is `i64::MAX`.
pub fn state_at(seed: u64, day: i64, time_of_day: WorldMs) -> Result<RheoState, SimError> {
    let t = WorldTime::normalised(day, time_of_day)?;
    DayTimeline::build(seed, t.day)?.evaluate(t.time_of_day)
}

/// The fixed phases of one update, in their run order (WI-013).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    /// Read world time from the host's clock.
    ReadTime,
    /// Evaluate the timeline at that time: the global state.
    EvaluateTimeline,
    /// Apply local modifiers per view anchor: the local states.
    ApplyLocal,
    /// Publish the states to the modules.
    Publish,
    /// Emit signals (audio and camera cues) from the published states.
    EmitSignals,
}

impl Phase {
    /// Every phase in run order.
    pub const ORDER: [Self; 5] = [
        Self::ReadTime,
        Self::EvaluateTimeline,
        Self::ApplyLocal,
        Self::Publish,
        Self::EmitSignals,
    ];
}

/// The number of view slots (play view, clip camera, split screen; spec §5.9).
pub const VIEW_SLOTS: usize = 4;

/// Where a view is: the point its visuals and audio follow, never "the player" (WI-011).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewAnchor {
    /// Position in millimetres, Godot axes.
    pub position: [Mm; 3],
}

/// The core's per-run driver: it caches one day's timeline and runs the phases in order.
#[derive(Clone, Debug)]
pub struct Core {
    seed: u64,
    timeline: Option<DayTimeline>,
    time: WorldTime,
    global: RheoState,
    anchors: [Option<ViewAnchor>; VIEW_SLOTS],
    local: [RheoState; VIEW_SLOTS],
}

impl Core {
    /// A core for `seed`, at world time 0 until the first update.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            timeline: None,
            time: WorldTime::default(),
            global: RheoState::default(),
            anchors: [None; VIEW_SLOTS],
            local: [RheoState::default(); VIEW_SLOTS],
        }
    }

    /// Runs one update in [`Phase::ORDER`] from the host's clock, and returns the phases it ran.
    /// Publishing and signals are the host's (`rheo::rig`); here they are markers.
    ///
    /// # Errors
    ///
    /// Propagates [`state_at`]'s errors.
    pub fn update(&mut self, clock: &dyn WorldClock) -> Result<[Phase; 5], SimError> {
        for phase in Phase::ORDER {
            match phase {
                Phase::ReadTime => self.time = clock.world_time()?,
                Phase::EvaluateTimeline => self.global = self.evaluate()?,
                Phase::ApplyLocal => self.apply_local(),
                Phase::Publish | Phase::EmitSignals => {}
            }
        }
        Ok(Phase::ORDER)
    }

    /// Jumps to `world` at once (a replay seek, a spot start, a cut; WI-025). Drops the cached
    /// timeline and recomputes, so every seek order gives the same values as a straight run.
    ///
    /// # Errors
    ///
    /// Propagates [`state_at`]'s errors.
    pub fn seek(&mut self, world: WorldMs) -> Result<(), SimError> {
        self.timeline = None;
        self.time = WorldTime::from_world_ms(world)?;
        self.global = self.evaluate()?;
        self.apply_local();
        Ok(())
    }

    /// Sets or clears the anchor of view `slot` (`0..VIEW_SLOTS`).
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] for a slot outside that range.
    pub fn set_anchor(&mut self, slot: usize, anchor: Option<ViewAnchor>) -> Result<(), SimError> {
        let entry = self
            .anchors
            .get_mut(slot)
            .ok_or(SimError::OutOfRange("view slot"))?;
        *entry = anchor;
        self.apply_local();
        Ok(())
    }

    /// The current world time.
    #[must_use]
    pub fn time(&self) -> WorldTime {
        self.time
    }

    /// The global state of the last update or seek.
    #[must_use]
    pub fn global(&self) -> &RheoState {
        &self.global
    }

    /// The local state of view `slot`, or `None` when the slot has no anchor.
    #[must_use]
    pub fn local(&self, slot: usize) -> Option<&RheoState> {
        self.anchors
            .get(slot)
            .copied()
            .flatten()
            .and_then(|_| self.local.get(slot))
    }

    fn evaluate(&mut self) -> Result<RheoState, SimError> {
        let day = self.time.day;
        let timeline = match self.timeline.take() {
            Some(tl) if tl.day() == day => tl,
            _ => DayTimeline::build(self.seed, day)?,
        };
        let state = timeline.evaluate(self.time.time_of_day);
        self.timeline = Some(timeline);
        state
    }

    /// Stage 1 has no local modifiers (cover, wind zones and fog volumes come with WT-012,
    /// WT-016 and WT-018), so every anchored view sees the global state.
    fn apply_local(&mut self) {
        for (local, anchor) in self.local.iter_mut().zip(self.anchors.iter()) {
            if anchor.is_some() {
                *local = self.global;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Core, Phase, ViewAnchor, state_at};
    use crate::core::clock::GameClock;
    use crate::core::world_time::Rate;
    use crate::units::{Mm, WorldMs};

    #[test]
    fn time_rolls_across_days() {
        let x = WorldMs(1_234_567);
        assert_eq!(
            state_at(3, 9, WorldMs(WorldMs::DAY.0 + x.0)),
            state_at(3, 10, x)
        );
        assert_eq!(
            state_at(3, 9, WorldMs(-1)),
            state_at(3, 8, WorldMs(WorldMs::DAY.0 - 1))
        );
    }

    #[test]
    fn update_reports_the_phase_order_and_matches_state_at() {
        let mut core = Core::new(11);
        let clock = GameClock::new(WorldMs(5 * WorldMs::DAY.0 + 999), Rate::GAME);
        assert_eq!(core.update(&clock), Ok(Phase::ORDER));
        assert_eq!(Ok(*core.global()), state_at(11, 5, WorldMs(999)));
    }

    proptest::proptest! {
        /// Done-when 1: the same values on repeated calls and after any seek order. A core that
        /// seeks through the times in a random order agrees with `state_at` at every stop, and
        /// with a fresh core that jumps straight there.
        #[test]
        fn any_seek_order_gives_the_same_values(
            seed in proptest::prelude::any::<u64>(),
            stops in proptest::collection::vec(-400_000_000_000_i64..400_000_000_000, 1..24),
        ) {
            let mut core = Core::new(seed);
            for &ms in &stops {
                proptest::prop_assert!(core.seek(WorldMs(ms)).is_ok());
                let day = ms.div_euclid(WorldMs::DAY.0);
                let tod = WorldMs(ms.rem_euclid(WorldMs::DAY.0));
                proptest::prop_assert_eq!(Ok(*core.global()), state_at(seed, day, tod));
                proptest::prop_assert_eq!(state_at(seed, day, tod), state_at(seed, day, tod));
                let mut fresh = Core::new(seed);
                proptest::prop_assert!(fresh.seek(WorldMs(ms)).is_ok());
                proptest::prop_assert_eq!(fresh.global(), core.global());
            }
        }

        /// Updates from a running clock (which reuse the cached day timeline) mixed with seeks
        /// (which drop it) agree with `state_at` at every step.
        #[test]
        fn updates_and_seeks_mixed_agree_with_state_at(
            seed in proptest::prelude::any::<u64>(),
            start in -40_000_000_000_i64..40_000_000_000,
            steps in proptest::collection::vec(
                (proptest::prelude::any::<bool>(), 0_i64..3_600_000, -40_000_000_000_i64..40_000_000_000),
                1..32,
            ),
        ) {
            let mut core = Core::new(seed);
            let mut clock = GameClock::new(WorldMs(start), Rate::GAME);
            for &(seek, real_ms, target) in &steps {
                let world = if seek {
                    proptest::prop_assert!(core.seek(WorldMs(target)).is_ok());
                    clock.set(WorldMs(target));
                    target
                } else {
                    proptest::prop_assert!(clock.advance(real_ms).is_ok());
                    proptest::prop_assert!(core.update(&clock).is_ok());
                    crate::core::clock::WorldClock::world_ms(&clock).0
                };
                let day = world.div_euclid(WorldMs::DAY.0);
                let tod = WorldMs(world.rem_euclid(WorldMs::DAY.0));
                proptest::prop_assert_eq!(Ok(*core.global()), state_at(seed, day, tod));
            }
        }

        /// The end of day `d` flows into the start of day `d + 1` without a jump.
        #[test]
        fn days_join(seed in proptest::prelude::any::<u64>(), day in -100_000_i64..100_000) {
            let end = state_at(seed, day, WorldMs(WorldMs::DAY.0 - 1));
            let start = state_at(seed, day + 1, WorldMs(0));
            let next_key = state_at(seed, day, WorldMs::DAY);
            proptest::prop_assert_eq!(&next_key, &start);
            // One millisecond before the key, every fraction is within 1/65536 of the key.
            let (end, start) = (end.unwrap_or_default(), start.unwrap_or_default());
            for (a, b) in end.fractions().iter().zip(start.fractions().iter()) {
                proptest::prop_assert!((a.0 - b.0).abs() <= 1);
            }
        }
    }

    #[test]
    fn anchored_views_get_a_local_state() {
        let mut core = Core::new(1);
        assert!(core.seek(WorldMs(42)).is_ok());
        assert!(core.local(0).is_none());
        let anchor = ViewAnchor {
            position: [Mm(1), Mm(-2), Mm(3)],
        };
        assert!(core.set_anchor(0, Some(anchor)).is_ok());
        assert_eq!(core.local(0), Some(core.global()));
        assert!(core.set_anchor(4, Some(anchor)).is_err());
    }
}
