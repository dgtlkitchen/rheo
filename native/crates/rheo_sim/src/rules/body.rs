//! `QuantBody` (mm, mm per tick, a Q16 basis, 1/65536 turn per tick, grams) and `Proxy` (up to 8
//! sample points), spec §8.2, RQ-76, RQ-77.
//!
//! A body's state as the rules see it: quantised once per step by `rheo::physics::quantise` and
//! never touched by a float after that. The packed layouts ([`STATE_INTS`], [`PROXY_INTS`]) are
//! what custom rules receive.

use crate::error::SimError;
use crate::math::int::floor_div;
use crate::units::{BodyId, Grams, Mm, Mm3, MmPerTick, OwnerId, Q16, TurnPerTick};

/// The most sample points a proxy holds (spec §8.2).
pub const MAX_PROXY_POINTS: usize = 8;

/// The largest proxy offset or radius on any axis, in mm (1 km). Keeps the basis product far
/// inside `i64`.
pub const MAX_PROXY_MM: i64 = 1_000_000;

/// Integers per body in the packed state a custom rule receives: body id, owner id, position xyz
/// (mm), velocity xyz (mm per tick), angular velocity xyz (1/65536 turn per tick), mass (g), the
/// basis row by row (9 × Q16), proxy point count.
pub const STATE_INTS: usize = 22;

/// Integers per proxy point in the packed proxies: offset xyz (mm, body space), radius (mm),
/// volume (mm³).
pub const POINT_INTS: usize = 5;

/// Integers per body in the packed proxies: [`MAX_PROXY_POINTS`] points of [`POINT_INTS`], unused
/// points zero.
pub const PROXY_INTS: usize = MAX_PROXY_POINTS * POINT_INTS;

/// One sample point of a proxy, in body space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProxyPoint {
    /// Offset from the body's origin, in mm, body space.
    pub offset: [Mm; 3],
    /// Radius in mm.
    pub radius: Mm,
    /// The point's share of the body's volume.
    pub volume: Mm3,
}

/// Up to [`MAX_PROXY_POINTS`] sample points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Proxy {
    points: [ProxyPoint; MAX_PROXY_POINTS],
    count: u8,
}

impl Proxy {
    /// A proxy of `points`.
    ///
    /// Input range: at most [`MAX_PROXY_POINTS`] points; offsets and radii within
    /// ±[`MAX_PROXY_MM`]; radius and volume zero or more.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] naming the first input that breaks the range.
    pub fn new(points: &[ProxyPoint]) -> Result<Self, SimError> {
        if points.len() > MAX_PROXY_POINTS {
            return Err(SimError::OutOfRange("proxy point count"));
        }
        let mut proxy = Self::default();
        for (slot, point) in proxy.points.iter_mut().zip(points) {
            if point
                .offset
                .iter()
                .any(|c| !(-MAX_PROXY_MM..=MAX_PROXY_MM).contains(&c.0))
            {
                return Err(SimError::OutOfRange("proxy offset"));
            }
            if point.radius.0 < 0 || point.radius.0 > MAX_PROXY_MM {
                return Err(SimError::OutOfRange("proxy radius"));
            }
            if point.volume.0 < 0 {
                return Err(SimError::OutOfRange("proxy volume"));
            }
            *slot = *point;
        }
        proxy.count = u8::try_from(points.len()).map_err(|_| SimError::OutOfRange("proxy"))?;
        Ok(proxy)
    }

    /// The points in the order they were given.
    #[must_use]
    pub fn points(&self) -> &[ProxyPoint] {
        self.points
            .get(..usize::from(self.count))
            .unwrap_or_default()
    }
}

/// An orientation as a 3×3 rotation basis in Q16, row by row (RQ-77). `rows[r][c]` is the
/// engine basis element at row `r`, column `c`; a body-space vector `v` maps to `rows · v`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Basis16 {
    /// The rows, each element in −65536..=65536.
    pub rows: [[Q16; 3]; 3],
}

impl Default for Basis16 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Basis16 {
    /// No rotation.
    pub const IDENTITY: Self = Self {
        rows: [
            [Q16::ONE, Q16::ZERO, Q16::ZERO],
            [Q16::ZERO, Q16::ONE, Q16::ZERO],
            [Q16::ZERO, Q16::ZERO, Q16::ONE],
        ],
    };

    /// `rows · v`, rounded toward negative infinity per axis.
    ///
    /// Input range: each component within ±[`MAX_PROXY_MM`] and each basis element within
    /// ±65536 (what `quantise` writes); then every product stays below 2^37.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] when an input breaks that range so far that `i64` overflows.
    pub fn rotate(&self, v: [Mm; 3]) -> Result<[Mm; 3], SimError> {
        let mut out = [Mm(0); 3];
        for (o, row) in out.iter_mut().zip(&self.rows) {
            let mut sum: i64 = 0;
            for (e, c) in row.iter().zip(&v) {
                let p = i64::from(e.0)
                    .checked_mul(c.0)
                    .ok_or(SimError::Overflow("Basis16::rotate"))?;
                sum = sum
                    .checked_add(p)
                    .ok_or(SimError::Overflow("Basis16::rotate"))?;
            }
            *o = Mm(floor_div(sum, 1 << Q16::SHIFT)?);
        }
        Ok(out)
    }
}

