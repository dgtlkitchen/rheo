//! Kernel tests for the flow kernels: advection, the `MacCormack` correction, divergence, both
//! pressure steps and projection, each against its CPU reference.

use super::grid::{Grid, Tile, noise, test_walls};
use super::harness::{Check, Format, Local, result};
use super::reference::{Segment, segment_bytes};
use super::reference_flow::{self as flow, Advect, Scene};
use super::tests_basic::{H, W, noisy};
use super::{FLOAT_TOLERANCE, HALF_TOLERANCE, UNORM_TOLERANCE};
use crate::gpu::report::TestResult;

fn advect_params(p: &Advect) -> Vec<(&'static str, f64)> {
    vec![
        ("shift_x", f64::from(p.shift.0)),
        ("shift_y", f64::from(p.shift.1)),
        ("dt_over_dx", f64::from(p.dt_over_dx)),
        ("damping", f64::from(p.damping)),
        ("downhill", f64::from(p.downhill)),
        ("density_shift_x", f64::from(p.density_shift.0)),
        ("density_shift_y", f64::from(p.density_shift.1)),
        ("fade_factor", f64::from(p.fade_factor)),
        ("fade_r", f64::from(p.fade[0])),
        ("fade_g", f64::from(p.fade[1])),
        ("fade_b", f64::from(p.fade[2])),
        ("fade_a", f64::from(p.fade[3])),
    ]
}

fn slope() -> Grid {
    Grid::from_fn(W, H, 1, |x, y, _| {
        let (fx, fy) = (
            f32::from(i16::try_from(x).unwrap_or(0)),
            f32::from(i16::try_from(y).unwrap_or(0)),
        );
        0.05 * fx - 0.03 * fy + 0.1 * noise(x, y, 83)
    })
}

/// Two disturbers for the passes that gather: a stroke and a point.
fn disturbers() -> Vec<Segment> {
    vec![
        Segment {
            start: (9.4, 30.2),
            end: (33.1, 12.7),
            value: [1.25, -0.5, 0.3, 0.2],
            radius: 2.75,
            tile: 0,
        },
        Segment {
            start: (40.6, 8.3),
            end: (40.6, 8.3),
            value: [-0.75, 1.5, 0.1, 0.4],
            radius: 3.5,
            tile: 0,
        },
    ]
}

/// Uploads the segment buffers: `segments` with the disturbers and `none`, empty.
fn upload_segments(local: &mut Local, segments: &[Segment]) -> Result<(), String> {
    local.buffer("segments", &segment_bytes(segments))?;
    local.buffer("none", &segment_bytes(&[]))
}

/// Uploads the walls, the ground and the dye that the velocity passes read.
fn upload_scene(
    local: &mut Local,
    walls: &Grid,
    ground: &Grid,
    density: &Grid,
) -> Result<(), String> {
    local.walls(walls)?;
    local.texture("ground", Format::R32f, ground)?;
    local.texture("density", Format::Rgba8, density)
}

/// Semi-Lagrangian advection of the staggered velocity, with the downhill force, a shift, walls
/// and the disturbers gathered in the same pass.
pub fn advect_velocity(local: &mut Local) -> TestResult {
    result("kernel_advect_velocity", advect_velocity_checks(local))
}

fn advect_velocity_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let (walls, ground) = (test_walls(W, H), slope());
    let density = noisy(Format::Rgba8, 89, 0.0, 1.0);
    upload_scene(local, &walls, &ground, &density)?;
    let segments = disturbers();
    upload_segments(local, &segments)?;
    let scene = Scene {
        walls: &walls,
        ground: &ground,
        density: &density,
        segments: &segments,
        tile_index: 0,
    };
    let p = Advect {
        shift: (2, -1),
        damping: 0.99,
        downhill: 0.3,
        // Not the velocity's shift, so a kernel that mixes the two up fails.
        density_shift: (-3, 2),
        ..Advect::plain(0.6)
    };
    let mut checks = Vec::new();
    for (version, format, tolerance) in [
        ("velocity_full", Format::Rg32f, FLOAT_TOLERANCE * 4.0),
        ("velocity_half", Format::Rg16f, HALF_TOLERANCE * 4.0),
    ] {
        let source = noisy(format, 97, -3.0, 3.0);
        local.texture("a", format, &source)?;
        local.blank("b", format, W, H)?;
        local.run(
            "advect",
            version,
            &["segments", "a", "mask", "ground", "density", "b"],
            &advect_params(&p),
        )?;
        let actual = local.read("b", format, W, H)?;
        let mut expected = Grid::new(W, H, 2);
        flow::advect_velocity(&tile, &source, &scene, &mut expected, &p);
        let expected = expected.map(|v| format.stored(v));
        checks.push(Check::grids(
            &format!("{version} error"),
            &expected,
            &actual,
            tolerance,
        ));
    }
    Ok(checks)
}

