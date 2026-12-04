//! Kernels on an atlas (spec §5.6): several tiles in one texture, run by indirect dispatches.
//! - Ripples over two tiles of different sizes.
//! - The pressure path over two tiles of odd sizes, one at an odd origin, one open and one
//!   closed: the cell mask, divergence, eight red-black iterations (checkerboard dispatches with
//!   a partial last group), projection and the filter step's residual, each against the
//!   wall-based CPU reference of each tile.

use super::grid::{Grid, Tile, noise};
use super::harness::{Check, Format, Local, result};
use super::reference_flow as flow;
use super::tests_basic::{RippleRun, gentle_segments, ripple_steps};
use super::{FLOAT_TOLERANCE, HALF_TOLERANCE};
use crate::gpu::report::TestResult;

/// The atlas texture.
const WIDTH: i32 = 112;
const HEIGHT: i32 = 64;

/// The pressure passes over two ragged tiles.
pub fn pressure(local: &mut Local) -> TestResult {
    result("kernel_pressure_atlas", checks(local))
}

fn noisy(channels: usize, seed: u32, scale: f32) -> Grid {
    Grid::from_fn(WIDTH, HEIGHT, channels, |x, y, c| {
        scale * noise(x, y, seed + u32::try_from(c).unwrap_or(0))
    })
}

/// The CPU reference of the pressure path: divergence, pressure after eight iterations, the
/// projected velocity and the residual.
fn reference(
    tiles: &[Tile],
    velocity: &Grid,
    walls: &Grid,
    start: &Grid,
) -> (Grid, Grid, Grid, Grid) {
    let mut divergence = Grid::new(WIDTH, HEIGHT, 1);
    let mut pressure = start.clone();
    let mut projected = Grid::new(WIDTH, HEIGHT, 2);
    let mut residual = Grid::new(WIDTH, HEIGHT, 1);
    for tile in tiles {
        flow::divergence(tile, velocity, walls, &mut divergence);
        for _ in 0..8 {
            for parity in [0, 1] {
                flow::pressure_rb(tile, &divergence, walls, &mut pressure, parity, 1.6);
            }
        }
        flow::project(tile, velocity, &pressure, walls, &mut projected);
        flow::filter_residual(tile, &divergence, &pressure, walls, &mut residual);
    }
    (divergence, pressure, projected, residual)
}

fn checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let tiles = [
        Tile {
            origin: (0, 0),
            size: (45, 39),
            closed: false,
        },
        Tile {
            origin: (66, 9),
            size: (37, 45),
            closed: true,
        },
    ];
    // Walls inside both tiles, some next to an edge, and one between the tiles that neither
    // may see.
    let walls = Grid::from_fn(WIDTH, HEIGHT, 1, |x, y, _| {
        let first = (x == 20 && (5..30).contains(&y)) || (x, y) == (43, 12) || (x, y) == (1, 37);
        let second = (y == 30 && (70..95).contains(&x)) || (x, y) == (67, 10);
        let between = (x, y) == (50, 20);
        if first || second || between { 1.0 } else { 0.0 }
    });
    local.tiles(&tiles, true)?;
    local.walls(&walls)?;
    let velocity = noisy(2, 211, 2.0);
    let start = noisy(1, 223, 0.5);
    local.texture("velocity", Format::Rg32f, &velocity)?;
    local.blank("div", Format::R32f, WIDTH, HEIGHT)?;
    local.texture("p", Format::R32f, &start)?;
    local.blank("res", Format::R32f, WIDTH, HEIGHT)?;
    local.blank("out", Format::Rg32f, WIDTH, HEIGHT)?;
    local.blank("out_half", Format::Rg16f, WIDTH, HEIGHT)?;

    local.run("divergence", "", &["velocity", "mask", "div"], &[])?;
    for _ in 0..8 {
        for parity in [0.0, 1.0] {
            let params = [("parity", parity), ("omega", 1.6)];
            local.run("pressure_rb", "", &["div", "mask", "p"], &params)?;
        }
    }
    local.run("project", "full", &["velocity", "p", "mask", "out"], &[])?;
    local.run(
        "project",
        "half",
        &["velocity", "p", "mask", "out_half"],
        &[],
    )?;
    let filter = super::tests_flow::filter_params(1, 0.98, &[0.0; 8]);
    local.run(
        "pressure_filter",
        "residual",
        &["div", "p", "mask", "res"],
        &filter,
    )?;

    let (divergence, pressure, projected, residual) = reference(&tiles, &velocity, &walls, &start);
    let half = projected.clone().map(|v| Format::Rg16f.stored(v));
    // Texels outside both tiles keep the pressure they started with.
    let mut outside = 0.0_f32;
    let actual = local.read("p", Format::R32f, WIDTH, HEIGHT)?;
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let inside = tiles
                .iter()
                .any(|t| t.contains((x - t.origin.0, y - t.origin.1)));
            if !inside {
                outside = outside.max((actual.texel(x, y)[0] - start.texel(x, y)[0]).abs());
            }
        }
    }
    Ok(vec![
        Check::grids(
            "divergence error",
            &divergence,
            &local.read("div", Format::R32f, WIDTH, HEIGHT)?,
            FLOAT_TOLERANCE,
        ),
        Check::grids(
            "pressure error after 8 iterations",
            &pressure,
            &actual,
            FLOAT_TOLERANCE * 4.0,
        ),
        Check::grids(
            "projection error",
            &projected,
            &local.read("out", Format::Rg32f, WIDTH, HEIGHT)?,
            FLOAT_TOLERANCE * 4.0,
        ),
        Check::grids(
            "projection error, half floats",
            &half,
            &local.read("out_half", Format::Rg16f, WIDTH, HEIGHT)?,
            HALF_TOLERANCE * 4.0,
        ),
        Check::grids(
            "residual error",
            &residual,
            &local.read("res", Format::R32f, WIDTH, HEIGHT)?,
            FLOAT_TOLERANCE * 4.0,
        ),
        Check::bound(
            "pressure changed outside the tiles",
            f64::from(outside),
            0.0,
        ),
    ])
}

