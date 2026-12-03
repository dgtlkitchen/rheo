//! One fixed order of weather sources (WI-010).
//!
//! The weather a module reads is built in this order: the world schedule, then local modifiers,
//! then events, then a spot or challenge condition, then a developer override. Each source after
//! the schedule may pin single values and leave the rest alone; a later source wins.
//!
//! The schedule is `core::timeline`. The other sources are filled by their tasks: local
//! modifiers by cover, wind zones and fog volumes (WT-012, WT-016, WT-018), events by lightning
//! and the like (WT-017), conditions by spots and the daily challenge (WT-022, WT-080), the
//! override by the debug panel (WT-008).

use crate::core::state::Wind;
use crate::core::timeline::Weather;
use crate::units::{CentiC, Q16};

/// A source of weather values after the world schedule, in the order they apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// Authored local modifiers by position.
    Local,
    /// Events.
    Event,
    /// A spot's or a challenge's condition.
    Condition,
    /// A developer override: the last word.
    Override,
}

impl Source {
    /// Every source in the order they apply; the world schedule comes before all of them.
    pub const ORDER: [Self; 4] = [Self::Local, Self::Event, Self::Condition, Self::Override];

    const fn index(self) -> usize {
        match self {
            Self::Local => 0,
            Self::Event => 1,
            Self::Condition => 2,
            Self::Override => 3,
        }
    }
}

/// The values one source pins. `None` leaves a value to the sources before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pins {
    /// Cloud cover.
    pub cloud: Option<Q16>,
    /// Fog density.
    pub fog: Option<Q16>,
    /// Rain intensity.
    pub rain: Option<Q16>,
    /// Snow intensity.
    pub snow: Option<Q16>,
    /// Dust in the air.
    pub dust: Option<Q16>,
    /// Thunder activity.
    pub thunder: Option<Q16>,
    /// The wind.
    pub wind: Option<Wind>,
    /// Surface wetness.
    pub wetness: Option<Q16>,
    /// Puddle level.
    pub puddles: Option<Q16>,
    /// Snow cover.
    pub snow_cover: Option<Q16>,
    /// The air temperature.
    pub temperature: Option<CentiC>,
}

impl Pins {
    /// Pins nothing.
    pub const NONE: Self = Self {
        cloud: None,
        fog: None,
        rain: None,
        snow: None,
        dust: None,
        thunder: None,
        wind: None,
        wetness: None,
        puddles: None,
        snow_cover: None,
        temperature: None,
    };

    /// Pins every value to those of `weather`: a full condition, as a spot authors it.
    #[must_use]
    pub fn all_of(weather: &Weather) -> Self {
        Self {
            cloud: Some(weather.state.cloud),
            fog: Some(weather.state.fog),
            rain: Some(weather.state.rain),
            snow: Some(weather.state.snow),
            dust: Some(weather.state.dust),
            thunder: Some(weather.state.thunder),
            wind: Some(weather.state.wind),
            wetness: Some(weather.surface.wetness),
            puddles: Some(weather.surface.puddles),
            snow_cover: Some(weather.surface.snow_cover),
            temperature: Some(weather.temperature),
        }
    }

    /// `weather` with this source's pinned values; fractions are clamped to `0..=1`.
    #[must_use]
    pub fn apply(&self, weather: &Weather) -> Weather {
        let pin = |pinned: Option<Q16>, value: Q16| pinned.map_or(value, Q16::clamp_unit);
        let mut out = *weather;
        out.state.cloud = pin(self.cloud, out.state.cloud);
        out.state.fog = pin(self.fog, out.state.fog);
        out.state.rain = pin(self.rain, out.state.rain);
        out.state.snow = pin(self.snow, out.state.snow);
        out.state.dust = pin(self.dust, out.state.dust);
        out.state.thunder = pin(self.thunder, out.state.thunder);
        out.state.wind = self.wind.unwrap_or(out.state.wind);
        out.surface.wetness = pin(self.wetness, out.surface.wetness);
        out.surface.puddles = pin(self.puddles, out.surface.puddles);
        out.surface.snow_cover = pin(self.snow_cover, out.surface.snow_cover);
        out.temperature = self.temperature.unwrap_or(out.temperature);
        out
    }
}

/// The pins of every source, applied in [`Source::ORDER`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sources {
    pins: [Pins; 4],
}

impl Sources {
    /// Sets what `source` pins.
    pub fn set(&mut self, source: Source, pins: Pins) {
        if let Some(slot) = self.pins.get_mut(source.index()) {
            *slot = pins;
        }
    }

    /// What `source` pins.
    #[must_use]
    pub fn get(&self, source: Source) -> Pins {
        self.pins.get(source.index()).copied().unwrap_or(Pins::NONE)
    }

    /// The scheduled `weather` after the sources from `first` on, in order.
    #[must_use]
    pub fn apply_from(&self, first: Source, weather: &Weather) -> Weather {
        let mut out = *weather;
        for source in Source::ORDER.iter().filter(|s| **s >= first) {
            out = self.get(*source).apply(&out);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{Pins, Source, Sources};
    use crate::core::timeline::DayTimeline;
    use crate::units::{Q16, WorldMs};

    #[test]
    fn a_later_source_wins_and_unpinned_values_stay() {
        let weather = DayTimeline::build(3, 4).and_then(|t| t.evaluate(WorldMs(1_000)));
        assert!(weather.is_ok());
        let Ok(weather) = weather else { return };
        let mut sources = Sources::default();
        assert_eq!(sources.apply_from(Source::Local, &weather), weather);
        sources.set(
            Source::Condition,
            Pins {
                rain: Some(Q16(50_000)),
                fog: Some(Q16(1_000)),
                ..Pins::NONE
            },
        );
        sources.set(
            Source::Override,
            Pins {
                rain: Some(Q16(99_999)),
                ..Pins::NONE
            },
        );
        let out = sources.apply_from(Source::Local, &weather);
        assert_eq!(out.state.rain, Q16::ONE);
        assert_eq!(out.state.fog, Q16(1_000));
        assert_eq!(out.state.cloud, weather.state.cloud);
        // Without the override, the condition's value shows.
        sources.set(Source::Override, Pins::NONE);
        let out = sources.apply_from(Source::Local, &weather);
        assert_eq!(out.state.rain, Q16(50_000));
        // A full condition replaces everything a module reads.
        let pinned = Pins::all_of(&weather);
        assert_eq!(pinned.apply(&weather), weather);
    }
}