/// Semi-Lagrangian advection of a cell-centred layer by the velocity, with the disturbers and
/// the fade in the same pass.
pub fn advect_scalar(local: &mut Local) -> TestResult {
    result("kernel_advect_scalar", advect_scalar_checks(local))
}

fn advect_scalar_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let walls = test_walls(W, H);
    let velocity = noisy(Format::Rg32f, 101, -3.0, 3.0);
    local.walls(&walls)?;
    local.texture("velocity", Format::Rg32f, &velocity)?;
    let segments = disturbers();
    upload_segments(local, &segments)?;
    let blank = Grid::new(W, H, 1);
    let scene = Scene {
        walls: &walls,
        ground: &blank,
        density: &blank,
        segments: &segments,
        tile_index: 0,
    };
    // Amounts that are not near half an 8-bit step, so the stored byte is certain.
    let p = Advect {
        shift: (-1, 3),
        fade_factor: 0.97,
        fade: [0.004, 0.003, 0.0, 0.011],
        ..Advect::plain(0.6)
    };
    let mut checks = Vec::new();
    for (version, format, tolerance) in [
        ("scalar_rgba8", Format::Rgba8, UNORM_TOLERANCE),
        ("scalar_rg_full", Format::Rg32f, FLOAT_TOLERANCE),
        ("scalar_rg_half", Format::Rg16f, HALF_TOLERANCE),
    ] {
        let source = noisy(format, 103, 0.0, 1.0);
        local.texture("a", format, &source)?;
        local.blank("b", format, W, H)?;
        local.run(
            "advect",
            version,
            &["segments", "a", "mask", "velocity", "b"],
            &advect_params(&p),
        )?;
        let actual = local.read("b", format, W, H)?;
        let mut expected = Grid::new(W, H, format.channels());
        flow::advect_scalar(&tile, &source, &velocity, &scene, &mut expected, &p);
        let expected = expected.map(|v| format.stored(v));
        checks.push(Check::grids(
            &format!("{version} error"),
            &expected,
            &actual,
            tolerance,
        ));
    }
    Ok(checks)
}

/// A smooth wave of period 1 between -1 and 1, from exact operations only. A library sine may
/// differ in its last bit from one platform to the next, which is enough to move a trace across
/// a cell edge and change one cell of a reference.
fn wave(phase: f32) -> f32 {
    let t = 2.0 * (phase - phase.floor()) - 1.0;
    4.0 * t * (1.0 - t.abs())
}

/// The clamped `MacCormack` correction after a plain advection pass.
pub fn maccormack(local: &mut Local) -> TestResult {
    result("kernel_maccormack", maccormack_checks(local))
}

