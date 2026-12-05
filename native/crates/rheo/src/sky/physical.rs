//! The physically based atmosphere under the authored grade (WX-37, WT-004).
//!
//! A spherical shell of air around a planet, with three media: Rayleigh scattering by molecules,
//! Mie scattering and absorption by aerosols, and an ozone layer that only absorbs. Light
//! scattered more than once is approximated by the geometric-series method published by Hillaire
//! (2020, "A Scalable and Production Ready Sky and Atmosphere Rendering Technique"): rays in a
//! few directions give second-order light and a transfer ratio, and all higher orders sum as
//! `1 / (1 − ratio)`. The medium's coefficients are Earth's published values (Bruneton 2017).
//! Concepts: research 15 §1.2 to §1.5. No engine code is used.
//!
//! Everything is computed on the CPU, once per sky step (WI-111), into three small tables:
//! transmittance and multiple scattering (rebuilt only when the day's aerosols change) and the
//! sky view (rebuilt per step). The sky shader reads the sky view; the lights read the
//! transmittance. Units are kilometres.

pub mod luts;
pub mod medium;
pub mod sky_view;
pub mod vec3;

pub use luts::Luts;
pub use medium::Medium;
pub use sky_view::{SkyView, Sources};
pub use vec3::V3;
