//! The pressure tests of spec §5.3.1: the divergence bounds of both pressure steps, and the
//! wall-cell test that shows no flow through a closed face.
//!
//! The scene is a 64² Low window (0.25 m cells, 30 Hz) with a steady jet. A step runs the passes
//! in the order of spec §5.2, as a module runs them: advect (with the jet gathered in the same
//! pass), divergence, pressure, projection, then the dye. The first step starts the jet at
//! 5.4 m/s from rest, a cold start; later steps keep it going.

use super::grid::{Grid, Tile};
use super::harness::{Check, Format, Local, result};
use super::reference::{Segment, segment_bytes};
use super::reference_flow::divergence_left;
use super::tests_flow::filter_params;
use crate::gpu::report::TestResult;

/// Cells per side.
const N: i32 = 64;

/// Time step over cell size: 1/30 s over 0.25 m.
const DT_OVER_DX: f64 = 4.0 / 30.0;

/// Red-black iterations per step on the Low tier (spec §5.3).
const ITERATIONS: u32 = 8;

/// The jet's speed in the first step, in m/s.
const JET: f32 = 5.4;

/// How pressure is solved in a run.
#[derive(Clone, Copy)]
enum Method {
    /// No pressure and no projection: what the flow does on its own.
    None,
    /// Red-black over-relaxation.
    RedBlack,
    /// The filter step, with our fit of radius 5.
    Filter,
}

/// What a run measured.
struct Run {
    /// Divergence (rms) before and after the first step's pressure and projection.
    first: (f64, f64),
    /// Divergence (rms, largest) after the last step.
    last: (f64, f64),
    /// The velocity after the last step.
    velocity: Grid,
    /// The dye after the last step.
    dye: Grid,
}

fn jet(strength: f32) -> Vec<u8> {
    segment_bytes(&[Segment {
        start: (14.0, 32.0),
        end: (20.0, 32.0),
        value: [strength, 0.0, 0.0, 0.0],
        radius: 2.0,
        tile: 0,
    }])
}

fn dye_source() -> Vec<u8> {
    segment_bytes(&[Segment {
        start: (14.0, 32.0),
        end: (20.0, 32.0),
        value: [0.5, 0.25, 0.0, 0.5],
        radius: 4.0,
        tile: 0,
    }])
}

