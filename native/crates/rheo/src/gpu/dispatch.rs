//! Running a kernel over a tile table (spec §5.6).
//!
//! Every field kernel reads the tile table at binding 0. A follow window is a table with one
//! tile; a container atlas has one tile per active container. One dispatch covers every tile: the
//! work group's z index picks the tile, and x and y run over the largest tile. The table starts
//! with two sets of group counts, so the same buffer is the argument of an indirect dispatch: one
//! set covers every cell, the other is half as wide for a checkerboard pass, which visits every
//! second cell (red-black relaxation).

use bytemuck::{Pod, Zeroable};
use godot::builtin::{PackedByteArray, Rid};

use super::GpuError;
use super::buffer::Buffer;
use super::device::Gpu;

/// Cells per side of a work group. Must equal `RHEO_GROUP_SIZE` in
/// `addons/rheo/shaders/compute/include/common.glslinc` (E4).
pub const GROUP_SIZE: u32 = 8;

/// How a tile's edge behaves (TQ-31).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// Pressure is 0 outside: a follow window.
    Open,
    /// The outside is a wall: a container.
    Closed,
}

/// One entry of the tile table, as the kernels read it (`RheoTile` in `layout.glslinc`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct Tile {
    /// The texel of the tile's cell (0, 0).
    pub origin: [i32; 2],
    /// Cells across and down.
    pub size: [i32; 2],
    /// 0 open, 1 closed.
    pub edge: i32,
    /// Not used yet.
    pub reserved: [i32; 3],
}

impl Tile {
    /// A tile at `origin` of `size` cells.
    pub fn new(origin: [i32; 2], size: [i32; 2], edge: Edge) -> Self {
        Self {
            origin,
            size,
            edge: match edge {
                Edge::Open => 0,
                Edge::Closed => 1,
            },
            reserved: [0; 3],
        }
    }
}

/// The group counts that cover `tiles`: x and y over the largest tile, z one per tile.
pub fn groups_for(tiles: &[Tile]) -> [u32; 3] {
    let side = |axis: usize| {
        tiles
            .iter()
            .map(|tile| u32::try_from(tile.size[axis]).unwrap_or(0))
            .max()
            .unwrap_or(0)
            .div_ceil(GROUP_SIZE)
    };
    [side(0), side(1), u32::try_from(tiles.len()).unwrap_or(0)]
}

/// Which cells a pass visits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    /// Every cell of every tile.
    Full,
    /// Every second cell: the kernel maps its invocation with `rheo_checker_cell`, and the
    /// dispatch is half as wide.
    Checker,
}

/// The group counts of a checkerboard pass over `tiles`: half the cells along x.
pub fn checker_groups_for(tiles: &[Tile]) -> [u32; 3] {
    let widest = tiles
        .iter()
        .map(|tile| u32::try_from(tile.size[0]).unwrap_or(0))
        .max()
        .unwrap_or(0);
    let [_, y, z] = groups_for(tiles);
    [widest.div_ceil(2).div_ceil(GROUP_SIZE), y, z]
}

/// Where the checkerboard dispatch arguments start in the table.
const CHECKER_OFFSET: u32 = 16;

/// The bytes of a tile table: the group counts and the tile count, the checkerboard group counts,
/// then the tiles, padded to `capacity`.
pub fn table_bytes(tiles: &[Tile], capacity: usize) -> Vec<u8> {
    let groups = groups_for(tiles);
    let checker = checker_groups_for(tiles);
    let header = [
        groups[0], groups[1], groups[2], groups[2], checker[0], checker[1], checker[2], 0,
    ];
    let mut bytes = bytemuck::cast_slice::<u32, u8>(&header).to_vec();
    bytes.extend_from_slice(bytemuck::cast_slice(tiles));
    let padding = capacity.saturating_sub(tiles.len());
    bytes.extend(std::iter::repeat_n(0_u8, padding * size_of::<Tile>()));
    bytes
}

/// How a pass is dispatched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// The group counts are arguments of the call.
    Direct,
    /// The group counts are read from the tile table on the device.
    Indirect,
}

/// A tile table on a device.
#[derive(Debug)]
pub struct TileTable {
    buffer: Buffer,
    groups: [u32; 3],
    checker: [u32; 3],
    capacity: usize,
}

