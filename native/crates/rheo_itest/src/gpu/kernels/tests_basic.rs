//! Kernel tests for shift, inject, ripples, fade, the flood pair, the film, and the tile table
//! with an indirect dispatch. Each runs Rheo's kernel on a local device through `RheoGpuLocal`
//! and compares the result with the CPU reference, within the tolerance it states.

use super::grid::{Grid, Tile, noise, test_walls};
use super::harness::{Check, Format, Local, result};
use super::reference::{self, Flood, InjectInto, Ripples, Segment};
use super::{FLOAT_TOLERANCE, HALF_TOLERANCE, UNORM_TOLERANCE};
use crate::gpu::report::TestResult;

/// Cells across and down. Not square, so a swapped axis fails.
pub const W: i32 = 48;
/// Cells down.
pub const H: i32 = 40;

fn salt(channel: usize) -> u32 {
    u32::try_from(channel).unwrap_or(0)
}

/// A grid of noise in `low..high`, as `format` stores it.
pub fn noisy(format: Format, seed: u32, low: f32, high: f32) -> Grid {
    Grid::from_fn(W, H, format.channels(), |x, y, c| {
        low + (high - low) * (0.5 + 0.5 * noise(x, y, seed + salt(c)))
    })
    .map(|v| format.stored(v))
}

/// Copy with an integer offset: exact in every format.
pub fn shift(local: &mut Local) -> TestResult {
    result("kernel_shift", shift_checks(local))
}

fn shift_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let mut checks = Vec::new();
    for (version, format) in [
        ("rg_full", Format::Rg32f),
        ("rgba8", Format::Rgba8),
        ("r_half", Format::R16f),
        ("rgba_full", Format::Rgba32f),
        ("rgba_half", Format::Rgba16f),
        ("rg_half", Format::Rg16f),
        ("r_full", Format::R32f),
    ] {
        let source = noisy(format, 11, 0.0, 1.0);
        local.texture("a", format, &source)?;
        local.blank("b", format, W, H)?;
        local.run(
            "shift",
            version,
            &["a", "b"],
            &[("shift_x", 3.0), ("shift_y", -2.0)],
        )?;
        let actual = local.read("b", format, W, H)?;
        let mut expected = Grid::new(W, H, format.channels());
        reference::shift(&tile, &source, &mut expected, (3, -2));
        checks.push(Check::grids(
            &format!("{version} error"),
            &expected,
            &actual,
            0.0,
        ));
    }
    Ok(checks)
}

fn test_segments() -> Vec<Segment> {
    vec![
        Segment {
            start: (6.3, 7.1),
            end: (30.8, 22.6),
            value: [1.5, -0.75, 0.25, 0.5],
            radius: 2.5,
            tile: 0,
        },
        // A point.
        Segment {
            start: (38.2, 30.4),
            end: (38.2, 30.4),
            value: [-2.0, 1.0, 0.5, 0.25],
            radius: 3.75,
            tile: 0,
        },
        // Another tile's segment: ignored.
        Segment {
            start: (10.0, 30.0),
            end: (20.0, 30.0),
            value: [9.0, 9.0, 9.0, 9.0],
            radius: 4.0,
            tile: 1,
        },
    ]
}

/// The same disturbers at a twentieth of their strength: a run of many steps gathers them in
/// every step, and its values should stay of order 1, where the tolerances are stated.
pub fn gentle_segments() -> Vec<Segment> {
    test_segments()
        .into_iter()
        .map(|segment| Segment {
            value: segment.value.map(|v| v * 0.05),
            ..segment
        })
        .collect()
}

/// Gather splat of line segments into ripples, velocity and a scalar layer.
pub fn inject(local: &mut Local) -> TestResult {
    result("kernel_inject", inject_checks(local))
}