/// The pressure passes of one step. Afterwards `pressure[0]` names the solved pressure.
fn solve(
    local: &mut Local,
    method: Method,
    pressure: &mut [&str; 2],
    filter: &[(&'static str, f64)],
) -> Result<(), String> {
    match method {
        Method::None => {}
        Method::RedBlack => {
            for _ in 0..ITERATIONS {
                for parity in [0.0, 1.0] {
                    local.run(
                        "pressure_rb",
                        "",
                        &["div", "mask", pressure[0]],
                        &[("parity", parity), ("omega", 1.6)],
                    )?;
                }
            }
        }
        Method::Filter => {
            let (last, next) = (pressure[0], pressure[1]);
            local.run(
                "pressure_filter",
                "residual",
                &["div", last, "mask", "res"],
                filter,
            )?;
            local.run(
                "pressure_filter",
                "filter_x",
                &["res", "res", "mask", "fx"],
                filter,
            )?;
            local.run(
                "pressure_filter",
                "filter_y",
                &["fx", last, "mask", next],
                filter,
            )?;
            pressure.swap(0, 1);
        }
    }
    Ok(())
}

/// What a run works on.
struct Scene<'a> {
    method: Method,
    walls: &'a Grid,
    steps: u32,
    /// Whether the velocity is stored in half floats, as every tier does (spec §5.3).
    half: bool,
}

fn run(local: &mut Local, scene: &Scene<'_>) -> Result<Run, String> {
    let Scene {
        method,
        walls,
        steps,
        half,
    } = *scene;
    let (format, advect_version, project_version, copy_version) = if half {
        (Format::Rg16f, "velocity_half", "half", "rg_half")
    } else {
        (Format::Rg32f, "velocity_full", "full", "rg_full")
    };
    let tile = Tile::whole(N, N, false);
    local.tiles(&[tile], false)?;
    local.walls(walls)?;
    for name in ["va", "vc"] {
        local.blank(name, format, N, N)?;
    }
    for name in ["div", "pa", "pb", "res", "fx", "ground"] {
        local.blank(name, Format::R32f, N, N)?;
    }
    for name in ["da", "db", "density"] {
        local.blank(name, Format::Rgba8, N, N)?;
    }
    local.buffer("jet_start", &jet(JET))?;
    local.buffer("jet", &jet(0.4))?;
    local.buffer("dye", &dye_source())?;
    let fitted = Local::fit_filter(5, 8)?;
    let filter = filter_params(5, 0.98, fitted.get(..8).ok_or("no taps")?);
    let no_shift = [("shift_x", 0.0), ("shift_y", 0.0)];
    let advect = [
        ("shift_x", 0.0),
        ("shift_y", 0.0),
        ("dt_over_dx", DT_OVER_DX),
        ("damping", 0.98),
        ("downhill", 0.0),
        ("density_shift_x", 0.0),
        ("density_shift_y", 0.0),
        ("fade_factor", 1.0),
        ("fade_r", 0.0),
        ("fade_g", 0.0),
        ("fade_b", 0.0),
        ("fade_a", 0.0),
    ];
    let mut first = (0.0, 0.0);
    let mut pressure = ["pa", "pb"];
    let mut dye = ["da", "db"];
    for step in 0..steps {
        let source = if step == 0 { "jet_start" } else { "jet" };
        local.run(
            "advect",
            advect_version,
            &[source, "va", "mask", "ground", "density", "vc"],
            &advect,
        )?;
        local.run("divergence", "", &["vc", "mask", "div"], &[])?;
        solve(local, method, &mut pressure, &filter)?;
        if matches!(method, Method::None) {
            local.run("shift", copy_version, &["vc", "va"], &no_shift)?;
        } else {
            let bindings = ["vc", pressure[0], "mask", "va"];
            local.run("project", project_version, &bindings, &[])?;
        }
        // Dye rides the projected flow.
        let bindings = ["dye", dye[0], "mask", "va", dye[1]];
        local.run("advect", "scalar_rgba8", &bindings, &advect)?;
        dye.swap(0, 1);
        if step == 0 {
            let before = local.read("vc", format, N, N)?;
            let after = local.read("va", format, N, N)?;
            first = (
                divergence_left(&tile, &before, walls).0,
                divergence_left(&tile, &after, walls).0,
            );
        }
    }
    let velocity = local.read("va", format, N, N)?;
    let dye = local.read(dye[0], Format::Rgba8, N, N)?;
    Ok(Run {
        first,
        last: divergence_left(&tile, &velocity, walls),
        velocity,
        dye,
    })
}

/// The divergence bounds (spec §5.3.1, §12): the relaxation after one step, the filter step
/// after k = 60 steps of a steady scene (nothing moves but the jet, which keeps going). Each
/// bound is a share of the divergence the same flow has with no pressure step. The velocity is
/// stored in half floats, as every tier stores it; one run with 32-bit floats shows what the
/// half floats add. WT-031 measured 39 % left after one cold step of 8 iterations and well under
/// 1 % once a jet settled; the filter step left about 3.5 times as much.
pub fn divergence_bounds(local: &mut Local) -> TestResult {
    result("pressure_divergence_bound", bounds_checks(local))
}

fn bounds_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let open = Grid::new(N, N, 1);
    let scene = |method: Method, half: bool| Scene {
        method,
        walls: &open,
        steps: 60,
        half,
    };
    let none = run(local, &scene(Method::None, true))?;
    let relaxed = run(local, &scene(Method::RedBlack, true))?;
    let filtered = run(local, &scene(Method::Filter, true))?;
    let exact = run(local, &scene(Method::RedBlack, false))?;
    let free = none.last.0.max(f64::MIN_POSITIVE);
    let cold = relaxed.first.1 / relaxed.first.0.max(f64::MIN_POSITIVE);
    Ok(vec![
        Check::bound("red-black, left after one cold step (share)", cold, 0.45),
        Check::bound(
            "red-black, left after 60 steps (share)",
            relaxed.last.0 / free,
            0.006,
        ),
        Check::bound(
            "filter step, left after 60 steady steps (share)",
            filtered.last.0 / free,
            0.03,
        ),
        Check::bound(
            "red-black, rms after 60 steps (m/s per cell)",
            relaxed.last.0,
            8.0e-4,
        ),
        Check::bound(
            "filter step, rms after 60 steps (m/s per cell)",
            filtered.last.0,
            4.0e-3,
        ),
        // For the record: the same with a 32-bit velocity, and the flow the bounds were
        // measured on.
        Check::bound(
            "red-black with a 32-bit velocity, rms after 60 steps (m/s per cell)",
            exact.last.0,
            f64::INFINITY,
        ),
        Check::bound(
            "no pressure, rms after 60 steps (m/s per cell)",
            none.last.0,
            f64::INFINITY,
        ),
        Check::bound(
            "fastest flow, red-black (m/s)",
            fastest(&relaxed.velocity, 0..N, 0..N),
            f64::INFINITY,
        ),
    ])
}

