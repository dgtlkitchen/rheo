//! CPU references of the flow kernels: advection, the `MacCormack` correction, divergence, both
//! pressure steps and projection. Each mirrors its kernel term by term, in `f32`.

use super::grid::{Cell, Grid, NEIGHBOURS, Tile, at, float, whole};
use super::reference::{Segment, gather};

fn add(a: Cell, b: Cell) -> Cell {
    (a.0 + b.0, a.1 + b.1)
}

fn moved(position: (f32, f32), by: Cell) -> (f32, f32) {
    (position.0 + float(by.0), position.1 + float(by.1))
}

fn cell_of(position: (f32, f32)) -> Cell {
    (whole(position.0), whole(position.1))
}

/// The `Params` of `advect.glsl` and `maccormack.glsl`.
#[derive(Clone, Copy, Debug)]
pub struct Advect {
    /// The window's shift.
    pub shift: Cell,
    /// Time step over cell size.
    pub dt_over_dx: f32,
    /// Kept of the velocity per step.
    pub damping: f32,
    /// Downhill pull; 0 is off.
    pub downhill: f32,
    /// The shift of the dye the downhill pull reads.
    pub density_shift: Cell,
    /// Scalar versions: kept of the layer per step.
    pub fade_factor: f32,
    /// Scalar versions: taken off each channel per step.
    pub fade: [f32; 4],
}

impl Advect {
    /// No shift, no force, no damping, no fade.
    pub fn plain(dt_over_dx: f32) -> Self {
        Self {
            shift: (0, 0),
            dt_over_dx,
            damping: 1.0,
            downhill: 0.0,
            density_shift: (0, 0),
            fade_factor: 1.0,
            fade: [0.0; 4],
        }
    }
}

/// The textures the velocity passes read besides the velocity.
pub struct Scene<'a> {
    /// Wall cells.
    pub walls: &'a Grid,
    /// Ground height, in metres.
    pub ground: &'a Grid,
    /// Last step's dye; its alpha is the amount.
    pub density: &'a Grid,
    /// The step's disturbers.
    pub segments: &'a [Segment],
    /// The tile whose segments count.
    pub tile_index: i32,
}

/// `rheo_downhill`.
#[expect(
    clippy::manual_midpoint,
    reason = "mirrors the kernel's 0.5 * (a + b) term by term"
)]
fn downhill(tile: &Tile, scene: &Scene<'_>, cell: Cell, axis: Cell, p: &Advect) -> f32 {
    let lower = (cell.0 - axis.0, cell.1 - axis.1);
    if p.downhill == 0.0 || !tile.contains(lower) || !tile.contains(cell) {
        return 0.0;
    }
    let amount = 0.5
        * (tile.fetch(scene.density, add(cell, p.density_shift))[3]
            + tile.fetch(scene.density, add(lower, p.density_shift))[3]);
    let rise = tile.fetch(scene.ground, cell)[0] - tile.fetch(scene.ground, lower)[0];
    -p.downhill * amount * rise
}

/// `advect.glsl`, the `velocity_*` versions.
pub fn advect_velocity(
    tile: &Tile,
    source: &Grid,
    scene: &Scene<'_>,
    target: &mut Grid,
    p: &Advect,
) {
    for cell in tile.cells() {
        let mut flow = [0.0_f32; 4];
        if !tile.wall_face_x(scene.walls, cell) {
            let here = at(cell, 0.0, 0.5);
            let carried = tile.velocity(source, moved(here, p.shift));
            let back = (
                here.0 - carried.0 * p.dt_over_dx,
                here.1 - carried.1 * p.dt_over_dx,
            );
            flow[0] = if tile.wall(scene.walls, cell_of(back)) {
                carried.0
            } else {
                tile.velocity_x(source, moved(back, p.shift))
            };
            flow[0] += downhill(tile, scene, cell, (1, 0), p);
            flow[0] = flow[0] * p.damping + gather(scene.segments, scene.tile_index, here)[0];
        }
        if !tile.wall_face_y(scene.walls, cell) {
            let here = at(cell, 0.5, 0.0);
            let carried = tile.velocity(source, moved(here, p.shift));
            let back = (
                here.0 - carried.0 * p.dt_over_dx,
                here.1 - carried.1 * p.dt_over_dx,
            );
            flow[1] = if tile.wall(scene.walls, cell_of(back)) {
                carried.1
            } else {
                tile.velocity_y(source, moved(back, p.shift))
            };
            flow[1] += downhill(tile, scene, cell, (0, 1), p);
            flow[1] = flow[1] * p.damping + gather(scene.segments, scene.tile_index, here)[1];
        }
        tile.store(target, cell, flow);
    }
}

