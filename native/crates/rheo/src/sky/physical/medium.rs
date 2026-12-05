//! The air: three media with density profiles over altitude (research 15 §1.2).
//!
//! The coefficients are Earth's, as published by Bruneton (2017) and used by Hillaire (2020), in
//! inverse kilometres for the red, green and blue wavelengths 680, 550 and 440 nm.

use super::vec3::V3;

/// The planet and its air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Medium {
    /// The ground's radius, km.
    pub ground_radius: f32,
    /// The atmosphere's top radius, km.
    pub top_radius: f32,
    /// Rayleigh scattering at sea level, per km.
    pub rayleigh: V3,
    /// Rayleigh scale height, km.
    pub rayleigh_height: f32,
    /// Mie scattering at sea level, per km.
    pub mie_scattering: f32,
    /// Mie absorption at sea level, per km.
    pub mie_absorption: f32,
    /// Mie scale height, km.
    pub mie_height: f32,
    /// Mie phase anisotropy.
    pub mie_g: f32,
    /// Ozone absorption at its peak, per km.
    pub ozone: V3,
    /// The ozone layer's peak altitude, km.
    pub ozone_centre: f32,
    /// The ozone layer's half width, km.
    pub ozone_half_width: f32,
    /// The ground's albedo, for light bounced into the sky.
    pub ground_albedo: V3,
}

impl Medium {
    /// Earth's clear air.
    pub const EARTH: Self = Self {
        ground_radius: 6360.0,
        top_radius: 6460.0,
        rayleigh: V3(5.802e-3, 13.558e-3, 33.1e-3),
        rayleigh_height: 8.0,
        mie_scattering: 3.996e-3,
        mie_absorption: 0.444e-3,
        mie_height: 1.2,
        mie_g: 0.8,
        ozone: V3(0.650e-3, 1.881e-3, 0.085e-3),
        ozone_centre: 25.0,
        ozone_half_width: 15.0,
        ground_albedo: V3(0.3, 0.3, 0.3),
    };

    /// The same air with `aerosols` times the clear-day haze (1 = clear; 4 = hazy, dusty).
    #[must_use]
    pub fn with_aerosols(mut self, aerosols: f32) -> Self {
        self.mie_scattering *= aerosols;
        self.mie_absorption *= aerosols;
        self
    }

    /// Scattering and extinction at `altitude` km: (Rayleigh scattering, Mie scattering,
    /// extinction).
    #[must_use]
    pub fn at(&self, altitude: f32) -> (V3, f32, V3) {
        let h = altitude.max(0.0);
        let r = self.rayleigh * (-h / self.rayleigh_height).exp();
        let m_density = (-h / self.mie_height).exp();
        let ms = self.mie_scattering * m_density;
        let ma = self.mie_absorption * m_density;
        let ozone = (1.0 - (h - self.ozone_centre).abs() / self.ozone_half_width).max(0.0);
        let ext = r + V3::splat(ms + ma) + self.ozone * ozone;
        (r, ms, ext)
    }
}

/// The Rayleigh phase function for the cosine `c` of the scattering angle.
#[must_use]
pub fn rayleigh_phase(c: f32) -> f32 {
    3.0 / (16.0 * std::f32::consts::PI) * (1.0 + c * c)
}

/// The Cornette–Shanks Mie phase function with anisotropy `g`.
#[must_use]
pub fn mie_phase(c: f32, g: f32) -> f32 {
    let g2 = g * g;
    let k = 3.0 / (8.0 * std::f32::consts::PI) * (1.0 - g2) / (2.0 + g2);
    k * (1.0 + c * c) / (1.0 + g2 - 2.0 * g * c).max(1e-4).powf(1.5)
}
