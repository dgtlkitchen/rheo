//! Golden vectors for one step of `rheo_sim::rules` (WT-084): the fixed order, impulses, events
//! with their ids, the event cap, and a state round trip that gives the same next step.

use rheo_sim::rules::RuleId;
use rheo_sim::rules::body::{Proxy, QuantBody};
use rheo_sim::rules::events::EventKind;
use rheo_sim::rules::impulse::BodyImpulse;
use rheo_sim::rules::step::World;
use rheo_sim::rules::test_box::TestBoxConfig;
use rheo_sim::units::{AngImpulse, BodyId, GMmPerTick, Mm, OwnerId, Tick};

fn body(id: u32, x: i64) -> QuantBody {
    QuantBody {
        id: BodyId(id),
        owner: OwnerId(100 + id),
        position: [Mm(x), Mm(0), Mm(0)],
        proxy: Proxy::default(),
        ..QuantBody::default()
    }
}

fn world() -> World {
    let mut w = World::default();
    w.test_box.configure(Some(TestBoxConfig {
        min: [Mm(0), Mm(-500), Mm(-500)],
        max: [Mm(1_000), Mm(500), Mm(500)],
        impulse: [GMmPerTick(0), GMmPerTick(24_000), GMmPerTick(-7)],
    }));
    w
}

fn up() -> BodyImpulse {
    BodyImpulse {
        linear: [GMmPerTick(0), GMmPerTick(24_000), GMmPerTick(-7)],
        angular: [AngImpulse(0); 3],
    }
}

#[test]
fn the_order_is_fixed() {
    assert_eq!(
        RuleId::ORDER.map(RuleId::id),
        [
            "test_box",
            "valve",
            "water_volume",
            "force_cone",
            "spill",
            "fire"
        ]
    );
    assert_eq!(RuleId::ORDER.map(RuleId::section), [2, 3, 4, 5, 6, 7]);
}

#[test]
fn bodies_inside_get_the_impulse_and_events_follow_body_order() {
    let mut w = world();
    let bodies = [body(1, 1_500), body(4, 10), body(9, 999)];
    let out = w.step(Tick(30), &bodies);
    let out = out.unwrap_or_default();
    assert_eq!(out.impulses, vec![BodyImpulse::default(), up(), up()]);
    let ints: Vec<[i32; 8]> = out
        .events
        .iter()
        .map(rheo_sim::rules::events::EnvEvent::to_ints)
        .collect();
    let k = EventKind::TestBox.code();
    assert_eq!(
        ints,
        vec![[30, k, 0, 4, 104, 0, 1, 0], [30, k, 1, 9, 109, 0, 1, 0]]
    );
    // Body 4 leaves, body 1 enters: events in body order, ids continue.
    let moved = [body(1, 500), body(4, -1), body(9, 999)];
    let out = w.step(Tick(31), &moved).unwrap_or_default();
    let ints: Vec<[i32; 8]> = out
        .events
        .iter()
        .map(rheo_sim::rules::events::EnvEvent::to_ints)
        .collect();
    assert_eq!(
        ints,
        vec![[31, k, 2, 1, 101, 0, 1, 0], [31, k, 3, 4, 104, 0, 0, 0]]
    );
    assert_eq!(w.env.last_tick, Tick(31));
}

#[test]
fn custom_output_comes_after_the_plugin_rules() {
    let mut w = world();
    let bodies = [body(2, 5)];
    let mut out = w.begin(Tick(1), &bodies).unwrap_or_default();
    // What a custom rule does between begin and finish.
    out.push_event(65_536, BodyId(2), OwnerId(102), 3, [7, 8]);
    let extra = BodyImpulse {
        linear: [GMmPerTick(1), GMmPerTick(0), GMmPerTick(0)],
        angular: [AngImpulse(0), AngImpulse(0), AngImpulse(9)],
    };
    assert!(out.add_impulse(0, &extra).is_ok());
    assert!(out.add_impulse(1, &extra).is_err());
    w.finish(Tick(1), &mut out);
    let kinds: Vec<i32> = out.events.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, vec![EventKind::TestBox.code(), 65_536]);
    assert_eq!(
        out.impulses.first().map(|i| (i.linear, i.angular)),
        Some((
            [GMmPerTick(1), GMmPerTick(24_000), GMmPerTick(-7)],
            [AngImpulse(0), AngImpulse(0), AngImpulse(9)]
        ))
    );
}

#[test]
fn unsorted_bodies_are_refused() {
    let mut w = world();
    assert!(w.step(Tick(0), &[body(3, 0), body(2, 0)]).is_err());
    assert!(w.step(Tick(0), &[body(3, 0), body(3, 0)]).is_err());
}

#[test]
fn the_event_cap_keeps_the_first_events() {
    let mut w = world();
    w.caps.events = 1;
    let out = w
        .step(Tick(5), &[body(1, 1), body(2, 2)])
        .unwrap_or_default();
    assert_eq!(out.events.len(), 1);
    assert_eq!(out.events.first().map(|e| e.body), Some(BodyId(1)));
    assert_eq!(w.counters.dropped_events, 1);
    assert_eq!(w.env.next_event_id, 1);
}

#[test]
fn state_round_trip_gives_the_same_next_step() {
    let mut a = world();
    a.env.wind_speed = rheo_sim::units::MmPerTick(4);
    let first = [body(1, 10), body(2, 2_000)];
    assert!(a.step(Tick(10), &first).is_ok());
    let state = a.write_state();

    let mut b = World::default();
    assert!(b.read_state(&state).is_ok());
    assert_eq!(b.write_state(), state);

    let next = [body(1, 2_000), body(2, 20)];
    let from_a = a.step(Tick(11), &next).unwrap_or_default();
    let from_b = b.step(Tick(11), &next).unwrap_or_default();
    assert_eq!(from_a, from_b);
    assert_eq!(from_a.events.len(), 2);

    // A world that never saw the first step emits a different batch.
    let mut fresh = world();
    let from_fresh = fresh.step(Tick(11), &next).unwrap_or_default();
    assert_ne!(from_fresh.events, from_a.events);
}

#[test]
fn broken_states_change_nothing() {
    let mut w = world();
    let before = w.write_state();
    let mut broken = before.clone();
    broken.push(1);
    assert!(w.read_state(&broken).is_err());
    assert!(w.read_state(&[]).is_err());
    assert_eq!(w.write_state(), before);
}