/// Two tiles of different sizes in one atlas, run by one indirect dispatch (spec §5.6): each
/// tile matches its reference, the indirect and the direct dispatch agree, and texels outside
/// the tiles are never written.
pub fn tiles(local: &mut Local) -> TestResult {
    result("kernel_tiles_indirect", tiles_checks(local))
}

fn tiles_checks(local: &mut Local) -> Result<Vec<Check>, String> {
    let (width, height) = (96, 64);
    let tiles = [
        Tile {
            origin: (0, 0),
            size: (64, 64),
            closed: true,
        },
        Tile {
            origin: (66, 9),
            size: (24, 40),
            closed: true,
        },
    ];
    let format = Format::Rg32f;
    let start = Grid::from_fn(width, height, 2, |x, y, c| {
        noise(x, y, 71 + u32::try_from(c).unwrap_or(0))
    });
    let walls = Grid::from_fn(width, height, 1, |x, y, _| {
        if (x, y) == (30, 30) || (x, y) == (75, 20) {
            1.0
        } else {
            0.0
        }
    });
    let mut results = Vec::new();
    for indirect in [true, false] {
        local.tiles(&tiles, indirect)?;
        let run = RippleRun {
            tiles: &tiles,
            version: "full",
            format,
            steps: 6,
            start: &start,
            walls: &walls,
            // One disturber in each tile.
            segments: &gentle_segments(),
        };
        results.push(ripple_steps(local, &run)?);
    }
    let (expected, by_indirect) = &results[0];
    let (_, by_direct) = &results[1];
    // Texels outside both tiles: the first source keeps its noise, the other texture stays 0.
    let outside = |grid: &Grid| {
        let mut worst = 0.0_f32;
        for y in 0..height {
            for x in 0..width {
                let inside = tiles
                    .iter()
                    .any(|t| t.contains((x - t.origin.0, y - t.origin.1)));
                if !inside {
                    let (got, want) = (grid.texel(x, y), start.texel(x, y));
                    worst = worst
                        .max((got[0] - want[0]).abs())
                        .max((got[1] - want[1]).abs());
                }
            }
        }
        worst
    };
    Ok(vec![
        Check::grids(
            "indirect dispatch, error after 6 steps",
            expected,
            by_indirect,
            FLOAT_TOLERANCE,
        ),
        Check::grids("indirect against direct", by_direct, by_indirect, 0.0),
        Check::bound(
            "change outside the tiles",
            f64::from(outside(by_indirect)),
            0.0,
        ),
    ])
}
