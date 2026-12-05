//! `EnvEvent` (8 × i32) and the versioned kind table (spec §8.2, §2.4, RQ-78).
//!
//! The ids and codes are listed in `frozen_names.toml` under `[provisional.event_kinds]`. A code
//! is never reused; a new kind takes the next free code and raises [`SCHEMA_VERSION`].

use crate::units::{BodyId, OwnerId, Tick};

/// The event schema version. A newer plugin reads every older version (spec §2.4).
pub const SCHEMA_VERSION: i32 = 1;

/// Integers per event: tick, kind, event id, body id, owner id, size class, two parameters.
pub const EVENT_INTS: usize = 8;

/// The first kind code that belongs to games; codes below it are the plugin's.
pub const GAME_KIND_FIRST: i32 = 65_536;

/// The plugin's event kinds, v1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventKind {
    /// A body crossed a water surface (WT-085).
    SurfaceCrossed,
    /// A node, cell or body caught fire (WT-088).
    Ignited,
    /// Water put a fire out (WT-088).
    Extinguished,
    /// A valve changed (WT-087).
    ValveChanged,
    /// A spill started (WT-087).
    SpillStarted,
    /// A body's burn exposure this step (WT-088).
    BurnExposure,
    /// The stand-in rule `test_box` (RQ-75): a body entered (parameter 0 is 1) or left (0).
    TestBox,
}

impl EventKind {
    /// Every kind, by code.
    pub const ALL: [Self; 7] = [
        Self::SurfaceCrossed,
        Self::Ignited,
        Self::Extinguished,
        Self::ValveChanged,
        Self::SpillStarted,
        Self::BurnExposure,
        Self::TestBox,
    ];

    /// The frozen integer code.
    #[must_use]
    pub const fn code(self) -> i32 {
        match self {
            Self::SurfaceCrossed => 1,
            Self::Ignited => 2,
            Self::Extinguished => 3,
            Self::ValveChanged => 4,
            Self::SpillStarted => 5,
            Self::BurnExposure => 6,
            Self::TestBox => 7,
        }
    }

    /// The frozen `snake_case` id.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::SurfaceCrossed => "surface_crossed",
            Self::Ignited => "ignited",
            Self::Extinguished => "extinguished",
            Self::ValveChanged => "valve_changed",
            Self::SpillStarted => "spill_started",
            Self::BurnExposure => "burn_exposure",
            Self::TestBox => "test_box",
        }
    }

    /// The kind with `code`, if the plugin has one.
    #[must_use]
    pub fn from_code(code: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code() == code)
    }

    /// The kind with `id`, if the plugin has one.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }
}

/// One environment event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnvEvent {
    /// The step's tick; set by `World::begin` and `World::finish`.
    pub tick: Tick,
    /// A plugin code ([`EventKind::code`]) or a game code from [`GAME_KIND_FIRST`].
    pub kind: i32,
    /// The running event id, 0..=`i32::MAX`, wrapping to 0; set by `World::finish`.
    pub event_id: i32,
    /// The body it concerns, or 0.
    pub body: BodyId,
    /// That body's owner, or 0.
    pub owner: OwnerId,
    /// A size class the presentation maps to its cues.
    pub size_class: i32,
    /// Two parameters whose meaning the kind defines.
    pub params: [i32; 2],
}

impl EnvEvent {
    /// The [`EVENT_INTS`] integers. A tick past `i32::MAX` (about 207 days at 120 Hz) saturates;
    /// ids past `i32::MAX` saturate (the adapter registers none).
    #[must_use]
    pub fn to_ints(&self) -> [i32; EVENT_INTS] {
        let [p0, p1] = self.params;
        [
            i32::try_from(self.tick.0).unwrap_or(if self.tick.0 < 0 { i32::MIN } else { i32::MAX }),
            self.kind,
            self.event_id,
            i32::try_from(self.body.0).unwrap_or(i32::MAX),
            i32::try_from(self.owner.0).unwrap_or(i32::MAX),
            self.size_class,
            p0,
            p1,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::{EnvEvent, EventKind, GAME_KIND_FIRST};
    use crate::units::{BodyId, OwnerId, Tick};

    #[test]
    fn codes_are_unique_and_round_trip() {
        for (i, kind) in EventKind::ALL.into_iter().enumerate() {
            assert_eq!(usize::try_from(kind.code()).ok(), Some(i + 1));
            assert_eq!(EventKind::from_code(kind.code()), Some(kind));
            assert_eq!(EventKind::from_id(kind.id()), Some(kind));
            assert!(kind.code() < GAME_KIND_FIRST);
        }
        assert_eq!(EventKind::from_code(0), None);
    }

    #[test]
    fn packs_in_spec_order() {
        let event = EnvEvent {
            tick: Tick(9),
            kind: 7,
            event_id: 3,
            body: BodyId(4),
            owner: OwnerId(5),
            size_class: 6,
            params: [1, -2],
        };
        assert_eq!(event.to_ints(), [9, 7, 3, 4, 5, 6, 1, -2]);
        let late = EnvEvent {
            tick: Tick(i64::MAX),
            ..event
        };
        assert_eq!(late.to_ints().first(), Some(&i32::MAX));
    }
}
