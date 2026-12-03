//! Weather signals with thresholds and hysteresis (WI-017), and rain strength classes (WI-018).
//!
//! A signal fires when a value crosses its "on" threshold and its counterpart when it falls
//! below the lower "off" threshold, so a value hovering at a threshold does not flicker. Signals
//! are named in the past tense and emitted in a fixed order. A seek sets the flags without
//! emitting anything. `lightning_struck` is not here: strikes are scheduled by the caller
//! (WT-017, WT-024).

use crate::core::timeline::Weather;
use crate::units::Q16;

/// A weather signal. The order here is the order they are emitted in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Signal {
    /// Rain rose above 8 %.
    RainStarted,
    /// Rain fell below 3 %.
    RainStopped,
    /// Snow rose above 8 %.
    SnowStarted,
    /// Snow fell below 3 %.
    SnowStopped,
    /// Thunder rose above 30 %.
    StormStarted,
    /// Thunder fell below 15 %.
    StormEnded,
    /// Fog rose above 50 %.
    FogFormed,
    /// Fog fell below 35 %.
    FogCleared,
}

impl Signal {
    /// The stable id, as a host names its signal.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::RainStarted => "rain_started",
            Self::RainStopped => "rain_stopped",
            Self::SnowStarted => "snow_started",
            Self::SnowStopped => "snow_stopped",
            Self::StormStarted => "storm_started",
            Self::StormEnded => "storm_ended",
            Self::FogFormed => "fog_formed",
            Self::FogCleared => "fog_cleared",
        }
    }
}

/// One watched value: its thresholds and its two signals.
struct Watch {
    on: Q16,
    off: Q16,
    started: Signal,
    stopped: Signal,
}

const WATCHES: [Watch; 4] = [
    Watch {
        on: Q16(5_243),
        off: Q16(1_966),
        started: Signal::RainStarted,
        stopped: Signal::RainStopped,
    },
    Watch {
        on: Q16(5_243),
        off: Q16(1_966),
        started: Signal::SnowStarted,
        stopped: Signal::SnowStopped,
    },
    Watch {
        on: Q16(19_661),
        off: Q16(9_830),
        started: Signal::StormStarted,
        stopped: Signal::StormEnded,
    },
    Watch {
        on: Q16(32_768),
        off: Q16(22_938),
        started: Signal::FogFormed,
        stopped: Signal::FogCleared,
    },
];

/// The flags behind the signals: whether it rains, snows, storms, is foggy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SignalState {
    active: [bool; 4],
}

impl SignalState {
    fn values(weather: &Weather) -> [Q16; 4] {
        let s = &weather.state;
        [s.rain, s.snow, s.thunder, s.fog]
    }

    /// The flags for `weather` with no history: a value counts as on above its "on" threshold.
    /// Used after a seek, which emits nothing.
    #[must_use]
    pub fn at(weather: &Weather) -> Self {
        let mut active = [false; 4];
        for ((flag, watch), value) in active
            .iter_mut()
            .zip(WATCHES.iter())
            .zip(Self::values(weather))
        {
            *flag = value >= watch.on;
        }
        Self { active }
    }

    /// Moves the flags to `weather` and returns the signals that fire, in [`Signal`] order.
    pub fn update(&mut self, weather: &Weather) -> Vec<Signal> {
        let mut fired = Vec::new();
        for ((flag, watch), value) in self
            .active
            .iter_mut()
            .zip(WATCHES.iter())
            .zip(Self::values(weather))
        {
            if !*flag && value >= watch.on {
                *flag = true;
                fired.push(watch.started);
            } else if *flag && value < watch.off {
                *flag = false;
                fired.push(watch.stopped);
            }
        }
        fired
    }

    /// Whether it rains.
    #[must_use]
    pub fn raining(&self) -> bool {
        self.active.first().copied().unwrap_or(false)
    }
}

/// How hard it rains, in the classes weather services use (WI-018).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RainClass {
    /// Below 3 %: no rain to speak of.
    None,
    /// Below 20 %.
    Drizzle,
    /// Below 40 %.
    Light,
    /// Below 65 %.
    Moderate,
    /// Below 88 %.
    Heavy,
    /// 88 % and above.
    Storm,
}

impl RainClass {
    /// Every class from the weakest up.
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Drizzle,
        Self::Light,
        Self::Moderate,
        Self::Heavy,
        Self::Storm,
    ];

    /// The class of a rain intensity.
    #[must_use]
    pub fn of(rain: Q16) -> Self {
        match rain.0 {
            i32::MIN..1_966 => Self::None,
            1_966..13_107 => Self::Drizzle,
            13_107..26_214 => Self::Light,
            26_214..42_598 => Self::Moderate,
            42_598..57_672 => Self::Heavy,
            _ => Self::Storm,
        }
    }

    /// The stable id.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Drizzle => "drizzle",
            Self::Light => "light",
            Self::Moderate => "moderate",
            Self::Heavy => "heavy",
            Self::Storm => "storm",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{RainClass, Signal, SignalState};
    use crate::core::timeline::{DayTimeline, Weather};
    use crate::units::{Q16, WorldMs};

    fn with_rain(base: &Weather, rain: i32) -> Weather {
        let mut w = *base;
        w.state.rain = Q16(rain);
        w.state.snow = Q16(0);
        w.state.thunder = Q16(0);
        w.state.fog = Q16(0);
        w
    }

    #[test]
    fn hysteresis_keeps_a_hovering_value_quiet() {
        let base = DayTimeline::build(1, 1).and_then(|t| t.evaluate(WorldMs(0)));
        assert!(base.is_ok());
        let Ok(base) = base else { return };
        let mut state = SignalState::at(&with_rain(&base, 0));
        assert_eq!(state.update(&with_rain(&base, 4_000)), []);
        assert_eq!(
            state.update(&with_rain(&base, 6_000)),
            vec![Signal::RainStarted]
        );
        assert!(state.raining());
        // Hovering between the thresholds fires nothing.
        assert_eq!(state.update(&with_rain(&base, 3_000)), []);
        assert_eq!(state.update(&with_rain(&base, 6_000)), []);
        assert_eq!(
            state.update(&with_rain(&base, 1_000)),
            vec![Signal::RainStopped]
        );
        // A seek sets the flags silently.
        let state = SignalState::at(&with_rain(&base, 60_000));
        assert!(state.raining());
    }

    #[test]
    fn signals_fire_in_a_fixed_order() {
        let base = DayTimeline::build(1, 1).and_then(|t| t.evaluate(WorldMs(0)));
        let Ok(base) = base else { return };
        let mut state = SignalState::at(&with_rain(&base, 0));
        let mut storm = with_rain(&base, 60_000);
        storm.state.thunder = Q16(50_000);
        storm.state.fog = Q16(40_000);
        assert_eq!(
            state.update(&storm),
            vec![Signal::RainStarted, Signal::StormStarted, Signal::FogFormed]
        );
        assert_eq!(Signal::FogFormed.id(), "fog_formed");
    }

    #[test]
    fn rain_classes() {
        assert_eq!(RainClass::of(Q16(0)), RainClass::None);
        assert_eq!(RainClass::of(Q16(5_000)), RainClass::Drizzle);
        assert_eq!(RainClass::of(Q16(20_000)), RainClass::Light);
        assert_eq!(RainClass::of(Q16(39_321)), RainClass::Moderate);
        assert_eq!(RainClass::of(Q16(50_000)), RainClass::Heavy);
        assert_eq!(RainClass::of(Q16::ONE), RainClass::Storm);
        assert!(RainClass::ALL.windows(2).all(|w| w.first() < w.last()));
    }
}