/// `advect.glsl`, the `scalar_*` versions: carried by `velocity`, fed by the segments, faded.
pub fn advect_scalar(
    tile: &Tile,
    source: &Grid,
    velocity: &Grid,
    scene: &Scene<'_>,
    target: &mut Grid,
    p: &Advect,
) {
    for cell in tile.cells() {
        let mut value = [0.0; 4];
        if !tile.wall(scene.walls, cell) {
            let here = at(cell, 0.5, 0.5);
            let flow = tile.velocity(velocity, here);
            let back = (
                here.0 - flow.0 * p.dt_over_dx,
                here.1 - flow.1 * p.dt_over_dx,
            );
            let from = if tile.wall(scene.walls, cell_of(back)) {
                here
            } else {
                back
            };
            let carried = tile.bilinear(source, moved(from, p.shift));
            let gathered = gather(scene.segments, scene.tile_index, here);
            for channel in 0..4 {
                let fed = carried[channel] + gathered[channel];
                value[channel] = (fed * p.fade_factor - p.fade[channel]).max(0.0);
            }
        }
        tile.store(target, cell, value);
    }
}

/// `range_x` and `range_y` of `maccormack.glsl`: the smallest and largest of the four texels
/// around a texel-space position, in one channel.
fn range(tile: &Tile, source: &Grid, position: (f32, f32), channel: usize) -> (f32, f32) {
    let i = cell_of((position.0 - 0.5, position.1 - 0.5));
    let low = [
        tile.fetch(source, i)[channel],
        tile.fetch(source, (i.0 + 1, i.1))[channel],
    ];
    let high = [
        tile.fetch(source, (i.0, i.1 + 1))[channel],
        tile.fetch(source, (i.0 + 1, i.1 + 1))[channel],
    ];
    (
        low[0].min(low[1]).min(high[0].min(high[1])),
        low[0].max(low[1]).max(high[0].max(high[1])),
    )
}