fn inject_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let segments = test_segments();
    local.buffer("segments", &reference::segment_bytes(&segments))?;
    let mut checks = Vec::new();
    for (version, format, into, tolerance) in [
        (
            "ripples_full",
            Format::Rg32f,
            InjectInto::Ripples,
            FLOAT_TOLERANCE,
        ),
        (
            "velocity_full",
            Format::Rg32f,
            InjectInto::Velocity,
            FLOAT_TOLERANCE,
        ),
        (
            "velocity_half",
            Format::Rg16f,
            InjectInto::Velocity,
            HALF_TOLERANCE * 4.0,
        ),
        (
            "ripples_half",
            Format::Rg16f,
            InjectInto::Ripples,
            HALF_TOLERANCE * 4.0,
        ),
        ("scalar", Format::Rgba8, InjectInto::Scalar, UNORM_TOLERANCE),
    ] {
        let source = if format == Format::Rgba8 {
            noisy(format, 23, 0.0, 0.4)
        } else {
            noisy(format, 23, -1.0, 1.0)
        };
        local.texture("a", format, &source)?;
        local.blank("b", format, W, H)?;
        local.run(
            "inject",
            version,
            &["segments", "a", "b"],
            &[("shift_x", -1.0), ("shift_y", 2.0)],
        )?;
        let actual = local.read("b", format, W, H)?;
        let mut expected = Grid::new(W, H, format.channels());
        reference::inject(&tile, 0, &segments, &source, &mut expected, (-1, 2), into);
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

fn ripple_start(format: Format) -> Grid {
    Grid::from_fn(W, H, 2, |x, y, c| {
        let (dx, dy) = (
            f32::from(i16::try_from(x - 20).unwrap_or(0)),
            f32::from(i16::try_from(y - 17).unwrap_or(0)),
        );
        let bump = 1.0 / (1.0 + (dx * dx + dy * dy) / 9.0);
        let value = bump + 0.1 * noise(x, y, 31);
        if c == 0 { value } else { 0.9 * value }
    })
    .map(|v| format.stored(v))
}

/// The shift of step `step` of the ripple runs: the window moves twice.
fn ripple_shift(step: u32) -> (i32, i32) {
    match step {
        4 => (1, 0),
        8 => (0, -1),
        _ => (0, 0),
    }
}

/// What a ripple run works on.
pub struct RippleRun<'a> {
    /// The tiles the passes run over.
    pub tiles: &'a [Tile],
    /// The kernel version.
    pub version: &'a str,
    /// The layer's format.
    pub format: Format,
    /// Steps to run.
    pub steps: u32,
    /// The first state.
    pub start: &'a Grid,
    /// Wall cells.
    pub walls: &'a Grid,
    /// The disturbers of every step.
    pub segments: &'a [Segment],
}

/// Runs the steps on the GPU and on the CPU; returns the CPU's and the GPU's last state.
pub fn ripple_steps(local: &mut Local, run: &RippleRun<'_>) -> Result<(Grid, Grid), String> {
    let RippleRun {
        tiles,
        version,
        format,
        steps,
        start,
        walls,
        segments,
    } = *run;
    let (width, height) = (start.width, start.height);
    local.buffer("segments", &reference::segment_bytes(segments))?;
    local.texture("a", format, start)?;
    local.blank("b", format, width, height)?;
    local.walls(walls)?;
    let mut cpu = [start.clone(), Grid::new(width, height, 2)];
    let names = ["a", "b"];
    for step in 0..steps {
        let from = usize::try_from(step % 2).unwrap_or(0);
        let shift = ripple_shift(step);
        local.run(
            "ripples",
            version,
            &["segments", names[from], "mask", names[1 - from]],
            &[
                ("shift_x", f64::from(shift.0)),
                ("shift_y", f64::from(shift.1)),
                ("courant2", 0.2),
                ("damping", 0.995),
                ("sponge", 8.0),
            ],
        )?;
        let p = Ripples {
            shift,
            courant2: 0.2,
            damping: 0.995,
            sponge: 8,
        };
        let (source, mut target) = (cpu[from].clone(), cpu[1 - from].clone());
        for (index, tile) in (0..).zip(tiles) {
            reference::ripples(tile, index, segments, &source, walls, &mut target, &p);
        }
        cpu[1 - from] = target.map(|v| format.stored(v));
    }
    let last = usize::try_from(steps % 2).unwrap_or(0);
    let actual = local.read(names[last], format, width, height)?;
    Ok((cpu[last].clone(), actual))
}

/// Twelve damped wave steps with walls, a fading band, two window shifts and two disturbers
/// gathered in the same pass.
pub fn ripples(local: &mut Local) -> TestResult {
    result("kernel_ripples", ripples_checks(local))
}

fn ripples_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let walls = test_walls(W, H);
    let mut checks = Vec::new();
    for (version, format, tolerance) in [
        ("full", Format::Rg32f, FLOAT_TOLERANCE),
        ("half", Format::Rg16f, HALF_TOLERANCE * 2.0),
    ] {
        let start = ripple_start(format);
        let segments = gentle_segments();
        let run = RippleRun {
            tiles: &[tile],
            version,
            format,
            steps: 12,
            start: &start,
            walls: &walls,
            segments: &segments,
        };
        let (expected, actual) = ripple_steps(local, &run)?;
        checks.push(Check::grids(
            &format!("{version} error after 12 steps"),
            &expected,
            &actual,
            tolerance,
        ));
    }
    Ok(checks)
}

