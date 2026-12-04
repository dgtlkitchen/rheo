//! A CPU grid and the grid rules of `addons/rheo/shaders/compute/include/layout.glslinc`, mirrored
//! term by term for the CPU references of the kernel tests (TQ-31).

/// A texture on the CPU: `channels` floats per texel, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    /// Texels across.
    pub width: i32,
    /// Texels down.
    pub height: i32,
    /// Floats per texel, 1 to 4.
    pub channels: usize,
    /// The texels.
    pub data: Vec<f32>,
}

impl Grid {
    /// A grid of zeros.
    pub fn new(width: i32, height: i32, channels: usize) -> Self {
        let texels = usize::try_from(width.max(0)).unwrap_or(0)
            * usize::try_from(height.max(0)).unwrap_or(0);
        Self {
            width,
            height,
            channels,
            data: vec![0.0; texels * channels],
        }
    }

    /// A grid filled by `value(x, y, channel)`.
    pub fn from_fn(
        width: i32,
        height: i32,
        channels: usize,
        value: impl Fn(i32, i32, usize) -> f32,
    ) -> Self {
        let mut grid = Self::new(width, height, channels);
        for y in 0..height {
            for x in 0..width {
                for channel in 0..channels {
                    let index = grid.index(x, y) + channel;
                    grid.data[index] = value(x, y, channel);
                }
            }
        }
        grid
    }

    fn index(&self, x: i32, y: i32) -> usize {
        let offset = i64::from(y) * i64::from(self.width) + i64::from(x);
        usize::try_from(offset).unwrap_or(0) * self.channels
    }

    /// The texel at (x, y) as four floats (missing channels are 0), or zeros outside the grid.
    pub fn texel(&self, x: i32, y: i32) -> [f32; 4] {
        let mut out = [0.0; 4];
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            let index = self.index(x, y);
            out[..self.channels].copy_from_slice(&self.data[index..index + self.channels]);
        }
        out
    }

    /// Stores the first `channels` floats of `value` at (x, y).
    pub fn store(&mut self, x: i32, y: i32, value: [f32; 4]) {
        let index = self.index(x, y);
        let channels = self.channels;
        self.data[index..index + channels].copy_from_slice(&value[..channels]);
    }

    /// Applies `f` to every float (for example a format's rounding).
    pub fn map(mut self, f: impl Fn(f32) -> f32) -> Self {
        for value in &mut self.data {
            *value = f(*value);
        }
        self
    }

    /// The sum of one channel, in double precision.
    pub fn sum(&self, channel: usize) -> f64 {
        self.data
            .iter()
            .skip(channel)
            .step_by(self.channels)
            .map(|v| f64::from(*v))
            .sum()
    }
}

/// A cell or an offset, in cells.
pub type Cell = (i32, i32);

/// The four neighbours, in the kernels' order.
pub const NEIGHBOURS: [Cell; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// `RheoTile`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    /// The texel of the tile's cell (0, 0).
    pub origin: Cell,
    /// Cells across and down.
    pub size: Cell,
    /// Whether the outside is a wall; otherwise the edge is open.
    pub closed: bool,
}

impl Tile {
    /// A tile that fills a `width` by `height` texture.
    pub fn whole(width: i32, height: i32, closed: bool) -> Self {
        Self {
            origin: (0, 0),
            size: (width, height),
            closed,
        }
    }

    /// The five integers `RheoGpuLocal.set_tiles` takes.
    pub fn packed(&self) -> [i32; 5] {
        [
            self.origin.0,
            self.origin.1,
            self.size.0,
            self.size.1,
            i32::from(self.closed),
        ]
    }

