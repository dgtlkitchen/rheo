//! The light level, the darkness signal (WI-117) and the "light changed enough" signal
//! (WI-123), refreshed once per sky step (WI-111).
//!
//! The sky's radiance (ambient light and reflections) follows the sky material's uniforms,
//! which change only at a step (E24).

use godot::builtin::{Color, Vector3};

/// What the game's lamps and probes need from one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// The light reaching the ground, about 1 at a clear noon.
    pub level: f32,
    /// The direction the main light travels.
    pub direction: Vector3,
    /// The main light's colour times its energy.
    pub radiance: Color,
}

/// Thresholds of the two signals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
    /// Dark below this level.
    pub dark_below: f32,
    /// Light again above this level; above `dark_below`, so lamps do not flicker.
    pub light_above: f32,
    /// A change of level or radiance that counts as "changed enough".
    pub change: f32,
    /// A change of the light's direction, in degrees, that counts as "changed enough".
    pub change_degrees: f32,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            dark_below: 0.2,
            light_above: 0.28,
            change: 0.06,
            change_degrees: 3.0,
        }
    }
}

/// Signals one step raises.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Raised {
    /// The light changed enough since the last time this was raised.
    pub light_changed: bool,
    /// Darkness switched on (`Some(true)`) or off (`Some(false)`).
    pub darkness: Option<bool>,
}

/// Tracks the light between steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tracker {
    reference: Option<Light>,
    dark: Option<bool>,
}

impl Tracker {
    /// Whether it is dark now.
    #[must_use]
    pub fn is_dark(&self) -> bool {
        self.dark.unwrap_or(false)
    }

    /// Forgets the reference after a jump in time: the next step raises both signals afresh.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Feeds one step's light and returns the signals it raises.
    pub fn step(&mut self, light: Light, th: &Thresholds) -> Raised {
        let dark = match self.dark {
            Some(true) => light.level <= th.light_above,
            None | Some(false) => light.level < th.dark_below,
        };
        let darkness = (self.dark != Some(dark)).then_some(dark);
        self.dark = Some(dark);
        let changed = self.reference.is_none_or(|r| {
            let d = (r.radiance.r - light.radiance.r)
                .abs()
                .max((r.radiance.g - light.radiance.g).abs())
                .max((r.radiance.b - light.radiance.b).abs());
            let angle = r.direction.angle_to(light.direction).to_degrees();
            (r.level - light.level).abs() > th.change || d > th.change || angle > th.change_degrees
        });
        if changed {
            self.reference = Some(light);
        }
        Raised {
            light_changed: changed,
            darkness,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Light, Thresholds, Tracker};
    use godot::builtin::{Color, Vector3};

    fn light(level: f32) -> Light {
        Light {
            level,
            direction: Vector3::new(0.0, -1.0, 0.0),
            radiance: Color::from_rgb(level, level, level),
        }
    }

    #[test]
    fn darkness_has_hysteresis() {
        let th = Thresholds::default();
        let mut t = Tracker::default();
        assert_eq!(t.step(light(1.0), &th).darkness, Some(false));
        assert_eq!(t.step(light(0.19), &th).darkness, Some(true));
        assert_eq!(t.step(light(0.25), &th).darkness, None);
        assert!(t.is_dark());
        assert_eq!(t.step(light(0.3), &th).darkness, Some(false));
    }

    #[test]
    fn small_changes_add_up_to_one_signal() {
        let th = Thresholds::default();
        let mut t = Tracker::default();
        assert!(t.step(light(1.0), &th).light_changed);
        assert!(!t.step(light(0.97), &th).light_changed);
        assert!(!t.step(light(0.95), &th).light_changed);
        assert!(t.step(light(0.93), &th).light_changed);
    }
}