/// Fade by a fixed amount: faint dye reaches zero (TQ-31).
pub fn fade(local: &mut Local) -> TestResult {
    result("kernel_fade", fade_checks(local))
}

fn fade_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, false);
    local.tiles(&[tile], false)?;
    let mut checks = Vec::new();

    // 8-bit dye: amounts that are not near half a step, so the stored byte is certain.
    let amount = [0.004_f32, 0.003, 0.0, 0.011];
    let source = noisy(Format::Rgba8, 41, 0.0, 1.0);
    local.texture("a", Format::Rgba8, &source)?;
    local.blank("b", Format::Rgba8, W, H)?;
    let params = |shift: (i32, i32), factor: f64, amount: [f32; 4]| {
        vec![
            ("shift_x", f64::from(shift.0)),
            ("shift_y", f64::from(shift.1)),
            ("factor", factor),
            ("amount_r", f64::from(amount[0])),
            ("amount_g", f64::from(amount[1])),
            ("amount_b", f64::from(amount[2])),
            ("amount_a", f64::from(amount[3])),
        ]
    };
    local.run("fade", "rgba8", &["a", "b"], &params((2, 1), 1.0, amount))?;
    let actual = local.read("b", Format::Rgba8, W, H)?;
    let mut expected = Grid::new(W, H, 4);
    reference::fade(&tile, &source, &mut expected, (2, 1), 1.0, amount);
    let expected = expected.map(|v| Format::Rgba8.stored(v));
    checks.push(Check::grids(
        "rgba8 error",
        &expected,
        &actual,
        UNORM_TOLERANCE,
    ));

    // 256 steps of one 8-bit step each: everything is gone, however faint it was.
    let one = [1.02 / 255.0_f32; 4];
    let names = ["a", "b"];
    for step in 0..256_usize {
        local.run(
            "fade",
            "rgba8",
            &[names[step % 2], names[1 - step % 2]],
            &params((0, 0), 1.0, one),
        )?;
    }
    let faded = local.read("a", Format::Rgba8, W, H)?;
    let largest = faded.data.iter().fold(0.0_f32, |m, v| m.max(*v));
    checks.push(Check::bound(
        "largest dye after 256 steps",
        f64::from(largest),
        0.0,
    ));

    // A float layer: a factor and an amount.
    let amount = [0.01_f32, 0.02, 0.0, 0.0];
    let source = noisy(Format::Rg32f, 43, 0.0, 2.0);
    local.texture("a", Format::Rg32f, &source)?;
    local.blank("b", Format::Rg32f, W, H)?;
    local.run(
        "fade",
        "rg_full",
        &["a", "b"],
        &params((0, -3), 0.97, amount),
    )?;
    let actual = local.read("b", Format::Rg32f, W, H)?;
    let mut expected = Grid::new(W, H, 2);
    reference::fade(&tile, &source, &mut expected, (0, -3), 0.97, amount);
    checks.push(Check::grids(
        "rg_full error",
        &expected,
        &actual,
        FLOAT_TOLERANCE,
    ));

    // The same in half floats: values up to 2, so one half step there is twice the tolerance.
    let source = source.map(|v| Format::Rg16f.stored(v));
    local.texture("a", Format::Rg16f, &source)?;
    local.blank("b", Format::Rg16f, W, H)?;
    local.run(
        "fade",
        "rg_half",
        &["a", "b"],
        &params((0, -3), 0.97, amount),
    )?;
    let actual = local.read("b", Format::Rg16f, W, H)?;
    let mut expected = Grid::new(W, H, 2);
    reference::fade(&tile, &source, &mut expected, (0, -3), 0.97, amount);
    let expected = expected.map(|v| Format::Rg16f.stored(v));
    checks.push(Check::grids(
        "rg_half error",
        &expected,
        &actual,
        HALF_TOLERANCE * 2.0,
    ));
    Ok(checks)
}

fn test_ground() -> Grid {
    Grid::from_fn(W, H, 1, |x, y, _| {
        let (fx, fy) = (
            f32::from(i16::try_from(x).unwrap_or(0)),
            f32::from(i16::try_from(y).unwrap_or(0)),
        );
        0.012 * fx + 0.006 * fy + 0.03 * noise(x, y, 53)
    })
}

/// Virtual-pipe shallow water: 24 steps in a closed tile keep the volume.
pub fn flood(local: &mut Local) -> TestResult {
    result("kernel_flood", flood_checks(local))
}

