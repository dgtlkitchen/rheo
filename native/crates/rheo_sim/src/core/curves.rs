//! Curves: how a value follows another (WI-602), and the order in which the parts of the weather
//! change during a transition.
//!
//! A [`Curve`] is piecewise linear in Q16. A module maps the weather state to its own strength
//! through one. The core uses curves for transitions: when the weather turns bad, clouds come
//! first and rain later; when it clears, rain stops first and the clouds leave last. Puddles come
//! last of all, because the surface state lags behind the rain (`core::surface`).

use std::borrow::Cow;

use crate::core::state::RheoState;
use crate::error::SimError;
use crate::math::int::floor_div;
use crate::units::Q16;

/// A piecewise linear curve through points with rising `x`. Outside the points it holds the
/// first or last `y`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Curve {
    points: Cow<'static, [(Q16, Q16)]>,
}

impl Curve {
    /// A curve from fixed points. The caller keeps `x` strictly rising; [`Curve::eval`] is safe
    /// either way.
    #[must_use]
    pub const fn from_static(points: &'static [(Q16, Q16)]) -> Self {
        Self {
            points: Cow::Borrowed(points),
        }
    }

    /// A curve from points.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] when there is no point or `x` does not rise strictly.
    pub fn new(points: Vec<(Q16, Q16)>) -> Result<Self, SimError> {
        let rising = points
            .iter()
            .zip(points.iter().skip(1))
            .all(|(a, b)| a.0 < b.0);
        if points.is_empty() || !rising {
            return Err(SimError::OutOfRange("Curve points"));
        }
        Ok(Self {
            points: Cow::Owned(points),
        })
    }

    /// The curve's value at `x`. Input range: any `Q16`; an empty curve gives 0.
    #[must_use]
    pub fn eval(&self, x: Q16) -> Q16 {
        let Some(first) = self.points.first() else {
            return Q16::ZERO;
        };
        if x <= first.0 {
            return first.1;
        }
        for (a, b) in self.points.iter().zip(self.points.iter().skip(1)) {
            if x <= b.0 {
                let span = i64::from(b.0.0) - i64::from(a.0.0);
                let into = (i64::from(x.0) - i64::from(a.0.0)) << Q16::SHIFT;
                // 0 <= into / span <= 65536 for a rising curve; a broken one clamps in `lerp`.
                let t = floor_div(into, span)
                    .ok()
                    .and_then(|v| i32::try_from(v).ok())
                    .unwrap_or(Q16::ONE.0);
                return Q16::lerp(a.1, b.1, Q16(t));
            }
        }
        self.points.last().map_or(Q16::ZERO, |p| p.1)
    }
}

/// Done by 60 % of the way: for what leads a change.
pub static EARLY: Curve = Curve::from_static(&[(Q16(0), Q16(0)), (Q16(39_322), Q16::ONE)]);
/// Starts at 40 % of the way: for what follows a change.
pub static LATE: Curve = Curve::from_static(&[(Q16(26_214), Q16(0)), (Q16::ONE, Q16::ONE)]);
/// Straight through.
pub static EVEN: Curve = Curve::from_static(&[(Q16(0), Q16(0)), (Q16::ONE, Q16::ONE)]);

/// When a part of the weather changes within a transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// First to build up and last to leave: clouds.
    Lead,
    /// Evenly over the whole transition: fog, dust, wind.
    Even,
    /// Last to build up and first to stop: rain, snow, thunder.
    Lag,
}

/// The order of each fraction, in the order of [`RheoState::fractions`].
pub const FRACTION_ORDER: [Order; 6] = [
    Order::Lead,
    Order::Even,
    Order::Lag,
    Order::Lag,
    Order::Even,
    Order::Lag,
];

/// The transition curve for a part with `order` whose value is `rising` or falling.
#[must_use]
pub fn transition_curve(order: Order, rising: bool) -> &'static Curve {
    match (order, rising) {
        (Order::Even, _) => &EVEN,
        (Order::Lead, true) | (Order::Lag, false) => &EARLY,
        (Order::Lead, false) | (Order::Lag, true) => &LATE,
    }
}

/// The state `t` of the way through a transition from `from` to `to`: each fraction follows its
/// own curve, the wind blends evenly. `t` is clamped to `0..=1`; at 0 the result is `from`, at 1
/// it is `to`.
#[must_use]
pub fn blend(from: &RheoState, to: &RheoState, t: Q16) -> RheoState {
    let t = t.clamp_unit();
    let a = from.fractions();
    let b = to.fractions();
    let mut out = a;
    for ((o, order), (x, y)) in out
        .iter_mut()
        .zip(FRACTION_ORDER.iter())
        .zip(a.iter().zip(b.iter()))
    {
        let s = transition_curve(*order, y > x).eval(t);
        *o = Q16::lerp(*x, *y, s);
    }
    RheoState::from_fractions(out, from.wind.lerp(to.wind, t))
}

#[cfg(test)]
mod tests {
    use super::{Curve, EARLY, LATE, blend};
    use crate::core::state::RheoState;
    use crate::units::Q16;

    #[test]
    fn curves_hold_their_ends() {
        assert_eq!(EARLY.eval(Q16(-5)), Q16::ZERO);
        assert_eq!(EARLY.eval(Q16(39_322)), Q16::ONE);
        assert_eq!(EARLY.eval(Q16::ONE), Q16::ONE);
        assert_eq!(LATE.eval(Q16(26_214)), Q16::ZERO);
        assert_eq!(LATE.eval(Q16(20_000)), Q16::ZERO);
        assert_eq!(LATE.eval(Q16::ONE), Q16::ONE);
        assert!(Curve::new(vec![]).is_err());
        assert!(Curve::new(vec![(Q16(5), Q16(0)), (Q16(5), Q16(1))]).is_err());
        let step = Curve::new(vec![(Q16(0), Q16(100)), (Q16(1000), Q16(300))]);
        assert_eq!(step.map(|c| c.eval(Q16(500))), Ok(Q16(200)));
    }

    #[test]
    fn clouds_lead_and_rain_follows() {
        let clear = RheoState::default();
        let rain = RheoState {
            cloud: Q16::ONE,
            rain: Q16::ONE,
            ..RheoState::default()
        };
        let half = Q16(32_768);
        let coming = blend(&clear, &rain, half);
        assert!(coming.cloud > coming.rain);
        let going = blend(&rain, &clear, half);
        assert!(going.cloud > going.rain);
        assert_eq!(blend(&clear, &rain, Q16::ZERO), clear);
        assert_eq!(blend(&clear, &rain, Q16::ONE), rain);
    }
}
