//! Integration tests of `RheoPhysics` on `GodotPhysics3D` and Jolt (WT-084, spec §8.2, E20).
//!
//! The runner runs them once per physics engine (RQ-60). Each test builds its own held space
//! (`space_set_active(false)`) and bodies through `PhysicsServer3D`, drives `RheoPhysics` through
//! Godot's class API by name, as GDScript would, and frees everything after.
//!
//! In a held space the server integrates nothing, so every change of velocity comes from the
//! impulses `RheoPhysics` applied. The rules' outputs are compared as integers; expected values
//! are the same on every engine.

use godot::builtin::{
    PackedByteArray, PackedInt32Array, PackedInt64Array, Rid, StringName, Transform3D, Variant,
    Vector3, Vector3i,
};
use godot::classes::file_access::ModeFlags;
use godot::classes::physics_server_3d::{BodyMode, BodyState};
use godot::classes::{ClassDb, DirAccess, FileAccess, Node, Object, PhysicsServer3D};
use godot::meta::ToGodot;
use godot::obj::{Gd, NewAlloc, Singleton};
use godot::prelude::{GodotClass, godot_api};

use rheo_sim::data::compress::Compression;
use rheo_sim::data::container;
use rheo_sim::data::kinds::wvol::Wvol;

use crate::runner::Test;

/// The tests of this file, by name.
pub const TESTS: [Test; 8] = [
    (
        "physics_test_box_gives_the_integer_impulse",
        test_box_impulse,
    ),
    ("physics_held_space_one_impulse_per_step", held_space),
    ("physics_event_batch_is_engine_independent", event_batch),
    ("physics_state_round_trip_same_next_step", state_round_trip),
    ("physics_native_custom_rule_runs_after", native_rule),
    ("physics_load_data_missing_file_is_an_error", load_data),
    ("physics_load_data_names_the_task", load_data_names_the_task),
    ("physics_broken_state_is_refused", broken_state),
];

/// 120 000 g·mm per tick on a 1 kg body: 120 mm per tick, 14.4 m/s. Bodies keep Godot's default
/// mass of 1 kg: a mass set through the server takes effect only when the space steps, and these
/// spaces are held.
const IMPULSE: i32 = 120_000;
/// The test box: ±10 m around the origin.
const BOX: i32 = 10_000;

/// A held space with bodies, freed on drop.
struct Scene {
    space: Rid,
    shape: Rid,
    bodies: Vec<Rid>,
    nodes: Vec<Gd<Node>>,
}

impl Scene {
    fn new() -> Self {
        let mut server = PhysicsServer3D::singleton();
        let space = server.space_create();
        server.space_set_active(space, false);
        let shape = server.sphere_shape_create();
        server.shape_set_data(shape, &0.25_f32.to_variant());
        Self {
            space,
            shape,
            bodies: Vec::new(),
            nodes: Vec::new(),
        }
    }

    /// A 1 kg rigid sphere at `position` (metres), at rest.
    fn body(&mut self, position: Vector3) -> Rid {
        let mut server = PhysicsServer3D::singleton();
        let body = server.body_create();
        server.body_set_mode(body, BodyMode::RIGID);
        server.body_add_shape(body, self.shape);
        server.body_set_space(body, self.space);
        place(body, position);
        self.bodies.push(body);
        body
    }

    /// A `RheoPhysics` that never steps itself, with `test_box` on.
    fn physics(&mut self) -> Result<Gd<Node>, String> {
        let mut node = ClassDb::singleton()
            .instantiate("RheoPhysics")
            .try_to::<Gd<Node>>()
            .map_err(|_| "RheoPhysics is not a Node".to_owned())?;
        node.call("set_auto_step", &[false.to_variant()]);
        node.call(
            "set_test_box",
            &[
                Vector3i::new(-BOX, -BOX, -BOX).to_variant(),
                Vector3i::new(BOX, BOX, BOX).to_variant(),
                Vector3i::new(0, IMPULSE, 0).to_variant(),
            ],
        );
        self.nodes.push(node.clone());
        Ok(node)
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let mut server = PhysicsServer3D::singleton();
        for node in self.nodes.drain(..) {
            node.free();
        }
        for body in self.bodies.drain(..) {
            server.free_rid(body);
        }
        server.free_rid(self.shape);
        server.free_rid(self.space);
    }
}

