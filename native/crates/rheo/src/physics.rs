//! `RheoPhysics`: the environment physics adapter over `PhysicsServer3D` and its extension API
//! (spec §8.2, TQ-11, RQ-75 to RQ-80).
//!
//! The node reads registered bodies through `PhysicsServer3D` only (no `Area3D`, no other
//! GDExtension, no game code), quantises them in [`quantise`] (the only float boundary), runs
//! `rheo_sim::rules` in their fixed order, then the custom rules, and applies one impulse per
//! body. The plugin never assumes a player, `the host world` or `the host time director`: a game hands in ids and
//! may drive the step itself.

pub mod apply;
pub mod bodies;
pub mod custom_rules;
pub mod data_load;
pub mod disturbers;
pub mod env_events;
pub mod quantise;
pub mod queries;
pub mod state_io;
pub mod step;

use godot::builtin::{GString, PackedInt64Array, Rid, Vector3i};
use godot::classes::{Engine, INode};
use godot::meta::ToGodot;
use godot::obj::{Singleton, WithBaseField};
use godot::prelude::{Base, Gd, GodotClass, Node, godot_api, godot_error, godot_warn};
use rheo_sim::rules::body::QuantBody;
use rheo_sim::rules::impulse::BodyImpulse;
use rheo_sim::rules::registry::Registry;
use rheo_sim::rules::step::World;
use rheo_sim::rules::test_box::TestBoxConfig;
use rheo_sim::units::{Dir8, GMmPerTick, Mm, MmPerTick, Tick};

use custom_rules::CustomRules;
use env_events::RheoEnvEvents;

/// Environment physics on any Godot physics server: water volumes, force cones, spills, valves
/// and fire as integer rules, plus a game's own rules (spec §8).
///
/// ```gdscript
/// var physics := RheoPhysics.new()
/// add_child(physics)
/// physics.register_body(box.get_rid(), 1, owner_id, PackedInt64Array([0, 0, 0, 250, 65_449_847]))
/// physics.register_rule(&"updraft", MyRule.new())
/// physics.stepped.connect(func(events: RheoEnvEvents): print(events.count()))
/// ```
///
/// By default it steps once per physics tick. A game that drives time itself calls
/// `set_auto_step(false)` and `step(tick)` before its physics server steps.
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct RheoPhysics {
    #[init(val = true)]
    auto_step: bool,
    #[init(val = Registry::new(rheo_sim::rules::caps::Caps::default().bodies))]
    bodies: Registry<Rid>,
    world: World,
    custom: CustomRules,
    last_states: Vec<QuantBody>,
    last_impulses: Vec<BodyImpulse>,
    last_events: Option<Gd<RheoEnvEvents>>,
    applied_last_step: usize,
    in_step: bool,
    last_error: GString,
    base: Base<Node>,
}

#[godot_api]
impl INode for RheoPhysics {
    fn physics_process(&mut self, _delta: f64) {
        if self.auto_step && !Engine::singleton().is_editor_hint() {
            let tick = Tick(self.world.env.last_tick.0.saturating_add(1));
            self.step_and_emit(tick);
        }
    }
}

#[godot_api]
impl RheoPhysics {
    /// Integers per body in the states a custom rule receives: body id, owner id, position xyz
    /// (mm), velocity xyz (mm per tick), angular velocity xyz (1/65536 turn per tick), mass (g),
    /// the basis row by row (9 × Q16), proxy point count.
    #[constant]
    const STATE_INTS: i64 = 22;
    /// Integers per body in the proxies a custom rule receives: 8 points of 5.
    #[constant]
    const PROXY_INTS: i64 = 40;
    /// Integers per proxy point: offset xyz (mm, body space), radius (mm), volume (mm³).
    #[constant]
    const POINT_INTS: i64 = 5;
    /// Integers per impulse a custom rule returns: body id, linear xyz (g·mm per tick), angular
    /// xyz (g·mm²·turn16 per tick).
    #[constant]
    const IMPULSE_INTS: i64 = 7;

    /// Emitted after every step with its events.
    #[signal]
    fn stepped(events: Gd<RheoEnvEvents>);

    /// Runs one step for `tick` now and returns its events; also emits `stepped`. Each call
    /// applies at most one linear and one angular impulse per body, also while the physics space
    /// is held. Events carry the tick as a 32-bit integer, so count ticks from the start of a
    /// session or run (at 120 Hz that lasts about 207 days). A call from inside a step (from a
    /// custom rule) is refused and returns an empty batch.
    #[func]
    fn step(&mut self, tick: i64) -> Gd<RheoEnvEvents> {
        self.step_and_emit(Tick(tick))
    }

    /// Whether the node steps itself once per physics tick (default true).
    #[func]
    fn set_auto_step(&mut self, on: bool) {
        self.auto_step = on;
    }

    /// See `set_auto_step`.
    #[func]
    fn is_auto_step(&self) -> bool {
        self.auto_step
    }

    /// Switches the stand-in rule `test_box` on (RQ-75): every body whose origin is inside
    /// `min_mm` (inclusive) to `max_mm` (exclusive) gets `impulse` (g·mm per tick) each step and
    /// emits `KIND_TEST_BOX` on entry and exit.
    #[func]
    fn set_test_box(&mut self, min_mm: Vector3i, max_mm: Vector3i, impulse: Vector3i) {
        let mm = |v: Vector3i| [Mm(v.x.into()), Mm(v.y.into()), Mm(v.z.into())];
        self.world.test_box.configure(Some(TestBoxConfig {
            min: mm(min_mm),
            max: mm(max_mm),
            impulse: [
                GMmPerTick(impulse.x.into()),
                GMmPerTick(impulse.y.into()),
                GMmPerTick(impulse.z.into()),
            ],
        }));
    }