/// `maccormack.glsl`. `advected` is the output of [`advect_velocity`] with no force or damping.
pub fn maccormack(
    tile: &Tile,
    source: &Grid,
    advected: &Grid,
    scene: &Scene<'_>,
    target: &mut Grid,
    p: &Advect,
) {
    for cell in tile.cells() {
        let first = tile.fetch(advected, cell);
        let mut flow = [0.0_f32; 4];
        if !tile.wall_face_x(scene.walls, cell) {
            let here = at(cell, 0.0, 0.5);
            let carried = tile.velocity(source, moved(here, p.shift));
            let step = (carried.0 * p.dt_over_dx, carried.1 * p.dt_over_dx);
            let back = (here.0 - step.0, here.1 - step.1);
            let ahead = (here.0 + step.0, here.1 + step.1);
            flow[0] = first[0];
            if !tile.wall(scene.walls, cell_of(back)) && !tile.wall(scene.walls, cell_of(ahead)) {
                let returned = tile.velocity_x(advected, ahead);
                let shifted = moved(back, p.shift);
                let (low, high) = range(tile, source, (shifted.0 + 0.5, shifted.1), 0);
                flow[0] = (first[0] + 0.5 * (carried.0 - returned)).max(low).min(high);
            }
            flow[0] += downhill(tile, scene, cell, (1, 0), p);
            flow[0] = flow[0] * p.damping + gather(scene.segments, scene.tile_index, here)[0];
        }
        if !tile.wall_face_y(scene.walls, cell) {
            let here = at(cell, 0.5, 0.0);
            let carried = tile.velocity(source, moved(here, p.shift));
            let step = (carried.0 * p.dt_over_dx, carried.1 * p.dt_over_dx);
            let back = (here.0 - step.0, here.1 - step.1);
            let ahead = (here.0 + step.0, here.1 + step.1);
            flow[1] = first[1];
            if !tile.wall(scene.walls, cell_of(back)) && !tile.wall(scene.walls, cell_of(ahead)) {
                let returned = tile.velocity_y(advected, ahead);
                let shifted = moved(back, p.shift);
                let (low, high) = range(tile, source, (shifted.0, shifted.1 + 0.5), 1);
                flow[1] = (first[1] + 0.5 * (carried.1 - returned)).max(low).min(high);
            }
            flow[1] += downhill(tile, scene, cell, (0, 1), p);
            flow[1] = flow[1] * p.damping + gather(scene.segments, scene.tile_index, here)[1];
        }
        tile.store(target, cell, flow);
    }
}

fn face_x(tile: &Tile, velocity: &Grid, walls: &Grid, cell: Cell) -> f32 {
    if tile.wall_face_x(walls, cell) {
        0.0
    } else {
        tile.fetch(velocity, cell)[0]
    }
}

fn face_y(tile: &Tile, velocity: &Grid, walls: &Grid, cell: Cell) -> f32 {
    if tile.wall_face_y(walls, cell) {
        0.0
    } else {
        tile.fetch(velocity, cell)[1]
    }
}

/// `divergence.glsl`.
pub fn divergence(tile: &Tile, velocity: &Grid, walls: &Grid, target: &mut Grid) {
    for cell in tile.cells() {
        let mut value = 0.0;
        if tile.solved(walls, cell) {
            value = face_x(tile, velocity, walls, (cell.0 + 1, cell.1))
                - face_x(tile, velocity, walls, cell)
                + face_y(tile, velocity, walls, (cell.0, cell.1 + 1))
                - face_y(tile, velocity, walls, cell);
        }
        tile.store(target, cell, [value, 0.0, 0.0, 0.0]);
    }
}

/// `pressure_rb.glsl`: one half sweep, in place.
pub fn pressure_rb(
    tile: &Tile,
    divergence: &Grid,
    walls: &Grid,
    pressure: &mut Grid,
    parity: i32,
    omega: f32,
) {
    for cell in tile.cells() {
        if (cell.0 + cell.1) & 1 != parity {
            continue;
        }
        if !tile.solved(walls, cell) {
            tile.store(pressure, cell, [0.0; 4]);
            continue;
        }
        let mut sum = 0.0;
        let mut open = 0;
        for offset in NEIGHBOURS {
            let neighbour = add(cell, offset);
            if tile.wall(walls, neighbour) {
                continue;
            }
            open += 1;
            if !tile.outside(neighbour) {
                sum += tile.fetch(pressure, neighbour)[0];
            }
        }
        let old = tile.fetch(pressure, cell)[0];
        let solved = if open > 0 {
            (sum - tile.fetch(divergence, cell)[0]) / float(open)
        } else {
            0.0
        };
        tile.store(
            pressure,
            cell,
            [old + omega * (solved - old), 0.0, 0.0, 0.0],
        );
    }
}

fn pressure_at(tile: &Tile, pressure: &Grid, cell: Cell) -> f32 {
    if tile.outside(cell) {
        0.0
    } else {
        tile.fetch(pressure, cell)[0]
    }
}