/// Teleports `body` to `position` (metres) and stops it.
fn place(body: Rid, position: Vector3) {
    let mut server = PhysicsServer3D::singleton();
    let transform = Transform3D {
        origin: position,
        ..Transform3D::default()
    };
    server.body_set_state(body, BodyState::TRANSFORM, &transform.to_variant());
    server.body_set_state(
        body,
        BodyState::LINEAR_VELOCITY,
        &Vector3::ZERO.to_variant(),
    );
    server.body_set_state(
        body,
        BodyState::ANGULAR_VELOCITY,
        &Vector3::ZERO.to_variant(),
    );
}

fn velocity(body: Rid) -> Vector3 {
    PhysicsServer3D::singleton()
        .body_get_state(body, BodyState::LINEAR_VELOCITY)
        .try_to::<Vector3>()
        .unwrap_or_default()
}

fn register(physics: &mut Gd<Node>, body: Rid, id: i64, owner: i64) -> Result<(), String> {
    let proxy = PackedInt64Array::from(&[0, 0, 0, 250, 65_449_847]);
    let ok = physics.call(
        "register_body",
        &[
            body.to_variant(),
            id.to_variant(),
            owner.to_variant(),
            proxy.to_variant(),
        ],
    );
    if ok.try_to::<bool>().ok() == Some(true) {
        Ok(())
    } else {
        Err(format!("register_body {id} refused"))
    }
}

/// Steps and returns the batch's integers.
fn step(physics: &mut Gd<Node>, tick: i64) -> Result<Vec<i32>, String> {
    let batch = physics
        .call("step", &[tick.to_variant()])
        .try_to::<Gd<Object>>()
        .map_err(|_| "step returned no batch".to_owned())?;
    ints32(&batch.clone().call("ints", &[]))
}

fn ints32(v: &Variant) -> Result<Vec<i32>, String> {
    v.try_to::<PackedInt32Array>()
        .map(|a| a.as_slice().to_vec())
        .map_err(|_| "not a PackedInt32Array".to_owned())
}

fn ints64(physics: &mut Gd<Node>, method: &str) -> Result<Vec<i64>, String> {
    physics
        .call(method, &[])
        .try_to::<PackedInt64Array>()
        .map(|a| a.as_slice().to_vec())
        .map_err(|_| format!("{method} is not a PackedInt64Array"))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "callers pass temporaries; taking values keeps every call site short"
)]
fn expect<T: PartialEq + std::fmt::Debug>(what: &str, got: T, want: T) -> Result<(), String> {
    if got == want {
        Ok(())
    } else {
        Err(format!("{what}: got {got:?}, expected {want:?}"))
    }
}

/// The 22 quantised integers of the body at `index` from `get_quantised_states()`.
fn state_of(states: &[i64], index: usize) -> Vec<i64> {
    states.iter().skip(index * 22).take(22).copied().collect()
}

fn test_box_impulse() -> Result<(), String> {
    let mut scene = Scene::new();
    let body = scene.body(Vector3::new(0.0, 0.5, 0.0));
    let mut physics = scene.physics()?;
    register(&mut physics, body, 7, 70)?;
    let events = step(&mut physics, 1)?;
    expect("events", events, vec![1, 7, 0, 7, 70, 0, 1, 0])?;
    expect(
        "summed impulse",
        ints64(&mut physics, "get_last_impulses")?,
        vec![7, 0, i64::from(IMPULSE), 0, 0, 0, 0],
    )?;
    let v = velocity(body);
    if (v.y - 14.4).abs() > 1.0e-3 || v.x.abs() > 1.0e-6 || v.z.abs() > 1.0e-6 {
        return Err(format!(
            "velocity after one impulse: {v:?}, expected (0, 14.4, 0)"
        ));
    }
    // The next step reads the new velocity back as exactly 120 mm per tick, and 1000 g.
    step(&mut physics, 2)?;
    let state = state_of(&ints64(&mut physics, "get_quantised_states")?, 0);
    expect(
        "quantised id, owner, position, velocity, angular, mass",
        state.get(..12).map(<[i64]>::to_vec),
        Some(vec![7, 70, 0, 500, 0, 0, 120, 0, 0, 0, 0, 1000]),
    )?;
    expect(
        "quantised basis and proxy count",
        state.get(12..).map(<[i64]>::to_vec),
        Some(vec![65_536, 0, 0, 0, 65_536, 0, 0, 0, 65_536, 1]),
    )
}