/// A registered body's quantised state for one step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuantBody {
    /// The stable id the game registered it with.
    pub id: BodyId,
    /// The opaque owner id the game handed in.
    pub owner: OwnerId,
    /// Origin in world mm.
    pub position: [Mm; 3],
    /// Linear velocity.
    pub velocity: [MmPerTick; 3],
    /// Angular velocity, world axes.
    pub angular: [TurnPerTick; 3],
    /// Orientation.
    pub basis: Basis16,
    /// Mass.
    pub mass: Grams,
    /// Sample points.
    pub proxy: Proxy,
}

impl QuantBody {
    /// A proxy point's centre in world mm: the origin plus the rotated offset.
    ///
    /// # Errors
    ///
    /// [`SimError::Overflow`] when the sum leaves `i64` (only for positions near ±2^63 mm).
    pub fn point_world(&self, point: &ProxyPoint) -> Result<[Mm; 3], SimError> {
        let r = self.basis.rotate(point.offset)?;
        let mut out = [Mm(0); 3];
        for ((o, p), d) in out.iter_mut().zip(&self.position).zip(&r) {
            *o = Mm(p
                .0
                .checked_add(d.0)
                .ok_or(SimError::Overflow("QuantBody::point_world"))?);
        }
        Ok(out)
    }

    /// Appends the [`STATE_INTS`] integers of this body.
    pub fn write_state(&self, out: &mut Vec<i64>) {
        out.push(i64::from(self.id.0));
        out.push(i64::from(self.owner.0));
        out.extend(self.position.iter().map(|c| c.0));
        out.extend(self.velocity.iter().map(|c| i64::from(c.0)));
        out.extend(self.angular.iter().map(|c| i64::from(c.0)));
        out.push(self.mass.0);
        out.extend(self.basis.rows.iter().flatten().map(|e| i64::from(e.0)));
        out.push(i64::from(self.proxy.count));
    }

    /// Appends the [`PROXY_INTS`] integers of this body's proxy, unused points zero.
    pub fn write_proxy(&self, out: &mut Vec<i64>) {
        for point in &self.proxy.points {
            out.extend(point.offset.iter().map(|c| c.0));
            out.push(point.radius.0);
            out.push(point.volume.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Basis16, MAX_PROXY_POINTS, PROXY_INTS, Proxy, ProxyPoint, QuantBody, STATE_INTS};
    use crate::units::{Mm, Mm3, Q16};

    fn point(x: i64) -> ProxyPoint {
        ProxyPoint {
            offset: [Mm(x), Mm(0), Mm(0)],
            radius: Mm(10),
            volume: Mm3(100),
        }
    }

    #[test]
    fn proxy_holds_at_most_eight_points() {
        let points = [point(1); MAX_PROXY_POINTS + 1];
        assert!(Proxy::new(&points).is_err());
        let proxy = Proxy::new(&points[..3]).unwrap_or_default();
        assert_eq!(proxy.points().len(), 3);
    }

    #[test]
    fn proxy_refuses_negative_radius_and_far_offsets() {
        let mut p = point(1);
        p.radius = Mm(-1);
        assert!(Proxy::new(&[p]).is_err());
        assert!(Proxy::new(&[point(1_000_001)]).is_err());
        assert!(Proxy::new(&[point(i64::MIN)]).is_err());
    }

    #[test]
    fn quarter_turn_about_y_moves_x_to_minus_z() {
        // Godot's basis for +90° about Y: x axis goes to −Z.
        let one = Q16::ONE;
        let neg = Q16(-65_536);
        let zero = Q16::ZERO;
        let basis = Basis16 {
            rows: [[zero, zero, one], [zero, one, zero], [neg, zero, zero]],
        };
        assert_eq!(
            basis.rotate([Mm(250), Mm(7), Mm(0)]),
            Ok([Mm(0), Mm(7), Mm(-250)])
        );
    }

    #[test]
    fn rotation_rounds_toward_negative_infinity() {
        let half = Q16(32_768);
        let basis = Basis16 {
            rows: [[half, Q16::ZERO, Q16::ZERO]; 3],
        };
        assert_eq!(basis.rotate([Mm(-3), Mm(0), Mm(0)]), Ok([Mm(-2); 3]));
    }

    #[test]
    fn packed_sizes_match_their_constants() {
        let body = QuantBody {
            proxy: Proxy::new(&[point(5)]).unwrap_or_default(),
            ..QuantBody::default()
        };
        let mut state = Vec::new();
        body.write_state(&mut state);
        assert_eq!(state.len(), STATE_INTS);
        let mut proxy = Vec::new();
        body.write_proxy(&mut proxy);
        assert_eq!(proxy.len(), PROXY_INTS);
        assert_eq!(proxy.first(), Some(&5));
    }
}
