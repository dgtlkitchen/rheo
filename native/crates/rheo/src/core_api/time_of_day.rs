//! `RheoTimeOfDay`: a read-only snapshot of the sky clock (WT-004, `rheo_sim::core::sky_time`).

use godot::prelude::{Gd, GodotClass, StringName, godot_api};
use rheo_sim::core::sky_time::{Look, SkyTime};
use rheo_sim::math::int::bits_i64;

/// Sun, moon, stars and the sky look at one moment (WI-101, WI-102, WI-112, WI-116). Angles are
/// in 1/65536 of a turn: elevations are signed (positive above the horizon), azimuths run
/// clockwise from north (Godot's −Z; a quarter turn is east, +X). Fractions are Q16.
///
/// It has no constructor in GDScript: only `RheoCore.time_of_day_at` makes one.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct RheoTimeOfDay {
    sky: SkyTime,
}

impl RheoTimeOfDay {
    /// Wraps a sky moment for GDScript.
    #[must_use]
    pub fn wrap(sky: SkyTime) -> Gd<Self> {
        Gd::from_object(Self { sky })
    }

    /// The core value inside.
    #[must_use]
    pub fn inner(&self) -> &SkyTime {
        &self.sky
    }
}

fn look_id(look: Look) -> StringName {
    StringName::from(look.key.id())
}

#[godot_api]
impl RheoTimeOfDay {
    /// The sun's elevation, turn16, signed.
    #[func]
    fn sun_elevation_turn16(&self) -> i32 {
        self.sky.sun.elevation.0
    }

    /// The sun's compass bearing, turn16.
    #[func]
    fn sun_azimuth_turn16(&self) -> i32 {
        i32::from(self.sky.sun.azimuth.0)
    }

    /// The elevation the sunlight shines from: never below the lowest light angle (WI-116).
    #[func]
    fn sun_light_elevation_turn16(&self) -> i32 {
        self.sky.sun.light_elevation.0
    }

    /// The moon's elevation, turn16, signed.
    #[func]
    fn moon_elevation_turn16(&self) -> i32 {
        self.sky.moon.elevation.0
    }

    /// The moon's compass bearing, turn16.
    #[func]
    fn moon_azimuth_turn16(&self) -> i32 {
        i32::from(self.sky.moon.azimuth.0)
    }

    /// The elevation the moonlight shines from: never below the lowest light angle.
    #[func]
    fn moon_light_elevation_turn16(&self) -> i32 {
        self.sky.moon.light_elevation.0
    }

    /// Moon phase, Q16: 0 new, 32768 full.
    #[func]
    fn moon_phase_q16(&self) -> i32 {
        self.sky.moon_phase.0
    }

    /// The lit part of the moon's disc, Q16.
    #[func]
    fn moon_lit_q16(&self) -> i32 {
        self.sky.moon_lit.0
    }

    /// The star field's rotation, turn16.
    #[func]
    fn star_rotation_turn16(&self) -> i32 {
        i32::from(self.sky.star_rotation.0)
    }

    /// The key time blended from: `dawn`, `day`, `dusk` or `night`.
    #[func]
    fn look_from(&self) -> StringName {
        look_id(self.sky.look_from)
    }

    /// The key time blended to.
    #[func]
    fn look_to(&self) -> StringName {
        look_id(self.sky.look_to)
    }

    /// The blend from `look_from()` to `look_to()`, Q16.
    #[func]
    fn look_blend_q16(&self) -> i32 {
        self.sky.look_blend.0
    }

    /// The seeded variant of the look blended from.
    #[func]
    fn look_from_variant(&self) -> i32 {
        i32::from(self.sky.look_from.variant)
    }

    /// The seeded variant of the look blended to.
    #[func]
    fn look_to_variant(&self) -> i32 {
        i32::from(self.sky.look_to.variant)
    }

    /// The seeded shade of the look blended from, Q16.
    #[func]
    fn look_from_shade_q16(&self) -> i32 {
        self.sky.look_from.shade.0
    }

    /// The seeded shade of the look blended to, Q16.
    #[func]
    fn look_to_shade_q16(&self) -> i32 {
        self.sky.look_to.shade.0
    }

    /// Daylight from the sun's elevation, Q16; weather does not change it.
    #[func]
    fn daylight_q16(&self) -> i32 {
        self.sky.daylight.0
    }

    /// The day's aerosols, Q16: 0 crisp air, 65536 dusty haze with deep red sunsets.
    #[func]
    fn aerosols_q16(&self) -> i32 {
        self.sky.aerosols.0
    }

    /// An FNV-1a 64 checksum of every value.
    #[func]
    fn checksum(&self) -> i64 {
        bits_i64(self.sky.checksum())
    }

    /// Whether `other` holds the same values.
    #[func]
    fn equals(&self, other: Option<Gd<RheoTimeOfDay>>) -> bool {
        other.is_some_and(|o| o.bind().sky == self.sky)
    }
}