fn held_space() -> Result<(), String> {
    let mut scene = Scene::new();
    let body = scene.body(Vector3::ZERO);
    let mut physics = scene.physics()?;
    register(&mut physics, body, 1, 0)?;
    for tick in 1..=5 {
        step(&mut physics, tick)?;
        let applied = physics.call("applied_last_step", &[]).try_to::<i64>().ok();
        expect("bodies given an impulse", applied, Some(1))?;
    }
    // Five steps while the space is held: exactly five impulses, 5 × 14.4 m/s.
    let v = velocity(body);
    if (v.y - 72.0).abs() > 1.0e-3 {
        return Err(format!(
            "velocity after 5 held steps: {v:?}, expected y = 72"
        ));
    }
    Ok(())
}

fn event_batch() -> Result<(), String> {
    let mut scene = Scene::new();
    let a = scene.body(Vector3::new(-20.0, 0.0, 0.0));
    let b = scene.body(Vector3::new(0.0, 0.0, 0.0));
    let c = scene.body(Vector3::new(5.0, 30.0, 0.0));
    let mut physics = scene.physics()?;
    register(&mut physics, c, 30, 3)?;
    register(&mut physics, a, 10, 1)?;
    register(&mut physics, b, 20, 2)?;
    // A scripted path in whole millimetres: in and out of the box on fixed ticks.
    let path: [[f32; 3]; 4] = [
        [-20.0, 0.0, 9.999],
        [-9.5, -10.0, 0.25],
        [10.0, 10.0, 30.0],
        [-0.5, 9.999, -10.0],
    ];
    let mut all = Vec::new();
    for (tick, [xa, xb, yc]) in (100..).zip(path) {
        place(a, Vector3::new(xa, 0.0, 0.0));
        place(b, Vector3::new(xb, 0.0, 0.0));
        place(c, Vector3::new(5.0, yc, 0.0));
        all.extend(step(&mut physics, tick)?);
    }
    #[rustfmt::skip]
    let want = vec![
        100, 7, 0, 20, 2, 0, 1, 0,
        100, 7, 1, 30, 3, 0, 1, 0,
        101, 7, 2, 10, 1, 0, 1, 0,
        102, 7, 3, 10, 1, 0, 0, 0,
        102, 7, 4, 20, 2, 0, 0, 0,
        102, 7, 5, 30, 3, 0, 0, 0,
        103, 7, 6, 10, 1, 0, 1, 0,
        103, 7, 7, 20, 2, 0, 1, 0,
        103, 7, 8, 30, 3, 0, 1, 0,
    ];
    expect("event batches", all, want)
}

fn state_round_trip() -> Result<(), String> {
    let mut scene = Scene::new();
    let a = scene.body(Vector3::new(1.0, 0.0, 0.0));
    let b = scene.body(Vector3::new(1.0, 0.0, 0.0));
    let mut first = scene.physics()?;
    register(&mut first, a, 5, 9)?;
    first.call("set_wind", &[3.to_variant(), 40.to_variant()]);
    step(&mut first, 1)?;
    step(&mut first, 2)?;
    let state = first.call("get_state", &[]);

    let mut second = scene.physics()?;
    second.call("clear_test_box", &[]);
    let taken = second.call("set_state", std::slice::from_ref(&state));
    expect("set_state", taken.try_to::<bool>().ok(), Some(true))?;
    expect("state read back", second.call("get_state", &[]), state)?;
    register(&mut second, b, 5, 9)?;
    // The same body state for both nodes: b gets a's velocity and both leave the box.
    let v = velocity(a);
    for body in [a, b] {
        place(body, Vector3::new(11.0, 0.0, 0.0));
        PhysicsServer3D::singleton().body_set_state(
            body,
            BodyState::LINEAR_VELOCITY,
            &v.to_variant(),
        );
    }
    let from_first = step(&mut first, 3)?;
    let from_second = step(&mut second, 3)?;
    expect("next batch", &from_second, &from_first)?;
    expect("next batch", from_first, vec![3, 7, 1, 5, 9, 0, 0, 0])?;
    expect(
        "next states",
        ints64(&mut second, "get_quantised_states")?,
        ints64(&mut first, "get_quantised_states")?,
    )?;
    Ok(())
}

/// A custom rule from this GDExtension (not Rheo's): pushes up every body by 1000 g·mm per
/// tick and records how many events it saw.
#[derive(GodotClass)]
#[class(init, base = Object)]
pub struct RheoItestRule {
    seen_events: i64,
    seen_states: PackedInt64Array,
}