/// `pressure_filter.glsl`, the `residual` version.
pub fn filter_residual(
    tile: &Tile,
    divergence: &Grid,
    pressure: &Grid,
    walls: &Grid,
    target: &mut Grid,
) {
    for cell in tile.cells() {
        let mut value = 0.0;
        if tile.solved(walls, cell) {
            let here = pressure_at(tile, pressure, cell);
            let mut laplacian = 0.0;
            for offset in NEIGHBOURS {
                let neighbour = add(cell, offset);
                if !tile.wall(walls, neighbour) {
                    laplacian += pressure_at(tile, pressure, neighbour) - here;
                }
            }
            value = tile.fetch(divergence, cell)[0] - laplacian;
        }
        tile.store(target, cell, [value, 0.0, 0.0, 0.0]);
    }
}

fn filtered(
    tile: &Tile,
    first: &Grid,
    cell: Cell,
    axis: Cell,
    radius: i32,
    taps: &[f32; 8],
) -> f32 {
    let mut sum = taps[0] * tile.fetch(first, cell)[0];
    for k in 1..=radius {
        let tap = taps[usize::try_from(k).unwrap_or(0)];
        let ahead = (cell.0 + axis.0 * k, cell.1 + axis.1 * k);
        let behind = (cell.0 - axis.0 * k, cell.1 - axis.1 * k);
        sum += tap * (tile.fetch(first, ahead)[0] + tile.fetch(first, behind)[0]);
    }
    sum
}

/// `pressure_filter.glsl`, the `filter_x` version.
pub fn filter_x(tile: &Tile, residual: &Grid, target: &mut Grid, radius: i32, taps: &[f32; 8]) {
    for cell in tile.cells() {
        let value = filtered(tile, residual, cell, (1, 0), radius, taps);
        tile.store(target, cell, [value, 0.0, 0.0, 0.0]);
    }
}

/// `pressure_filter.glsl`, the `filter_y` version.
pub fn filter_y(
    tile: &Tile,
    along_x: &Grid,
    pressure: &Grid,
    target: &mut Grid,
    radius: i32,
    leak: f32,
    taps: &[f32; 8],
) {
    for cell in tile.cells() {
        let mut value = 0.0;
        if !tile.outside(cell) {
            value = leak * tile.fetch(pressure, cell)[0]
                - filtered(tile, along_x, cell, (0, 1), radius, taps);
        }
        tile.store(target, cell, [value, 0.0, 0.0, 0.0]);
    }
}

/// `project.glsl`.
pub fn project(tile: &Tile, velocity: &Grid, pressure: &Grid, walls: &Grid, target: &mut Grid) {
    for cell in tile.cells() {
        let mut flow = tile.fetch(velocity, cell);
        let here = pressure_at(tile, pressure, cell);
        flow[0] = if tile.wall_face_x(walls, cell) {
            0.0
        } else {
            flow[0] - (here - pressure_at(tile, pressure, (cell.0 - 1, cell.1)))
        };
        flow[1] = if tile.wall_face_y(walls, cell) {
            0.0
        } else {
            flow[1] - (here - pressure_at(tile, pressure, (cell.0, cell.1 - 1)))
        };
        flow[2] = 0.0;
        flow[3] = 0.0;
        tile.store(target, cell, flow);
    }
}

/// The root mean square and the largest absolute value of the divergence over the solved cells.
pub fn divergence_left(tile: &Tile, velocity: &Grid, walls: &Grid) -> (f64, f64) {
    let mut field = Grid::new(velocity.width, velocity.height, 1);
    divergence(tile, velocity, walls, &mut field);
    let mut squares = 0.0_f64;
    let mut largest = 0.0_f64;
    let mut count = 0_u32;
    for cell in tile.cells().filter(|c| tile.solved(walls, *c)) {
        let value = f64::from(tile.fetch(&field, cell)[0]);
        squares += value * value;
        largest = largest.max(value.abs());
        count += 1;
    }
    ((squares / f64::from(count.max(1))).sqrt(), largest)
}
