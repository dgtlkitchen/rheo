//! `state_at(seed, day, time_of_day)` and `weather_at`: the entry points behind `RheoCore`
//! (spec §2.3), plus the fixed phases of one update, the source order, signals, view anchors and
//! seek (WI-010, WI-011, WI-013, WI-017, WI-025).
//!
//! The weather is a pure function of its inputs, so a seek is free: [`Core::seek`] drops the
//! cached timeline and the next update recomputes from the new time. Any seek order lands on the
//! same values (WI-025). No save data is needed: the weather is recomputed from the clock
//! (WI-024).

use crate::core::clock::WorldClock;
use crate::core::schedule::Config;
use crate::core::signals::{Signal, SignalState};
use crate::core::sources::{Pins, Source, Sources};
use crate::core::state::RheoState;
use crate::core::timeline::{DayTimeline, Weather};
use crate::core::world_time::WorldTime;
use crate::error::SimError;
use crate::units::{Mm, WorldMs};

/// The scheduled weather at a day and time of day for `seed`, from the built-in presets on the
/// default calendar: the state, the surface, the temperature and the preset weights.
///
/// `time_of_day` may lie outside one day: it rolls into the previous or next days, so
/// `weather_at(s, d, DAY + x) == weather_at(s, d + 1, x)`. Input range: any seed; any day and
/// time whose normalised day the calendar handles with its neighbours (about ±2^40 days).
///
/// # Errors
///
/// [`SimError::Overflow`] or [`SimError::OutOfRange`] outside that range.
pub fn weather_at(seed: u64, day: i64, time_of_day: WorldMs) -> Result<Weather, SimError> {
    weather_at_with(&Config::BUILTIN, seed, day, time_of_day)
}

/// [`weather_at`] for any configuration.
///
/// # Errors
///
/// As [`weather_at`]; also for a preset set that `schedule::check` rejects.
pub fn weather_at_with(
    config: &Config,
    seed: u64,
    day: i64,
    time_of_day: WorldMs,
) -> Result<Weather, SimError> {
    let t = WorldTime::normalised(day, time_of_day)?;
    DayTimeline::build_with(config, seed, t.day)?.evaluate(t.time_of_day)
}

/// The global weather state at a day and time of day for `seed`: the state part of
/// [`weather_at`], with the same input range.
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
/// As [`weather_at`].
pub fn state_at(seed: u64, day: i64, time_of_day: WorldMs) -> Result<RheoState, SimError> {
    weather_at(seed, day, time_of_day).map(|w| w.state)
}

/// The fixed phases of one update, in their run order (WI-013).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    /// Read world time from the host's clock.
    ReadTime,
    /// Evaluate the timeline at that time: the scheduled weather.
    EvaluateTimeline,
    /// Apply the sources after the schedule, in their fixed order (WI-010): the global weather
    /// and the weather per view anchor.
    ApplyLocal,
    /// Publish the weather to the modules.
    Publish,
    /// Emit signals from the published weather.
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
    config: Config,
    timeline: Option<DayTimeline>,
    time: WorldTime,
    scheduled: Weather,
    global: Weather,
    anchors: [Option<ViewAnchor>; VIEW_SLOTS],
    local: [Weather; VIEW_SLOTS],
    sources: Sources,
    signal_state: SignalState,
    fired: Vec<Signal>,
}