#[godot_api]
impl RheoItestRule {
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn step(
        &mut self,
        _tick: i64,
        states: PackedInt64Array,
        _proxies: PackedInt64Array,
        mut events: Gd<Object>,
    ) -> PackedInt64Array {
        self.seen_events = events.call("count", &[]).try_to::<i64>().unwrap_or(-1);
        self.seen_states = states.clone();
        let mut out = Vec::new();
        for body in states.as_slice().chunks(22) {
            if let Some(id) = body.first() {
                out.extend([*id, 1_000, 0, 0, 0, 0, 0]);
            }
        }
        PackedInt64Array::from(out.as_slice())
    }
}

fn native_rule() -> Result<(), String> {
    let mut scene = Scene::new();
    let body = scene.body(Vector3::ZERO);
    let mut physics = scene.physics()?;
    register(&mut physics, body, 2, 0)?;
    let rule = RheoItestRule::new_alloc();
    let ok = physics.call(
        "register_rule",
        &[StringName::from("native").to_variant(), rule.to_variant()],
    );
    let result = (|| {
        expect("register_rule", ok.try_to::<bool>().ok(), Some(true))?;
        step(&mut physics, 1)?;
        let seen = rule.bind().seen_events;
        expect("events the rule saw (test_box ran first)", seen, 1)?;
        expect(
            "states the rule saw",
            rule.bind().seen_states.as_slice().to_vec(),
            ints64(&mut physics, "get_quantised_states")?,
        )?;
        expect(
            "summed impulse",
            ints64(&mut physics, "get_last_impulses")?,
            vec![2, 1_000, i64::from(IMPULSE), 0, 0, 0, 0],
        )
    })();
    rule.free();
    result
}

/// Logs an error on purpose (`EXPECT_ERRORS` in `runner.rs`): a missing file is an error.
fn load_data() -> Result<(), String> {
    let mut scene = Scene::new();
    let mut physics = scene.physics()?;
    let taken = physics.call(
        "load_data",
        &["res://".to_variant(), "no_such_file.ovcd".to_variant()],
    );
    expect(
        "load_data of a missing file",
        taken.try_to::<bool>().ok(),
        Some(false),
    )?;
    let message = physics.call("last_error", &[]).to_string();
    if !message.contains("no_such_file.ovcd") {
        return Err(format!("last_error does not name the file: {message}"));
    }
    Ok(())
}

/// A valid `WVOL` file is refused, with a warning only, until WT-085 builds its rule (RQ-79).
fn load_data_names_the_task() -> Result<(), String> {
    const FOLDER: &str = "user://rheo_itest_physics/";
    let bytes = container::write(&Wvol::default(), Compression::None).map_err(|e| e.to_string())?;
    DirAccess::make_dir_recursive_absolute(FOLDER);
    let path = format!("{FOLDER}water.ovcd");
    let result = (|| {
        let mut file = FileAccess::open(&path, ModeFlags::WRITE)
            .ok_or_else(|| format!("cannot write {path}"))?;
        file.store_buffer(&PackedByteArray::from(bytes.as_slice()));
        file.close();
        let mut scene = Scene::new();
        let mut physics = scene.physics()?;
        let taken = physics.call(
            "load_data",
            &[FOLDER.to_variant(), "water.ovcd".to_variant()],
        );
        expect(
            "load_data of WVOL",
            taken.try_to::<bool>().ok(),
            Some(false),
        )?;
        let message = physics.call("last_error", &[]).to_string();
        if message.contains("water_volume") && message.contains("WT-085") {
            Ok(())
        } else {
            Err(format!(
                "last_error does not name the rule and task: {message}"
            ))
        }
    })();
    DirAccess::remove_absolute(&path);
    DirAccess::remove_absolute(FOLDER);
    result
}

/// Logs an error on purpose (`EXPECT_ERRORS` in `runner.rs`).
fn broken_state() -> Result<(), String> {
    let mut scene = Scene::new();
    let mut physics = scene.physics()?;
    let before = physics.call("get_state", &[]);
    let refused = physics.call("set_state", &[PackedInt64Array::from(&[1, 2]).to_variant()]);
    expect(
        "a broken state is refused",
        refused.try_to::<bool>().ok(),
        Some(false),
    )?;
    expect(
        "and changes nothing",
        physics.call("get_state", &[]),
        before,
    )
}