fn maccormack_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let (walls, ground) = (test_walls(W, H), slope());
    let density = noisy(Format::Rgba8, 107, 0.0, 1.0);
    upload_scene(local, &walls, &ground, &density)?;
    let segments = disturbers();
    upload_segments(local, &segments)?;
    let scene = Scene {
        walls: &walls,
        ground: &ground,
        density: &density,
        segments: &segments,
        tile_index: 0,
    };
    // The first pass gathers nothing: the correction pass adds the disturbers.
    let quiet = Scene {
        segments: &[],
        ..Scene {
            walls: &walls,
            ground: &ground,
            density: &density,
            segments: &segments,
            tile_index: 0,
        }
    };
    let plain = Advect {
        shift: (1, 2),
        density_shift: (-2, 1),
        ..Advect::plain(0.5)
    };
    let p = Advect {
        damping: 0.98,
        downhill: 0.2,
        ..plain
    };
    // A smooth flow plus noise, so the clamp acts in some cells and not in others.
    let source = Grid::from_fn(W, H, 2, |x, y, c| {
        let (fx, fy) = (
            f32::from(i16::try_from(x).unwrap_or(0)),
            f32::from(i16::try_from(y).unwrap_or(0)),
        );
        let smooth = if c == 0 {
            wave(fy / 31.0)
        } else {
            wave(fx / 25.0 + 0.25)
        };
        2.0 * smooth + 0.3 * noise(x, y, 109 + u32::try_from(c).unwrap_or(0))
    });
    let mut checks = Vec::new();
    let mut moved = 0.0;
    // The half-float version is the one the High tier runs.
    for (version, advect_version, format, tolerance) in [
        (
            "full",
            "velocity_full",
            Format::Rg32f,
            FLOAT_TOLERANCE * 4.0,
        ),
        ("half", "velocity_half", Format::Rg16f, HALF_TOLERANCE * 4.0),
    ] {
        let source = source.clone().map(|v| format.stored(v));
        local.texture("a", format, &source)?;
        local.blank("b", format, W, H)?;
        local.blank("c", format, W, H)?;
        local.run(
            "advect",
            advect_version,
            &["none", "a", "mask", "ground", "density", "b"],
            &advect_params(&plain),
        )?;
        local.run(
            "maccormack",
            version,
            &["segments", "a", "b", "mask", "ground", "density", "c"],
            &advect_params(&p),
        )?;
        let actual = local.read("c", format, W, H)?;
        let mut advected = Grid::new(W, H, 2);
        flow::advect_velocity(&tile, &source, &quiet, &mut advected, &plain);
        let advected = advected.map(|v| format.stored(v));
        let mut expected = Grid::new(W, H, 2);
        flow::maccormack(&tile, &source, &advected, &scene, &mut expected, &p);
        let expected = expected.map(|v| format.stored(v));
        // How far the correction moved the result of one plain pass with the same force,
        // damping and disturbers: the test is empty if it is nothing.
        let mut uncorrected = Grid::new(W, H, 2);
        flow::advect_velocity(&tile, &source, &scene, &mut uncorrected, &p);
        moved = f64::from(super::harness::max_error(&uncorrected, &expected));
        checks.push(Check::grids(
            &format!("{version} error"),
            &expected,
            &actual,
            tolerance,
        ));
    }
    checks.push(Check::bound(
        "correction too small to test (1 - largest change)",
        1.0 - moved.min(1.0),
        0.95,
    ));
    Ok(checks)
}

/// Divergence of the staggered velocity, with wall faces closed.
pub fn divergence(local: &mut Local) -> TestResult {
    result("kernel_divergence", divergence_checks(local))
}

fn divergence_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let walls = test_walls(W, H);
    local.walls(&walls)?;
    let velocity = noisy(Format::Rg32f, 113, -2.0, 2.0);
    local.texture("velocity", Format::Rg32f, &velocity)?;
    let mut checks = Vec::new();
    for closed in [false, true] {
        let tile = Tile::whole(W, H, closed);
        local.tiles(&[tile], false)?;
        local.mask(W, H)?;
        local.blank("div", Format::R32f, W, H)?;
        local.run("divergence", "", &["velocity", "mask", "div"], &[])?;
        let actual = local.read("div", Format::R32f, W, H)?;
        let mut expected = Grid::new(W, H, 1);
        flow::divergence(&tile, &velocity, &walls, &mut expected);
        let edge = if closed { "closed" } else { "open" };
        checks.push(Check::grids(
            &format!("{edge} edge error"),
            &expected,
            &actual,
            FLOAT_TOLERANCE,
        ));
    }
    Ok(checks)
}

/// Eight red-black iterations from a warm start, in place, each half sweep a checkerboard
/// dispatch that reads the cell mask.
pub fn pressure_rb(local: &mut Local) -> TestResult {
    result("kernel_pressure_rb", pressure_rb_checks(local))
}

fn pressure_rb_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let walls = test_walls(W, H);
    local.walls(&walls)?;
    let mut checks = Vec::new();
    for closed in [false, true] {
        let tile = Tile::whole(W, H, closed);
        // The closed run reads its group counts from the tile table (an indirect dispatch).
        local.tiles(&[tile], closed)?;
        local.mask(W, H)?;
        let divergence = noisy(Format::R32f, 127, -1.0, 1.0);
        // The warm start: last step's pressure.
        let mut pressure = noisy(Format::R32f, 131, -0.5, 0.5);
        local.texture("div", Format::R32f, &divergence)?;
        local.texture("p", Format::R32f, &pressure)?;
        for _ in 0..8 {
            for parity in [0, 1] {
                local.run(
                    "pressure_rb",
                    "",
                    &["div", "mask", "p"],
                    &[("parity", f64::from(parity)), ("omega", 1.6)],
                )?;
                flow::pressure_rb(&tile, &divergence, &walls, &mut pressure, parity, 1.6);
            }
        }
        let actual = local.read("p", Format::R32f, W, H)?;
        let edge = if closed { "closed" } else { "open" };
        checks.push(Check::grids(
            &format!("{edge} edge error after 8 iterations"),
            &pressure,
            &actual,
            FLOAT_TOLERANCE * 4.0,
        ));
    }
    Ok(checks)
}

