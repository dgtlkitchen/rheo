//! `RheoEnvEvents`: one step's environment events, 8 integers per event (spec §8.2, RQ-78).

use godot::builtin::{GString, PackedInt32Array, StringName};
use godot::prelude::{Gd, GodotClass, godot_api};
use rheo_sim::rules::events::{EVENT_INTS, EnvEvent, EventKind, GAME_KIND_FIRST, SCHEMA_VERSION};
use rheo_sim::units::{BodyId, OwnerId, Tick};

/// One step's environment events, in the order the rules ran: the plugin's rules in their fixed
/// order, then the custom rules in the order they were registered.
///
/// Each event is 8 integers: tick, kind, event id, body id, owner id, size class, two parameters.
/// Kind codes below 65536 are the plugin's (`KIND_*`); codes from 65536 are the game's.
///
/// A custom rule's `step` receives the batch while the step runs; it may read the events so far
/// (their ids are 0 until the step finishes) and add its own with [`push`](Self::push).
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoEnvEvents {
    events: Vec<EnvEvent>,
    tick: i64,
    open: bool,
}

#[godot_api]
impl RheoEnvEvents {
    /// The event schema version.
    #[constant]
    const SCHEMA_VERSION: i64 = 1;
    /// Integers per event.
    #[constant]
    const EVENT_INTS: i64 = 8;
    /// The first kind code that belongs to games.
    #[constant]
    const GAME_KIND_FIRST: i64 = 65_536;
    /// A body crossed a water surface.
    #[constant]
    const KIND_SURFACE_CROSSED: i64 = 1;
    /// Something caught fire.
    #[constant]
    const KIND_IGNITED: i64 = 2;
    /// Water put a fire out.
    #[constant]
    const KIND_EXTINGUISHED: i64 = 3;
    /// A valve changed.
    #[constant]
    const KIND_VALVE_CHANGED: i64 = 4;
    /// A spill started.
    #[constant]
    const KIND_SPILL_STARTED: i64 = 5;
    /// A body's burn exposure.
    #[constant]
    const KIND_BURN_EXPOSURE: i64 = 6;
    /// The stand-in rule `test_box`: parameter 0 is 1 on entry, 0 on exit.
    #[constant]
    const KIND_TEST_BOX: i64 = 7;

    /// The step's tick.
    #[func]
    fn tick(&self) -> i64 {
        self.tick
    }

    /// The schema version of every batch this plugin writes.
    #[func]
    fn version() -> i64 {
        i64::from(SCHEMA_VERSION)
    }

    /// The number of events.
    #[func]
    fn count(&self) -> i64 {
        i64::try_from(self.events.len()).unwrap_or(i64::MAX)
    }

    /// Every event, 8 integers each.
    #[func]
    fn ints(&self) -> PackedInt32Array {
        self.events.iter().flat_map(EnvEvent::to_ints).collect()
    }

    /// The event at `index` as 8 integers; empty when there is none.
    #[func]
    fn event(&self, index: i64) -> PackedInt32Array {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.events.get(i))
            .map_or_else(PackedInt32Array::new, |e| {
                PackedInt32Array::from(&e.to_ints())
            })
    }

    /// Adds a game event while a custom rule runs. `kind` must be 65536 or more; `body_id` and
    /// `owner_id` 0 or more (0 when the event concerns no body). Returns whether it was added.
    #[func]
    fn push(
        &mut self,
        kind: i64,
        body_id: i64,
        owner_id: i64,
        size_class: i64,
        p0: i64,
        p1: i64,
    ) -> bool {
        let fits = |v: i64| i32::try_from(v).ok();
        let (Some(kind), Some(size_class), Some(p0), Some(p1)) =
            (fits(kind), fits(size_class), fits(p0), fits(p1))
        else {
            return false;
        };
        let ids = (
            fits(body_id).and_then(|v| u32::try_from(v).ok()),
            fits(owner_id).and_then(|v| u32::try_from(v).ok()),
        );
        let (Some(body), Some(owner)) = ids else {
            return false;
        };
        if !self.open || kind < GAME_KIND_FIRST {
            return false;
        }
        self.events.push(EnvEvent {
            tick: Tick(self.tick),
            kind,
            event_id: 0,
            body: BodyId(body),
            owner: OwnerId(owner),
            size_class,
            params: [p0, p1],
        });
        true
    }

    /// The code of the plugin kind `id` (for example `&"surface_crossed"`), or 0.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn kind_code(id: StringName) -> i64 {
        EventKind::from_id(&id.to_string()).map_or(0, |k| i64::from(k.code()))
    }

    /// The id of the plugin kind `code`, or an empty string for a game code or an unknown one.
    #[func]
    fn kind_id(code: i64) -> GString {
        i32::try_from(code)
            .ok()
            .and_then(EventKind::from_code)
            .map_or_else(GString::new, |k| GString::from(k.id()))
    }
}

impl RheoEnvEvents {
    /// A batch for `tick` holding `events`; `open` lets custom rules push.
    pub(crate) fn make(tick: Tick, events: Vec<EnvEvent>, open: bool) -> Gd<Self> {
        Gd::from_object(Self {
            events,
            tick: tick.0,
            open,
        })
    }

    /// The number of events so far.
    pub(crate) fn len(&self) -> usize {
        self.events.len()
    }

    /// Drops the events after the first `len` (a failed custom rule's).
    pub(crate) fn truncate(&mut self, len: usize) {
        self.events.truncate(len);
    }

    /// Closes the batch and hands back its events.
    pub(crate) fn take(&mut self) -> Vec<EnvEvent> {
        self.open = false;
        std::mem::take(&mut self.events)
    }
}

// The GDScript constants above repeat `rheo_sim`'s table; these keep them in step.
const _: () = {
    assert!(EVENT_INTS == 8 && RheoEnvEvents::EVENT_INTS == 8);
    assert!(RheoEnvEvents::SCHEMA_VERSION == 1 && SCHEMA_VERSION == 1);
    assert!(RheoEnvEvents::GAME_KIND_FIRST == 65_536 && GAME_KIND_FIRST == 65_536);
    assert!(RheoEnvEvents::KIND_SURFACE_CROSSED == 1 && EventKind::SurfaceCrossed.code() == 1);
    assert!(RheoEnvEvents::KIND_IGNITED == 2 && EventKind::Ignited.code() == 2);
    assert!(RheoEnvEvents::KIND_EXTINGUISHED == 3 && EventKind::Extinguished.code() == 3);
    assert!(RheoEnvEvents::KIND_VALVE_CHANGED == 4 && EventKind::ValveChanged.code() == 4);
    assert!(RheoEnvEvents::KIND_SPILL_STARTED == 5 && EventKind::SpillStarted.code() == 5);
    assert!(RheoEnvEvents::KIND_BURN_EXPOSURE == 6 && EventKind::BurnExposure.code() == 6);
    assert!(RheoEnvEvents::KIND_TEST_BOX == 7 && EventKind::TestBox.code() == 7);
};
