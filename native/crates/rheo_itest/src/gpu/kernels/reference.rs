//! CPU references of the kernels that do not move the flow: shift, inject, ripples, fade, the
//! flood pair and the film. Each mirrors its kernel in `addons/rheo/shaders/compute/` term by
//! term, in `f32`, so a test's tolerance only has to cover how a GPU fuses or orders float
//! operations.

use super::grid::{Cell, Grid, NEIGHBOURS, Tile, at, float};

fn add(a: Cell, b: Cell) -> Cell {
    (a.0 + b.0, a.1 + b.1)
}

/// `shift.glsl`.
pub fn shift(tile: &Tile, source: &Grid, target: &mut Grid, by: Cell) {
    for cell in tile.cells() {
        tile.store(target, cell, tile.fetch(source, add(cell, by)));
    }
}

/// `RheoSegment`.
#[derive(Clone, Copy, Debug)]
pub struct Segment {
    /// Start, in cells of the segment's tile.
    pub start: (f32, f32),
    /// End.
    pub end: (f32, f32),
    /// What a cell on the segment gains.
    pub value: [f32; 4],
    /// Where the weight reaches 0, in cells.
    pub radius: f32,
    /// The tile the segment belongs to.
    pub tile: i32,
}

/// The bytes of the `RheoSegments` buffer.
pub fn segment_bytes(segments: &[Segment]) -> Vec<u8> {
    let count = i32::try_from(segments.len()).unwrap_or(0);
    let mut bytes = Vec::new();
    for word in [count, 0, 0, 0] {
        bytes.extend(word.to_le_bytes());
    }
    for s in segments {
        for value in [s.start.0, s.start.1, s.end.0, s.end.1] {
            bytes.extend(value.to_le_bytes());
        }
        for value in s.value {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(s.radius.to_le_bytes());
        for word in [s.tile, 0, 0] {
            bytes.extend(word.to_le_bytes());
        }
    }
    bytes
}

fn segment_weight(position: (f32, f32), segment: &Segment) -> f32 {
    let along = (
        segment.end.0 - segment.start.0,
        segment.end.1 - segment.start.1,
    );
    let length2 = along.0 * along.0 + along.1 * along.1;
    let s = if length2 > 0.0 {
        let dot =
            (position.0 - segment.start.0) * along.0 + (position.1 - segment.start.1) * along.1;
        (dot / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let d = (
        position.0 - (segment.start.0 + along.0 * s),
        position.1 - (segment.start.1 + along.1 * s),
    );
    let q = 1.0 - (d.0 * d.0 + d.1 * d.1) / (segment.radius * segment.radius);
    if q > 0.0 { q * q } else { 0.0 }
}

/// `rheo_gather`: what the segments of a tile add at a position.
pub fn gather(segments: &[Segment], tile_index: i32, position: (f32, f32)) -> [f32; 4] {
    let mut sum = [0.0_f32; 4];
    for segment in segments.iter().filter(|s| s.tile == tile_index) {
        let weight = segment_weight(position, segment);
        for (total, value) in sum.iter_mut().zip(segment.value) {
            *total += weight * value;
        }
    }
    sum
}

/// What `inject.glsl` writes to: its version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InjectInto {
    /// `ripples_*`: the height at the cell centre.
    Ripples,
    /// `velocity_*`: each component on its face.
    Velocity,
    /// `scalar`: all four channels at the cell centre, kept in 0..1.
    Scalar,
}

/// `inject.glsl`.
pub fn inject(
    tile: &Tile,
    tile_index: i32,
    segments: &[Segment],
    source: &Grid,
    target: &mut Grid,
    by: Cell,
    into: InjectInto,
) {
    for cell in tile.cells() {
        let mut value = tile.fetch(source, add(cell, by));
        match into {
            InjectInto::Velocity => {
                value[0] += gather(segments, tile_index, at(cell, 0.0, 0.5))[0];
                value[1] += gather(segments, tile_index, at(cell, 0.5, 0.0))[1];
            }
            InjectInto::Ripples => {
                value[0] += gather(segments, tile_index, at(cell, 0.5, 0.5))[0];
            }
            InjectInto::Scalar => {
                let gathered = gather(segments, tile_index, at(cell, 0.5, 0.5));
                for (v, add) in value.iter_mut().zip(gathered) {
                    *v += add;
                }
                value = value.map(|v| v.clamp(0.0, 1.0));
            }
        }
        tile.store(target, cell, value);
    }
}

/// The `Params` of `ripples.glsl`.
#[derive(Clone, Copy, Debug)]
pub struct Ripples {
    /// The window's shift.
    pub shift: Cell,
    /// (wave speed × time step / cell size)².
    pub courant2: f32,
    /// Kept per step.
    pub damping: f32,
    /// The fading band, in cells.
    pub sponge: i32,
}

/// `ripples.glsl`. `segments` are the step's disturbers of tile `tile_index`.
pub fn ripples(
    tile: &Tile,
    tile_index: i32,
    segments: &[Segment],
    source: &Grid,
    walls: &Grid,
    target: &mut Grid,
    p: &Ripples,
) {
    for cell in tile.cells() {
        if tile.wall(walls, cell) {
            tile.store(target, cell, [0.0; 4]);
            continue;
        }
        let here = tile.fetch(source, add(cell, p.shift));
        let mut sum = 0.0;
        for offset in NEIGHBOURS {
            let neighbour = add(cell, offset);
            sum += if tile.wall(walls, neighbour) {
                here[0]
            } else {
                tile.fetch(source, add(neighbour, p.shift))[0]
            };
        }
        let courant2 = p.courant2.min(0.25);
        let mut next = p.damping * (2.0 * here[0] - here[1] + courant2 * (sum - 4.0 * here[0]));
        next += gather(segments, tile_index, at(cell, 0.5, 0.5))[0];
        if p.sponge > 0 {
            let to_edge = cell
                .0
                .min(cell.1)
                .min((tile.size.0 - 1 - cell.0).min(tile.size.1 - 1 - cell.1));
            let inside = (float(to_edge) / float(p.sponge)).min(1.0);
            next *= 1.0 - 0.5 * (1.0 - inside) * (1.0 - inside);
        }
        tile.store(target, cell, [next, here[0], 0.0, 0.0]);
    }
}

/// `fade.glsl`.
pub fn fade(
    tile: &Tile,
    source: &Grid,
    target: &mut Grid,
    by: Cell,
    factor: f32,
    amount: [f32; 4],
) {
    for cell in tile.cells() {
        let value = tile.fetch(source, add(cell, by));
        let mut out = [0.0; 4];
        for channel in 0..4 {
            out[channel] = (value[channel] * factor - amount[channel]).max(0.0);
        }
        tile.store(target, cell, out);
    }
}

/// The `Params` of `flood_flux.glsl`.
#[derive(Clone, Copy, Debug)]
pub struct Flood {
    /// Gravity × time step² / cell size².
    pub gain: f32,
    /// Kept of the last flow.
    pub friction: f32,
    /// The dry threshold, in metres.
    pub dry: f32,
}

/// `flood_flux.glsl`.
pub fn flood_flux(
    tile: &Tile,
    depth: &Grid,
    ground: &Grid,
    walls: &Grid,
    source: &Grid,
    target: &mut Grid,
    p: &Flood,
) {
    for cell in tile.cells() {
        let mut flow = [0.0_f32; 4];
        let water = tile.fetch(depth, cell)[0];
        if tile.solved(walls, cell) && water >= p.dry {
            let surface = tile.fetch(ground, cell)[0] + water;
            let last = tile.fetch(source, cell);
            for (channel, offset) in NEIGHBOURS.into_iter().enumerate() {
                let neighbour = add(cell, offset);
                flow[channel] = if tile.wall(walls, neighbour) {
                    0.0
                } else {
                    let other = if tile.outside(neighbour) {
                        surface - water
                    } else {
                        tile.fetch(ground, neighbour)[0] + tile.fetch(depth, neighbour)[0]
                    };
                    (p.friction * last[channel] + p.gain * (surface - other)).max(0.0)
                };
            }
            let total = flow[0] + flow[1] + flow[2] + flow[3];
            if total > water {
                let scale = water / total;
                flow = flow.map(|f| f * scale);
            }
        }
        tile.store(target, cell, flow);
    }
}

/// `flood_depth.glsl`, in place.
pub fn flood_depth(tile: &Tile, flux: &Grid, walls: &Grid, depth: &mut Grid) {
    for cell in tile.cells() {
        if !tile.solved(walls, cell) {
            tile.store(depth, cell, [0.0; 4]);
            continue;
        }
        let out = tile.fetch(flux, cell);
        let inflow = tile.fetch(flux, (cell.0 - 1, cell.1))[1]
            + tile.fetch(flux, (cell.0 + 1, cell.1))[0]
            + tile.fetch(flux, (cell.0, cell.1 - 1))[3]
            + tile.fetch(flux, (cell.0, cell.1 + 1))[2];
        let water = tile.fetch(depth, cell)[0] + inflow - (out[0] + out[1] + out[2] + out[3]);
        tile.store(depth, cell, [water.max(0.0), 0.0, 0.0, 0.0]);
    }
}

/// `film.glsl`.
pub fn film(
    tile: &Tile,
    source: &Grid,
    ground: &Grid,
    walls: &Grid,
    target: &mut Grid,
    by: Cell,
    rate: f32,
) {
    for cell in tile.cells() {
        let mut height = 0.0;
        if tile.solved(walls, cell) {
            height = tile.fetch(source, add(cell, by))[0];
            let surface = height + tile.fetch(ground, cell)[0];
            let mut gained = 0.0;
            for offset in NEIGHBOURS {
                let neighbour = add(cell, offset);
                if !tile.solved(walls, neighbour) {
                    continue;
                }
                let other = tile.fetch(source, add(neighbour, by))[0];
                let other_surface = other + tile.fetch(ground, neighbour)[0];
                let giver = if surface > other_surface {
                    height
                } else {
                    other
                };
                let mobility = (rate * giver * giver * giver).min(0.25);
                gained += (mobility * (other_surface - surface))
                    .max(-0.25 * height)
                    .min(0.25 * other);
            }
            height = (height + gained).max(0.0);
        }
        tile.store(target, cell, [height, 0.0, 0.0, 0.0]);
    }
}