fn flood_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, true);
    local.tiles(&[tile], false)?;
    let walls = test_walls(W, H);
    let ground = test_ground();
    let mut depth = Grid::from_fn(W, H, 1, |x, y, _| {
        let pool = (8..22).contains(&x) && (8..30).contains(&y);
        let wet = tile.solved(&walls, (x, y));
        if pool && wet {
            0.4 + 0.1 * noise(x, y, 59)
        } else {
            0.0
        }
    });
    let before = depth.sum(0);
    local.texture("depth", Format::R32f, &depth)?;
    local.texture("ground", Format::R32f, &ground)?;
    local.walls(&walls)?;
    local.blank("fa", Format::Rgba32f, W, H)?;
    local.blank("fb", Format::Rgba32f, W, H)?;
    let p = Flood {
        gain: 0.2,
        friction: 0.98,
        dry: 0.001,
    };
    let mut flux = [Grid::new(W, H, 4), Grid::new(W, H, 4)];
    let names = ["fa", "fb"];
    for step in 0..24_usize {
        let from = step % 2;
        local.run(
            "flood_flux",
            "",
            &["depth", "ground", "mask", names[from], names[1 - from]],
            &[("gain", 0.2), ("friction", 0.98), ("dry", 0.001)],
        )?;
        local.run("flood_depth", "", &[names[1 - from], "mask", "depth"], &[])?;
        let (source, mut target) = (flux[from].clone(), flux[1 - from].clone());
        reference::flood_flux(&tile, &depth, &ground, &walls, &source, &mut target, &p);
        reference::flood_depth(&tile, &target, &walls, &mut depth);
        flux[1 - from] = target;
    }
    let actual = local.read("depth", Format::R32f, W, H)?;
    let actual_flux = local.read("fa", Format::Rgba32f, W, H)?;
    let lowest = actual.data.iter().fold(0.0_f32, |m, v| m.min(*v));
    Ok(vec![
        Check::grids(
            "depth error after 24 steps",
            &depth,
            &actual,
            FLOAT_TOLERANCE,
        ),
        Check::grids("flux error", &flux[0], &actual_flux, FLOAT_TOLERANCE),
        Check::bound(
            "volume change (share)",
            ((actual.sum(0) - before) / before).abs(),
            1.0e-5,
        ),
        Check::bound("depth below zero", f64::from(-lowest), 0.0),
    ])
}

/// Thin-film spreading: 24 steps keep the volume and stay at or above zero.
pub fn film(local: &mut Local) -> TestResult {
    result("kernel_film", film_checks(local))
}

fn film_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tile = Tile::whole(W, H, true);
    local.tiles(&[tile], false)?;
    let walls = test_walls(W, H);
    let ground = test_ground();
    local.texture("ground", Format::R32f, &ground)?;
    local.walls(&walls)?;
    let mut checks = Vec::new();
    for (version, format, steps, tolerance) in [
        ("full", Format::R32f, 24_usize, FLOAT_TOLERANCE),
        ("half", Format::R16f, 6, HALF_TOLERANCE),
    ] {
        let start = Grid::from_fn(W, H, 1, |x, y, _| {
            let blob = (26..40).contains(&x) && (10..28).contains(&y);
            if blob && tile.solved(&walls, (x, y)) {
                0.6 + 0.3 * noise(x, y, 61)
            } else {
                0.0
            }
        })
        .map(|v| format.stored(v));
        let before = start.sum(0);
        local.texture("a", format, &start)?;
        local.blank("b", format, W, H)?;
        let mut cpu = [start, Grid::new(W, H, 1)];
        let names = ["a", "b"];
        for step in 0..steps {
            let from = step % 2;
            local.run(
                "film",
                version,
                &[names[from], "ground", "mask", names[1 - from]],
                &[("shift_x", 0.0), ("shift_y", 0.0), ("rate", 0.3)],
            )?;
            let (source, mut target) = (cpu[from].clone(), cpu[1 - from].clone());
            reference::film(&tile, &source, &ground, &walls, &mut target, (0, 0), 0.3);
            cpu[1 - from] = target.map(|v| format.stored(v));
        }
        let last = steps % 2;
        let actual = local.read(names[last], format, W, H)?;
        checks.push(Check::grids(
            &format!("{version} error after {steps} steps"),
            &cpu[last],
            &actual,
            tolerance,
        ));
        if format == Format::R32f {
            let change = ((actual.sum(0) - before) / before).abs();
            checks.push(Check::bound("volume change (share)", change, 1.0e-5));
            let lowest = actual.data.iter().fold(0.0_f32, |m, v| m.min(*v));
            checks.push(Check::bound("height below zero", f64::from(-lowest), 0.0));
        }
    }
    Ok(checks)
}