/// The largest speed component over the texels with `x` in `columns` and `y` in `rows`.
fn fastest(velocity: &Grid, columns: std::ops::Range<i32>, rows: std::ops::Range<i32>) -> f64 {
    let mut fastest = 0.0_f32;
    for y in rows {
        for x in columns.clone() {
            let texel = velocity.texel(x, y);
            fastest = fastest.max(texel[0].abs()).max(texel[1].abs());
        }
    }
    f64::from(fastest)
}

/// The kerb's column, and the rows of the gap in it.
const KERB: i32 = 32;
const GAP: std::ops::Range<i32> = 6..18;

/// The wall-cell test (spec §5.3.1): a kerb one cell thick crosses the window but for a gap of
/// 12 cells, away from the jet's axis. The jet pushes at the kerb for 120 steps, and the flow
/// goes round through the gap. No flow passes through a closed face: every face of every wall
/// cell is exactly 0, with either pressure step, and no dye is in a wall cell. With the walls in
/// place the divergence still stays under a bound.
pub fn closed_wall(local: &mut Local) -> TestResult {
    result("pressure_wall_closed", wall_checks(local))
}

/// The fastest flow through any face of a wall cell: its left and lower face, and the left face
/// of its right neighbour and the lower face of its upper one.
fn through_walls(velocity: &Grid, walls: &Grid) -> f64 {
    let mut fastest = 0.0_f32;
    for y in 0..N {
        for x in 0..N {
            if walls.texel(x, y)[0] > 0.5 {
                let here = velocity.texel(x, y);
                let right = velocity.texel(x + 1, y)[0];
                let upper = velocity.texel(x, y + 1)[1];
                fastest = fastest
                    .max(here[0].abs())
                    .max(here[1].abs())
                    .max(right.abs())
                    .max(upper.abs());
            }
        }
    }
    f64::from(fastest)
}

fn wall_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let walls = Grid::from_fn(N, N, 1, |x, y, _| {
        if x == KERB && !GAP.contains(&y) {
            1.0
        } else {
            0.0
        }
    });
    let scene = |method: Method| Scene {
        method,
        walls: &walls,
        steps: 120,
        half: true,
    };
    let relaxed = run(local, &scene(Method::RedBlack))?;
    let filtered = run(local, &scene(Method::Filter))?;
    let mut dye_in_walls = 0.0_f32;
    for y in 0..N {
        if walls.texel(KERB, y)[0] > 0.5 {
            dye_in_walls = relaxed
                .dye
                .texel(KERB, y)
                .iter()
                .fold(dye_in_walls, |m, v| m.max(*v));
        }
    }
    let at_kerb = fastest(&relaxed.velocity, KERB - 3..KERB, 0..N);
    let in_gap = fastest(&relaxed.velocity, KERB..KERB + 2, GAP);
    let behind = fastest(&relaxed.velocity, KERB + 2..N, 0..N);
    Ok(vec![
        Check::bound(
            "red-black, fastest flow through a face of a wall cell (m/s)",
            through_walls(&relaxed.velocity, &walls),
            0.0,
        ),
        Check::bound(
            "filter step, fastest flow through a face of a wall cell (m/s)",
            through_walls(&filtered.velocity, &walls),
            0.0,
        ),
        Check::bound(
            "red-black, dye in a wall cell",
            f64::from(dye_in_walls),
            0.0,
        ),
        Check::bound(
            "red-black, rms divergence with the kerb after 120 steps (m/s per cell)",
            relaxed.last.0,
            5.0e-4,
        ),
        // The test is empty unless the jet reaches the kerb and the flow goes round it.
        Check::bound(
            "jet never reached the kerb (0.2 - fastest flow in the 3 cells in front, m/s)",
            0.2 - at_kerb,
            0.0,
        ),
        Check::bound(
            "no flow through the gap (0.05 - fastest flow in the gap, m/s)",
            0.05 - in_gap,
            0.0,
        ),
        Check::bound(
            "no flow behind the kerb (0.02 - fastest flow behind it, m/s)",
            0.02 - behind,
            0.0,
        ),
    ])
}
