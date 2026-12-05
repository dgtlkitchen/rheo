//! Driving the sun and moon `DirectionalLight3D` nodes, once per sky step (WI-111, WI-116).

use godot::builtin::{Color, Transform3D, Vector3};
use godot::classes::DirectionalLight3D;
use godot::classes::light_3d::Param;
use godot::obj::Gd;

/// One light's values for a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightValues {
    /// The light's basis and position (only the basis matters).
    pub transform: Transform3D,
    /// Its colour.
    pub color: Color,
    /// Its energy; a light at zero is hidden, so it renders no shadow.
    pub energy: f32,
}

impl LightValues {
    /// The direction the light travels.
    #[must_use]
    pub fn direction(&self) -> Vector3 {
        -self.transform.basis.col_c()
    }
}

/// Below this energy a light is hidden.
const OFF: f32 = 0.002;

/// Applies the values to a light node.
pub fn apply(light: &mut Gd<DirectionalLight3D>, v: &LightValues) {
    let mut t = light.get_transform();
    t.basis = v.transform.basis;
    light.set_transform(t);
    light.set_color(v.color);
    light.set_param(Param::ENERGY, v.energy);
    light.set_visible(v.energy > OFF);
}