/// The fitted taps as the kernel's parameters.
pub fn filter_params(radius: i32, leak: f32, taps: &[f32]) -> Vec<(&'static str, f64)> {
    const NAMES: [&str; 8] = [
        "taps0", "taps1", "taps2", "taps3", "taps4", "taps5", "taps6", "taps7",
    ];
    let mut params = vec![("radius", f64::from(radius)), ("leak", f64::from(leak))];
    params.extend(
        NAMES
            .iter()
            .zip(taps)
            .map(|(name, tap)| (*name, f64::from(*tap))),
    );
    params
}

/// The filter pressure step: three passes, three times, warm-started.
pub fn pressure_filter(local: &mut Local) -> TestResult {
    result("kernel_pressure_filter", pressure_filter_checks(local))
}

fn pressure_filter_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let walls = test_walls(W, H);
    local.walls(&walls)?;
    local.mask(W, H)?;
    let fitted = Local::fit_filter(5, 8)?;
    let taps: [f32; 8] = fitted
        .get(..8)
        .and_then(|t| t.try_into().ok())
        .ok_or("fit_filter returned fewer than 8 taps")?;
    let (radius, leak) = (5, 0.98_f32);
    let params = filter_params(radius, leak, &taps);
    let divergence = noisy(Format::R32f, 137, -1.0, 1.0);
    local.texture("div", Format::R32f, &divergence)?;
    local.blank("pa", Format::R32f, W, H)?;
    local.blank("pb", Format::R32f, W, H)?;
    local.blank("res", Format::R32f, W, H)?;
    local.blank("fx", Format::R32f, W, H)?;
    let mut pressure = [Grid::new(W, H, 1), Grid::new(W, H, 1)];
    let names = ["pa", "pb"];
    for step in 0..3_usize {
        let from = step % 2;
        local.run(
            "pressure_filter",
            "residual",
            &["div", names[from], "mask", "res"],
            &params,
        )?;
        local.run(
            "pressure_filter",
            "filter_x",
            &["res", "res", "mask", "fx"],
            &params,
        )?;
        local.run(
            "pressure_filter",
            "filter_y",
            &["fx", names[from], "mask", names[1 - from]],
            &params,
        )?;
        let mut residual = Grid::new(W, H, 1);
        flow::filter_residual(&tile, &divergence, &pressure[from], &walls, &mut residual);
        let mut along_x = Grid::new(W, H, 1);
        flow::filter_x(&tile, &residual, &mut along_x, radius, &taps);
        let mut next = Grid::new(W, H, 1);
        flow::filter_y(
            &tile,
            &along_x,
            &pressure[from],
            &mut next,
            radius,
            leak,
            &taps,
        );
        pressure[1 - from] = next;
    }
    let actual = local.read("pb", Format::R32f, W, H)?;
    let peak = f64::from(fitted.get(8).copied().unwrap_or(f32::NAN));
    Ok(vec![
        Check::grids(
            "error after 3 steps",
            &pressure[1],
            &actual,
            FLOAT_TOLERANCE * 4.0,
        ),
        Check::bound(
            "largest share of a residual one step removes",
            peak,
            1.0 + 1.0e-6,
        ),
    ])
}

/// Projection: the velocity minus the pressure gradient, wall faces at 0.
pub fn project(local: &mut Local) -> TestResult {
    result("kernel_project", project_checks(local))
}

fn project_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let walls = test_walls(W, H);
    let pressure = noisy(Format::R32f, 139, -1.0, 1.0);
    local.walls(&walls)?;
    local.mask(W, H)?;
    local.texture("p", Format::R32f, &pressure)?;
    let mut checks = Vec::new();
    for (version, format, tolerance) in [
        ("full", Format::Rg32f, FLOAT_TOLERANCE),
        ("half", Format::Rg16f, HALF_TOLERANCE * 4.0),
    ] {
        let velocity = noisy(format, 149, -2.0, 2.0);
        local.texture("a", format, &velocity)?;
        local.blank("b", format, W, H)?;
        local.run("project", version, &["a", "p", "mask", "b"], &[])?;
        let actual = local.read("b", format, W, H)?;
        let mut expected = Grid::new(W, H, 2);
        flow::project(&tile, &velocity, &pressure, &walls, &mut expected);
        let expected = expected.map(|v| format.stored(v));
        checks.push(Check::grids(
            &format!("{version} error"),
            &expected,
            &actual,
            tolerance,
        ));
    }
    Ok(checks)
}
