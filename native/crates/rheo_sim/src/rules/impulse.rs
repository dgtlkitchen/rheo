//! Integer impulse accumulation per body (RQ-76).
//!
//! Every rule adds to a body's [`BodyImpulse`] for the step; the adapter converts the sum once and
//! applies at most one linear and one angular impulse per body (spec §8.2, E21).

use crate::units::{AngImpulse, GMmPerTick};

/// Integers per record in the packed impulses a custom rule returns: body id, linear xyz
/// (g·mm per tick), angular xyz (g·mm²·turn16 per tick).
pub const IMPULSE_INTS: usize = 7;

/// One body's impulses for one step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BodyImpulse {
    /// Linear impulse, world axes.
    pub linear: [GMmPerTick; 3],
    /// Angular impulse, world axes.
    pub angular: [AngImpulse; 3],
}

impl BodyImpulse {
    /// Adds `other`, saturating per axis (a sum near ±2^63 is a broken rule, not a real force).
    pub fn add(&mut self, other: &Self) {
        for (a, b) in self.linear.iter_mut().zip(&other.linear) {
            a.0 = a.0.saturating_add(b.0);
        }
        for (a, b) in self.angular.iter_mut().zip(&other.angular) {
            a.0 = a.0.saturating_add(b.0);
        }
    }

    /// Whether there is any linear impulse.
    #[must_use]
    pub fn has_linear(&self) -> bool {
        self.linear.iter().any(|c| c.0 != 0)
    }

    /// Whether there is any angular impulse.
    #[must_use]
    pub fn has_angular(&self) -> bool {
        self.angular.iter().any(|c| c.0 != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::BodyImpulse;
    use crate::units::{AngImpulse, GMmPerTick};

    #[test]
    fn adds_per_axis_and_saturates() {
        let mut a = BodyImpulse {
            linear: [GMmPerTick(i64::MAX), GMmPerTick(1), GMmPerTick(0)],
            angular: [AngImpulse(0); 3],
        };
        let b = BodyImpulse {
            linear: [GMmPerTick(5), GMmPerTick(2), GMmPerTick(0)],
            angular: [AngImpulse(0), AngImpulse(-3), AngImpulse(0)],
        };
        a.add(&b);
        assert_eq!(
            a.linear,
            [GMmPerTick(i64::MAX), GMmPerTick(3), GMmPerTick(0)]
        );
        assert!(a.has_linear());
        assert!(a.has_angular());
        assert!(!BodyImpulse::default().has_linear());
    }
}
