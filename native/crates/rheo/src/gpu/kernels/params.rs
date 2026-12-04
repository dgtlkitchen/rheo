//! The push constants of each kernel, as `#[repr(C)]` plain data that mirrors the kernel's
//! `Params` block field by field. Every field is a 4-byte scalar and every block is a multiple
//! of 16 bytes, so no layout rule can move a field.

use bytemuck::{Pod, Zeroable};

use crate::gpu::GpuError;

/// A push-constant block.
pub trait KernelParams: Pod {
    /// The field names in order, as in the kernel's `Params` block.
    const FIELDS: &'static [&'static str];

    /// Builds the block from one number per field, in order. Integer fields round to nearest.
    fn from_numbers(numbers: &[f64]) -> Self;

    /// The bytes handed to `compute_list_set_push_constant`.
    fn bytes(&self) -> &[u8] {
        bytemuck::bytes_of(self)
    }
}

/// A scalar a block can hold.
pub trait Scalar: Copy {
    /// From a number given by a test or a tool.
    fn from_number(number: f64) -> Self;
}

impl Scalar for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a parameter given as f64 is stored as the nearest f32"
    )]
    fn from_number(number: f64) -> Self {
        number as f32
    }
}

impl Scalar for i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the float-to-int cast saturates, and parameters are small integers"
    )]
    fn from_number(number: f64) -> Self {
        number.round() as i32
    }
}

