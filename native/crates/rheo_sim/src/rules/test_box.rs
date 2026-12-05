//! `test_box`: the stand-in plugin rule (RQ-75).
//!
//! An axis-aligned box in world mm. Every body whose origin is inside (`min <= p < max` on each
//! axis) gets the same integer impulse every step, and a body that enters or leaves emits a
//! `test_box` event (parameter 0: 1 entered, 0 left). It is off until configured. It lets the
//! adapter, the fixed order, events and state be tested before WT-085 builds the first real rule,
//! and serves as a minimal example of a rule.

use crate::error::{DataProblem, SimError};
use crate::rules::body::QuantBody;
use crate::rules::events::EventKind;
use crate::rules::impulse::BodyImpulse;
use crate::rules::step::{StepContext, StepOutput};
use crate::rules::{Rule, RuleId};
use crate::units::{AngImpulse, BodyId, GMmPerTick, Mm};

/// The box and its impulse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TestBoxConfig {
    /// The low corner, inclusive.
    pub min: [Mm; 3],
    /// The high corner, exclusive.
    pub max: [Mm; 3],
    /// The impulse each body inside gets per step.
    pub impulse: [GMmPerTick; 3],
}

impl TestBoxConfig {
    /// Whether `p` is inside.
    #[must_use]
    pub fn contains(&self, p: &[Mm; 3]) -> bool {
        self.min
            .iter()
            .zip(&self.max)
            .zip(p)
            .all(|((lo, hi), c)| lo <= c && c < hi)
    }
}

/// The rule: its configuration and the bodies inside after the last step, by id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TestBox {
    config: Option<TestBoxConfig>,
    inside: Vec<BodyId>,
}

impl TestBox {
    /// Switches the rule on with `config`, or off with `None`. Switching off forgets who was
    /// inside.
    pub fn configure(&mut self, config: Option<TestBoxConfig>) {
        self.config = config;
        if self.config.is_none() {
            self.inside.clear();
        }
    }

    /// The configuration, if on.
    #[must_use]
    pub fn config(&self) -> Option<TestBoxConfig> {
        self.config
    }
}

impl Rule for TestBox {
    fn id(&self) -> RuleId {
        RuleId::TestBox
    }

    fn step(
        &mut self,
        _ctx: &StepContext,
        bodies: &[QuantBody],
        out: &mut StepOutput,
    ) -> Result<(), SimError> {
        let Some(config) = self.config else {
            return Ok(());
        };
        let impulse = BodyImpulse {
            linear: config.impulse,
            angular: [AngImpulse(0); 3],
        };
        let mut now_inside = Vec::new();
        for (index, body) in bodies.iter().enumerate() {
            let inside = config.contains(&body.position);
            let was_inside = self.inside.binary_search(&body.id).is_ok();
            if inside {
                out.add_impulse(index, &impulse)?;
                now_inside.push(body.id);
            }
            if inside != was_inside {
                out.push_event(
                    EventKind::TestBox.code(),
                    body.id,
                    body.owner,
                    0,
                    [i32::from(inside), 0],
                );
            }
        }
        self.inside = now_inside;
        Ok(())
    }

    /// `on` (0 or 1), min xyz, max xyz, impulse xyz, count, ids inside.
    fn write_state(&self, out: &mut Vec<i64>) {
        let config = self.config.unwrap_or_default();
        out.push(i64::from(self.config.is_some()));
        out.extend(config.min.iter().map(|c| c.0));
        out.extend(config.max.iter().map(|c| c.0));
        out.extend(config.impulse.iter().map(|c| c.0));
        out.push(i64::try_from(self.inside.len()).unwrap_or(i64::MAX));
        out.extend(self.inside.iter().map(|id| i64::from(id.0)));
    }

    fn read_state(&mut self, data: &[i64]) -> Result<(), SimError> {
        let wrong = || SimError::data("state test_box", DataProblem::WrongSize);
        let invalid = || SimError::data("state test_box", DataProblem::Invalid);
        let (head, ids) = data.split_at_checked(11).ok_or_else(wrong)?;
        let [on, x0, y0, z0, x1, y1, z1, ix, iy, iz, n] =
            <[i64; 11]>::try_from(head).map_err(|_| wrong())?;
        if usize::try_from(n).ok() != Some(ids.len()) {
            return Err(wrong());
        }
        let mut inside = Vec::with_capacity(ids.len());
        for id in ids {
            let id = BodyId(u32::try_from(*id).map_err(|_| invalid())?);
            if inside.last().is_some_and(|last| *last >= id) {
                return Err(invalid());
            }
            inside.push(id);
        }
        self.config = match on {
            // Off: the rest of the section is zero and nobody is inside, as `write_state` writes.
            0 if head.iter().skip(1).all(|v| *v == 0) => None,
            1 => Some(TestBoxConfig {
                min: [Mm(x0), Mm(y0), Mm(z0)],
                max: [Mm(x1), Mm(y1), Mm(z1)],
                impulse: [GMmPerTick(ix), GMmPerTick(iy), GMmPerTick(iz)],
            }),
            _ => return Err(invalid()),
        };
        self.inside = inside;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{TestBox, TestBoxConfig};
    use crate::rules::Rule;
    use crate::units::{GMmPerTick, Mm};

    #[test]
    fn box_is_half_open() {
        let config = TestBoxConfig {
            min: [Mm(0); 3],
            max: [Mm(10); 3],
            impulse: [GMmPerTick(0); 3],
        };
        assert!(config.contains(&[Mm(0); 3]));
        assert!(!config.contains(&[Mm(10), Mm(0), Mm(0)]));
        assert!(!config.contains(&[Mm(-1), Mm(0), Mm(0)]));
    }

    #[test]
    fn state_refuses_unsorted_ids_and_bad_lengths() {
        let mut rule = TestBox::default();
        let mut data = vec![1, 0, 0, 0, 5, 5, 5, 0, 1, 0, 2, 4, 3];
        assert!(rule.read_state(&data).is_err());
        data.truncate(12);
        assert!(rule.read_state(&data).is_err());
        assert!(rule.read_state(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
        assert!(rule.read_state(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).is_ok());
        assert!(rule.read_state(&[0, 0, 0, 0, 5, 5, 5, 0, 0, 0, 0]).is_err());
        assert!(
            rule.read_state(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 4])
                .is_err()
        );
        assert_eq!(rule.config(), None);
    }
}