    /// Every cell of the tile, row by row.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + use<> {
        let (width, height) = self.size;
        (0..height).flat_map(move |y| (0..width).map(move |x| (x, y)))
    }

    /// `rheo_in_tile`.
    pub fn contains(&self, cell: Cell) -> bool {
        cell.0 >= 0 && cell.1 >= 0 && cell.0 < self.size.0 && cell.1 < self.size.1
    }

    /// `rheo_outside`.
    pub fn outside(&self, cell: Cell) -> bool {
        cell.0 < 0 || cell.1 < 0 || cell.0 >= self.size.0 - 1 || cell.1 >= self.size.1 - 1
    }

    /// `rheo_fetch`.
    pub fn fetch(&self, grid: &Grid, cell: Cell) -> [f32; 4] {
        if self.contains(cell) {
            grid.texel(self.origin.0 + cell.0, self.origin.1 + cell.1)
        } else {
            [0.0; 4]
        }
    }

    /// Stores a kernel's output for `cell`.
    pub fn store(&self, grid: &mut Grid, cell: Cell, value: [f32; 4]) {
        grid.store(self.origin.0 + cell.0, self.origin.1 + cell.1, value);
    }

    /// `rheo_wall`.
    pub fn wall(&self, walls: &Grid, cell: Cell) -> bool {
        if self.outside(cell) {
            self.closed
        } else {
            walls.texel(self.origin.0 + cell.0, self.origin.1 + cell.1)[0] > 0.5
        }
    }

    /// `rheo_solved`.
    pub fn solved(&self, walls: &Grid, cell: Cell) -> bool {
        !self.outside(cell) && !self.wall(walls, cell)
    }

    /// `rheo_wall_face_x`.
    pub fn wall_face_x(&self, walls: &Grid, cell: Cell) -> bool {
        self.wall(walls, cell) || self.wall(walls, (cell.0 - 1, cell.1))
    }

    /// `rheo_wall_face_y`.
    pub fn wall_face_y(&self, walls: &Grid, cell: Cell) -> bool {
        self.wall(walls, cell) || self.wall(walls, (cell.0, cell.1 - 1))
    }

    /// `rheo_bilinear`.
    pub fn bilinear(&self, grid: &Grid, position: (f32, f32)) -> [f32; 4] {
        let q = (position.0 - 0.5, position.1 - 0.5);
        let base = (q.0.floor(), q.1.floor());
        let f = (q.0 - base.0, q.1 - base.1);
        let i = (whole(base.0), whole(base.1));
        let low = lerp4(self.fetch(grid, i), self.fetch(grid, (i.0 + 1, i.1)), f.0);
        let high = lerp4(
            self.fetch(grid, (i.0, i.1 + 1)),
            self.fetch(grid, (i.0 + 1, i.1 + 1)),
            f.0,
        );
        lerp4(low, high, f.1)
    }

    /// `rheo_velocity_x`.
    pub fn velocity_x(&self, velocity: &Grid, position: (f32, f32)) -> f32 {
        self.bilinear(velocity, (position.0 + 0.5, position.1))[0]
    }

    /// `rheo_velocity_y`.
    pub fn velocity_y(&self, velocity: &Grid, position: (f32, f32)) -> f32 {
        self.bilinear(velocity, (position.0, position.1 + 0.5))[1]
    }

    /// `rheo_velocity`.
    pub fn velocity(&self, velocity: &Grid, position: (f32, f32)) -> (f32, f32) {
        (
            self.velocity_x(velocity, position),
            self.velocity_y(velocity, position),
        )
    }
}

/// `rheo_lerp`.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// `rheo_lerp4`.
pub fn lerp4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
        lerp(a[3], b[3], t),
    ]
}

/// GLSL's `ivec2(floor(x))` for one component: a float that holds a whole number, as an `i32`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the float-to-int cast saturates, and cell coordinates are far below 2^31"
)]
pub fn whole(value: f32) -> i32 {
    value.floor() as i32
}

/// GLSL's `float(i)` for a cell coordinate: exact below 2^24.
#[expect(
    clippy::cast_precision_loss,
    reason = "cell coordinates are far below 2^24, where every integer is an exact f32"
)]
pub fn float(value: i32) -> f32 {
    value as f32
}

/// The position of a cell's corner plus an offset, in cell units.
pub fn at(cell: Cell, dx: f32, dy: f32) -> (f32, f32) {
    (float(cell.0) + dx, float(cell.1) + dy)
}

/// A repeatable value in -1..1 for a cell and a channel (a small integer hash).
pub fn noise(x: i32, y: i32, salt: u32) -> f32 {
    let mut h = x.cast_unsigned().wrapping_mul(0x9E37_79B1)
        ^ y.cast_unsigned().wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    f32::from(u16::try_from(h >> 16).unwrap_or(0)) / 32767.5 - 1.0
}

/// Wall cells for the tests: a bar, a block and two single cells, away from the tile's edge.
pub fn test_walls(width: i32, height: i32) -> Grid {
    Grid::from_fn(width, height, 1, |x, y, _| {
        let bar = x == width / 2 && y > height / 4 && y < 3 * height / 4;
        let block = (5..=6).contains(&x) && (9..=10).contains(&y);
        let single = (x, y) == (width - 9, 6) || (x, y) == (11, height - 7);
        if bar || block || single { 1.0 } else { 0.0 }
    })
}