macro_rules! kernel_params {
    ($(#[$meta:meta])* $name:ident { $($(#[$field_meta:meta])* $field:ident: $ty:ty),* $(,)? }) => {
        $(#[$meta])*
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
        pub struct $name {
            $($(#[$field_meta])* pub $field: $ty,)*
        }

        const _: () = assert!(size_of::<$name>().is_multiple_of(16));

        impl KernelParams for $name {
            const FIELDS: &'static [&'static str] = &[$(stringify!($field)),*];

            fn from_numbers(numbers: &[f64]) -> Self {
                let mut numbers = numbers.iter().copied();
                Self {
                    $($field: <$ty as Scalar>::from_number(numbers.next().unwrap_or(0.0)),)*
                }
            }
        }
    };
}

kernel_params! {
    /// `shift.glsl` and `inject.glsl`: the window's shift in cells.
    ShiftParams {
        /// Cells the window moved along x since the source was written.
        shift_x: i32,
        /// Cells the window moved along y.
        shift_y: i32,
        /// Not used.
        reserved0: i32,
        /// Not used.
        reserved1: i32,
    }
}

kernel_params! {
    /// `ripples.glsl`.
    RipplesParams {
        /// The window's shift along x.
        shift_x: i32,
        /// The window's shift along y.
        shift_y: i32,
        /// (wave speed × time step / cell size)², at most 0.25.
        courant2: f32,
        /// What is kept of the wave per step.
        damping: f32,
        /// Width of the fading band at the edge, in cells; 0 is off.
        sponge: i32,
        /// Not used.
        reserved0: i32,
        /// Not used.
        reserved1: i32,
        /// Not used.
        reserved2: i32,
    }
}

kernel_params! {
    /// `advect.glsl` and `maccormack.glsl`.
    AdvectParams {
        /// The window's shift along x.
        shift_x: i32,
        /// The window's shift along y.
        shift_y: i32,
        /// Time step over cell size, in s/m.
        dt_over_dx: f32,
        /// What is kept of the velocity per step.
        damping: f32,
        /// Downhill pull: gravity × time step / cell size; 0 is off.
        downhill: f32,
        /// The shift of the dye the downhill pull reads, along x. The dye is last step's state
        /// until the scalar passes run, also when an earlier pass already shifted the velocity.
        density_shift_x: i32,
        /// The same along y.
        density_shift_y: i32,
        /// Scalar versions: what is kept of the layer per step, before the amounts are taken off.
        fade_factor: f32,
        /// Scalar versions: taken off the red channel per step, never below 0.
        fade_r: f32,
        /// Taken off the green channel.
        fade_g: f32,
        /// Taken off the blue channel.
        fade_b: f32,
        /// Taken off the alpha channel.
        fade_a: f32,
    }
}

kernel_params! {
    /// `pressure_rb.glsl`.
    RelaxParams {
        /// 0 updates the cells with an even x + y, 1 the odd ones.
        parity: i32,
        /// The over-relaxation factor, between 1 and 2.
        omega: f32,
        /// Not used.
        reserved0: i32,
        /// Not used.
        reserved1: i32,
    }
}

kernel_params! {
    /// `pressure_filter.glsl`.
    FilterParams {
        /// Taps on each side of the centre, at most 7.
        radius: i32,
        /// What is kept of the last pressure, just below 1.
        leak: f32,
        /// Not used.
        reserved0: i32,
        /// Not used.
        reserved1: i32,
        /// The centre tap.
        taps0: f32,
        /// The tap one cell from the centre, and so on.
        taps1: f32,
        /// Tap 2.
        taps2: f32,
        /// Tap 3.
        taps3: f32,
        /// Tap 4.
        taps4: f32,
        /// Tap 5.
        taps5: f32,
        /// Tap 6.
        taps6: f32,
        /// Tap 7.
        taps7: f32,
    }
}

kernel_params! {
    /// `flood_flux.glsl`.
    FloodParams {
        /// Gravity × time step² / cell size: `g·dt²/dx`, a plain number. It follows from a pipe as
        /// wide and as long as a cell (area `dx²`, length `dx`).
        gain: f32,
        /// What is kept of the last step's flow.
        friction: f32,
        /// Depth below which a cell is dry, in metres.
        dry: f32,
        /// Not used.
        reserved0: i32,
    }
}

kernel_params! {
    /// `film.glsl`.
    FilmParams {
        /// The window's shift along x.
        shift_x: i32,
        /// The window's shift along y.
        shift_y: i32,
        /// Time step × mobility constant / cell size².
        rate: f32,
        /// Not used.
        reserved0: i32,
    }
}

kernel_params! {
    /// `fade.glsl`.
    FadeParams {
        /// The window's shift along x.
        shift_x: i32,
        /// The window's shift along y.
        shift_y: i32,
        /// What is kept per step, before the amount is taken off.
        factor: f32,
        /// Not used.
        reserved0: i32,
        /// Taken off the red channel per step.
        amount_r: f32,
        /// Taken off the green channel per step.
        amount_g: f32,
        /// Taken off the blue channel per step.
        amount_b: f32,
        /// Taken off the alpha channel per step.
        amount_a: f32,
    }
}

impl FilterParams {
    /// The block for a fitted filter (`filter_fit::fit`).
    pub fn new(radius: usize, leak: f32, taps: [f32; 8]) -> Self {
        Self {
            radius: i32::try_from(radius.min(7)).unwrap_or(7),
            leak,
            reserved0: 0,
            reserved1: 0,
            taps0: taps[0],
            taps1: taps[1],
            taps2: taps[2],
            taps3: taps[3],
            taps4: taps[4],
            taps5: taps[5],
            taps6: taps[6],
            taps7: taps[7],
        }
    }
}

/// Builds a block from named numbers. Every field that is not `reserved…` must be named, and no
/// other name may appear, so a test and a kernel cannot drift apart without a failure.
///
/// # Errors
/// Returns a [`GpuError`] when the device refuses the call or an argument does not fit.
pub fn from_named<P: KernelParams>(named: &[(String, f64)]) -> Result<P, GpuError> {
    for (name, _) in named {
        if !P::FIELDS.contains(&name.as_str()) {
            return Err(GpuError::new(format!(
                "unknown kernel parameter \"{name}\""
            )));
        }
    }
    let mut numbers = Vec::with_capacity(P::FIELDS.len());
    for field in P::FIELDS {
        match named.iter().find(|(name, _)| name == field) {
            Some((_, number)) => numbers.push(*number),
            None if field.starts_with("reserved") => numbers.push(0.0),
            None => {
                return Err(GpuError::new(format!(
                    "kernel parameter \"{field}\" is missing"
                )));
            }
        }
    }
    Ok(P::from_numbers(&numbers))
}

#[cfg(test)]
mod tests {
    use super::{AdvectParams, FilterParams, KernelParams, RelaxParams, from_named};

    #[test]
    fn blocks_have_the_kernel_layout() {
        assert_eq!(size_of::<AdvectParams>(), 48);
        assert_eq!(size_of::<FilterParams>(), 48);
        let relax = RelaxParams {
            parity: 1,
            omega: 1.5,
            reserved0: 0,
            reserved1: 0,
        };
        let bytes = relax.bytes();
        assert_eq!(&bytes[0..4], &1_i32.to_le_bytes());
        assert_eq!(&bytes[4..8], &1.5_f32.to_le_bytes());
    }

    #[test]
    fn named_numbers_fill_a_block() {
        let named = vec![("parity".to_owned(), 1.0), ("omega".to_owned(), 1.6)];
        let relax: RelaxParams = from_named(&named).expect("both fields are named");
        assert_eq!(relax.parity, 1);
        assert!((relax.omega - 1.6).abs() < 1.0e-6);
        assert!(from_named::<RelaxParams>(&named[..1]).is_err());
        let extra = vec![
            ("parity".to_owned(), 0.0),
            ("omega".to_owned(), 1.0),
            ("x".to_owned(), 1.0),
        ];
        assert!(from_named::<RelaxParams>(&extra).is_err());
    }
}