impl TileTable {
    /// A table with room for `capacity` tiles (at least 1), holding `tiles`.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn new(
        gpu: &mut Gpu,
        capacity: usize,
        tiles: &[Tile],
        label: &'static str,
    ) -> Result<Self, GpuError> {
        let capacity = capacity.max(1).max(tiles.len());
        let buffer = Buffer::storage(gpu, &table_bytes(tiles, capacity), true, label)?;
        Ok(Self {
            buffer,
            groups: groups_for(tiles),
            checker: checker_groups_for(tiles),
            capacity,
        })
    }

    /// A table for one window or tile that fills a `width` by `height` texture.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn single(
        gpu: &mut Gpu,
        width: u32,
        height: u32,
        edge: Edge,
        label: &'static str,
    ) -> Result<Self, GpuError> {
        let size = [
            i32::try_from(width).unwrap_or(0),
            i32::try_from(height).unwrap_or(0),
        ];
        Self::new(gpu, 1, &[Tile::new([0, 0], size, edge)], label)
    }

    /// Replaces the tiles. One `buffer_update`; call it at most once per frame (WT-031).
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
    pub fn set(&mut self, gpu: &mut Gpu, tiles: &[Tile]) -> Result<(), GpuError> {
        if tiles.len() > self.capacity {
            return Err(GpuError::new(format!(
                "{} tiles do not fit a table of {}",
                tiles.len(),
                self.capacity
            )));
        }
        self.buffer.update(gpu, &table_bytes(tiles, tiles.len()))?;
        self.groups = groups_for(tiles);
        self.checker = checker_groups_for(tiles);
        Ok(())
    }

    /// The buffer's RID, for binding 0.
    pub fn rid(&self) -> Rid {
        self.buffer.rid()
    }

    /// The group counts of the current tiles for a pass with this cover.
    pub fn groups(&self, cover: Cover) -> [u32; 3] {
        match cover {
            Cover::Full => self.groups,
            Cover::Checker => self.checker,
        }
    }
}

/// What one pass runs: a pipeline, its uniform set and its push constants.
#[derive(Clone, Copy, Debug)]
pub struct Bound<'a> {
    /// The compute pipeline.
    pub pipeline: Rid,
    /// Set 0.
    pub set: Rid,
    /// The push constants; empty for a kernel without parameters.
    pub push: &'a [u8],
    /// Which cells the kernel visits.
    pub cover: Cover,
}

/// Runs one pass over every tile of `table`. Each pass is a compute list of its own, because a
/// texture cannot be written by one dispatch and sampled by the next inside one list. A table
/// with no tile runs nothing.
pub fn dispatch(gpu: &mut Gpu, bound: &Bound<'_>, table: &TileTable, how: How) {
    let [x, y, z] = table.groups(bound.cover);
    if x == 0 || y == 0 || z == 0 {
        return;
    }
    let (set, push) = (bound.set, bound.push);
    let rd = gpu.rd();
    let list = rd.compute_list_begin();
    rd.compute_list_bind_compute_pipeline(list, bound.pipeline);
    rd.compute_list_bind_uniform_set(list, set, 0);
    if let Ok(size) = u32::try_from(push.len())
        && size > 0
    {
        rd.compute_list_set_push_constant(list, &PackedByteArray::from(push), size);
    }
    match how {
        How::Direct => rd.compute_list_dispatch(list, x, y, z),
        How::Indirect => {
            let offset = match bound.cover {
                Cover::Full => 0,
                Cover::Checker => CHECKER_OFFSET,
            };
            rd.compute_list_dispatch_indirect(list, table.rid(), offset);
        }
    }
    rd.compute_list_end();
}

#[cfg(test)]
mod tests {
    use super::{Edge, Tile, checker_groups_for, groups_for, table_bytes};

    #[test]
    fn groups_cover_the_largest_tile() {
        let tiles = [
            Tile::new([0, 0], [64, 64], Edge::Closed),
            Tile::new([64, 0], [130, 17], Edge::Closed),
        ];
        assert_eq!(groups_for(&tiles), [17, 8, 2]);
        assert_eq!(checker_groups_for(&tiles), [9, 8, 2]);
        assert_eq!(groups_for(&[]), [0, 0, 0]);
        // An odd width: the last column's cells are still visited.
        let odd = [Tile::new([0, 0], [17, 8], Edge::Open)];
        assert_eq!(checker_groups_for(&odd), [2, 1, 1]);
    }

    #[test]
    fn table_starts_with_the_dispatch_arguments() {
        let tiles = [Tile::new([3, 5], [16, 24], Edge::Open)];
        let bytes = table_bytes(&tiles, 2);
        assert_eq!(bytes.len(), 32 + 2 * 32);
        let words: Vec<i32> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| i32::from_le_bytes(*c))
            .collect();
        assert_eq!(&words[..13], &[2, 3, 1, 1, 1, 3, 1, 0, 3, 5, 16, 24, 0]);
    }
}
