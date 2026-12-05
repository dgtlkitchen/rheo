//! A tiny RGB and direction vector in pure Rust, so the atmosphere runs and tests without the
//! engine.

use std::ops::{Add, Mul, Sub};

/// Three floats: a colour or a direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3(pub f32, pub f32, pub f32);

impl V3 {
    /// All three components `x`.
    #[must_use]
    pub const fn splat(x: f32) -> Self {
        Self(x, x, x)
    }

    /// The dot product.
    #[must_use]
    pub fn dot(self, o: Self) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }

    /// The length.
    #[must_use]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// The unit vector, or zero.
    #[must_use]
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 0.0 {
            self * (1.0 / l)
        } else {
            Self::default()
        }
    }

    /// Component-wise product.
    #[must_use]
    pub fn mul_v(self, o: Self) -> Self {
        Self(self.0 * o.0, self.1 * o.1, self.2 * o.2)
    }

    /// Component-wise `exp(−x)`.
    #[must_use]
    pub fn exp_neg(self) -> Self {
        Self((-self.0).exp(), (-self.1).exp(), (-self.2).exp())
    }

    /// Luminance (Rec. 709 weights).
    #[must_use]
    pub fn luminance(self) -> f32 {
        0.2126 * self.0 + 0.7152 * self.1 + 0.0722 * self.2
    }

    /// The largest component.
    #[must_use]
    pub fn max_component(self) -> f32 {
        self.0.max(self.1).max(self.2)
    }
}

impl Add for V3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
}

impl Sub for V3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
}

impl Mul<f32> for V3 {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        Self(self.0 * k, self.1 * k, self.2 * k)
    }
}

/// The distance along a ray from `origin` (as a radius `r` and the cosine `mu` of the angle to
/// the local up) to a sphere of radius `radius` around the planet's centre, if the ray meets it
/// ahead. Returns the nearer positive hit.
#[must_use]
pub fn ray_sphere(r: f32, mu: f32, radius: f32) -> Option<f32> {
    let b = r * mu;
    let c = r * r - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    let near = -b - s;
    let far = -b + s;
    if near > 0.0 {
        Some(near)
    } else if far > 0.0 {
        Some(far)
    } else {
        None
    }
}