impl Core {
    /// A core for `seed` on the built-in presets, at world time 0 until the first update.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::with_config(seed, Config::BUILTIN)
    }

    /// A core for `seed` on `config`.
    #[must_use]
    pub fn with_config(seed: u64, config: Config) -> Self {
        Self {
            seed,
            config,
            timeline: None,
            time: WorldTime::default(),
            scheduled: Weather::default(),
            global: Weather::default(),
            anchors: [None; VIEW_SLOTS],
            local: [Weather::default(); VIEW_SLOTS],
            sources: Sources::default(),
            signal_state: SignalState::default(),
            fired: Vec::new(),
        }
    }

    /// Runs one update in [`Phase::ORDER`] from the host's clock, and returns the phases it ran.
    /// Publishing is the host's (`rheo::rig`); here it is a marker. The signals that fired are
    /// in [`Core::signals`] until the next update.
    ///
    /// # Errors
    ///
    /// Propagates [`weather_at`]'s errors.
    pub fn update(&mut self, clock: &dyn WorldClock) -> Result<[Phase; 5], SimError> {
        for phase in Phase::ORDER {
            match phase {
                Phase::ReadTime => self.time = clock.world_time()?,
                Phase::EvaluateTimeline => self.scheduled = self.evaluate()?,
                Phase::ApplyLocal => self.apply_sources(),
                Phase::Publish => {}
                Phase::EmitSignals => self.fired = self.signal_state.update(&self.global),
            }
        }
        Ok(Phase::ORDER)
    }

    /// Jumps to `world` at once (a replay seek, a spot start, a cut; WI-025). Drops the cached
    /// timeline and recomputes, so every seek order gives the same values as a straight run.
    /// A seek emits no signal: the signal flags are set to match the new weather.
    ///
    /// # Errors
    ///
    /// Propagates [`weather_at`]'s errors.
    pub fn seek(&mut self, world: WorldMs) -> Result<(), SimError> {
        self.timeline = None;
        self.time = WorldTime::from_world_ms(world)?;
        self.scheduled = self.evaluate()?;
        self.apply_sources();
        self.signal_state = SignalState::at(&self.global);
        self.fired.clear();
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
        self.apply_sources();
        Ok(())
    }

    /// Sets what `source` pins (WI-010); [`Pins::NONE`] releases it. The weather changes at
    /// once; signals follow at the next update.
    pub fn set_pins(&mut self, source: Source, pins: Pins) {
        self.sources.set(source, pins);
        self.apply_sources();
    }

    /// The configuration.
    #[must_use]
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// The current world time.
    #[must_use]
    pub fn time(&self) -> WorldTime {
        self.time
    }

    /// The global state of the last update or seek.
    #[must_use]
    pub fn global(&self) -> &RheoState {
        &self.global.state
    }

    /// The global weather of the last update or seek: the schedule with events, a condition and
    /// an override applied.
    #[must_use]
    pub fn weather(&self) -> &Weather {
        &self.global
    }

    /// The scheduled weather of the last update or seek, before any other source.
    #[must_use]
    pub fn scheduled(&self) -> &Weather {
        &self.scheduled
    }

    /// The local state of view `slot`, or `None` when the slot has no anchor.
    #[must_use]
    pub fn local(&self, slot: usize) -> Option<&RheoState> {
        self.local_weather(slot).map(|w| &w.state)
    }

    /// The local weather of view `slot`, or `None` when the slot has no anchor.
    #[must_use]
    pub fn local_weather(&self, slot: usize) -> Option<&Weather> {
        self.anchors
            .get(slot)
            .copied()
            .flatten()
            .and_then(|_| self.local.get(slot))
    }

    /// The signals the last update fired, in their fixed order. Empty after a seek.
    #[must_use]
    pub fn signals(&self) -> &[Signal] {
        &self.fired
    }

    fn evaluate(&mut self) -> Result<Weather, SimError> {
        let day = self.time.day;
        let timeline = match self.timeline.take() {
            Some(tl) if tl.day() == day => tl,
            _ => DayTimeline::build_with(&self.config, self.seed, day)?,
        };
        let weather = timeline.evaluate(self.time.time_of_day);
        self.timeline = Some(timeline);
        weather
    }

    /// Applies the sources after the schedule in their fixed order. The global weather skips
    /// the local modifiers; each anchored view gets them. Modifiers by position (cover, wind
    /// zones, fog volumes) come with WT-012, WT-016 and WT-018; until then every view shares
    /// one set of local pins.
    fn apply_sources(&mut self) {
        self.global = self.sources.apply_from(Source::Event, &self.scheduled);
        let with_local = self.sources.apply_from(Source::Local, &self.scheduled);
        for (local, anchor) in self.local.iter_mut().zip(self.anchors.iter()) {
            if anchor.is_some() {
                *local = with_local;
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
        fn days_join(seed in proptest::prelude::any::<u64>(), day in -20_000_i64..20_000) {
            let end = state_at(seed, day, WorldMs(WorldMs::DAY.0 - 1));
            let start = state_at(seed, day + 1, WorldMs(0));
            let next_key = state_at(seed, day, WorldMs::DAY);
            proptest::prop_assert_eq!(&next_key, &start);
            // One millisecond before midnight, every fraction is within a hair of the next day.
            let (end, start) = (end.unwrap_or_default(), start.unwrap_or_default());
            // (Rain and snow: one part in 300, a step of the rain-to-snow shift.)
            for (a, b) in end.fractions().iter().zip(start.fractions().iter()) {
                proptest::prop_assert!((a.0 - b.0).abs() <= 300);
            }
        }
    }

    #[test]
    fn sources_apply_in_order_and_signals_fire_on_update_only() {
        use crate::core::signals::Signal;
        use crate::core::sources::{Pins, Source};
        use crate::units::Q16;
        let mut core = Core::new(8);
        let mut clock = GameClock::new(WorldMs(0), Rate::GAME);
        assert!(core.update(&clock).is_ok());
        let anchor = ViewAnchor::default();
        assert!(core.set_anchor(1, Some(anchor)).is_ok());
        // A developer override pins fog: every reader sees it, the schedule underneath stays.
        let fog = Pins {
            fog: Some(Q16(60_000)),
            rain: Some(Q16::ZERO),
            snow: Some(Q16::ZERO),
            thunder: Some(Q16::ZERO),
            ..Pins::NONE
        };
        let before = *core.scheduled();
        core.set_pins(
            Source::Override,
            Pins {
                fog: Some(Q16::ZERO),
                ..fog
            },
        );
        assert!(core.update(&clock).is_ok());
        core.set_pins(Source::Override, fog);
        assert_eq!(core.global().fog, Q16(60_000));
        assert_eq!(core.local(1).map(|s| s.fog), Some(Q16(60_000)));
        assert_eq!(*core.scheduled(), before);
        assert!(clock.advance(1).is_ok());
        assert!(core.update(&clock).is_ok());
        assert_eq!(core.signals(), [Signal::FogFormed]);
        assert!(core.update(&clock).is_ok());
        assert_eq!(core.signals(), []);
        // A local pin reaches the views, not the global weather.
        core.set_pins(
            Source::Local,
            Pins {
                dust: Some(Q16(7)),
                ..Pins::NONE
            },
        );
        assert_eq!(core.local(1).map(|s| s.dust), Some(Q16(7)));
        assert_eq!(core.global().dust, core.scheduled().state.dust);
        // A seek fires nothing.
        core.set_pins(Source::Override, Pins::NONE);
        assert!(core.seek(WorldMs(123_456_789)).is_ok());
        assert_eq!(core.signals(), []);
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