    /// Sets the caps (spec §8.1): registered bodies, events per step, custom rules; each at least
    /// 1. Over the body cap the highest ids are dropped and counted (`dropped_bodies()`); over
    /// the event cap a step keeps its first events (`dropped_events()`). Custom rules already
    /// registered stay. Returns false for a value below 1.
    #[func]
    fn set_caps(&mut self, bodies: i64, events_per_step: i64, custom_rules: i64) -> bool {
        let size = |v: i64| usize::try_from(v).ok().filter(|v| *v >= 1);
        let (Some(bodies), Some(events), Some(rules)) =
            (size(bodies), size(events_per_step), size(custom_rules))
        else {
            return false;
        };
        self.world.caps.bodies = bodies;
        self.world.caps.events = events;
        self.world.caps.custom_rules = rules;
        self.bodies.set_cap(bodies);
        true
    }

    /// Switches `test_box` off.
    #[func]
    fn clear_test_box(&mut self) {
        self.world.test_box.configure(None);
    }

    /// Sets the wind the rules see: `dir8` 0..7 clockwise from north (−Z), −1 calm; speed in mm
    /// per tick. Returns false for a direction out of range.
    #[func]
    fn set_wind(&mut self, dir8: i64, mm_per_tick: i64) -> bool {
        let dir = match dir8 {
            -1 => None,
            d => match u8::try_from(d).ok().and_then(|d| Dir8::try_from(d).ok()) {
                Some(d) => Some(d),
                None => return false,
            },
        };
        let Ok(speed) = i32::try_from(mm_per_tick) else {
            return false;
        };
        self.world.env.wind_dir = dir;
        self.world.env.wind_speed = MmPerTick(speed);
        true
    }

    /// The tick of the last step.
    #[func]
    fn last_tick(&self) -> i64 {
        self.world.env.last_tick.0
    }

    /// The quantised states of the last step, `STATE_INTS` per body, by body id: what every rule
    /// saw.
    #[func]
    fn get_quantised_states(&self) -> PackedInt64Array {
        let mut out = Vec::new();
        for body in &self.last_states {
            body.write_state(&mut out);
        }
        PackedInt64Array::from(out.as_slice())
    }

    /// The summed impulses of the last step, `IMPULSE_INTS` per body that got one, by body id.
    #[func]
    fn get_last_impulses(&self) -> PackedInt64Array {
        let mut out = Vec::new();
        for (body, i) in self.last_states.iter().zip(&self.last_impulses) {
            if i.has_linear() || i.has_angular() {
                out.push(i64::from(body.id.0));
                out.extend(i.linear.iter().map(|c| c.0));
                out.extend(i.angular.iter().map(|c| c.0));
            }
        }
        PackedInt64Array::from(out.as_slice())
    }

    /// How many bodies got an impulse in the last step.
    #[func]
    fn applied_last_step(&self) -> i64 {
        i64::try_from(self.applied_last_step).unwrap_or(i64::MAX)
    }

    /// The last step's events (an empty batch before the first step).
    #[func]
    fn last_events(&self) -> Gd<RheoEnvEvents> {
        self.last_events
            .clone()
            .unwrap_or_else(|| RheoEnvEvents::make(self.world.env.last_tick, Vec::new(), false))
    }

    /// Events the event cap cut since the node was made.
    #[func]
    fn dropped_events(&self) -> i64 {
        i64::try_from(self.world.counters.dropped_events).unwrap_or(i64::MAX)
    }

    /// The last error, or an empty string.
    #[func]
    fn last_error(&self) -> GString {
        self.last_error.clone()
    }
}

impl RheoPhysics {
    /// Runs a step and emits `stepped`, letting handlers call back into this node. Refuses a
    /// step started from inside a step.
    fn step_and_emit(&mut self, tick: Tick) -> Gd<RheoEnvEvents> {
        if self.in_step {
            self.fail("step: called from inside a step (a custom rule); refused");
            return RheoEnvEvents::make(tick, Vec::new(), false);
        }
        self.last_error = GString::new();
        self.in_step = true;
        let batch = self.run_step(tick);
        self.in_step = false;
        self.base_mut()
            .emit_signal("stepped", &[batch.to_variant()]);
        batch
    }

    /// Records and logs an error.
    fn fail(&mut self, message: &str) {
        godot_error!("RheoPhysics: {message}");
        self.last_error = GString::from(message);
    }

    /// Records a refusal that is not an error (data for a rule not built yet), and warns.
    fn refuse(&mut self, message: &str) {
        godot_warn!("RheoPhysics: {message}");
        self.last_error = GString::from(message);
    }
}

// The GDScript constants above repeat `rheo_sim`'s layouts; these keep them in step.
const _: () = {
    assert!(RheoPhysics::STATE_INTS == 22 && rheo_sim::rules::body::STATE_INTS == 22);
    assert!(RheoPhysics::PROXY_INTS == 40 && rheo_sim::rules::body::PROXY_INTS == 40);
    assert!(RheoPhysics::POINT_INTS == 5 && rheo_sim::rules::body::POINT_INTS == 5);
    assert!(RheoPhysics::IMPULSE_INTS == 7 && rheo_sim::rules::impulse::IMPULSE_INTS == 7);
};
