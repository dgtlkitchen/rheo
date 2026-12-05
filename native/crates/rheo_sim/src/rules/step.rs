//! One step: the plugin's rules in the fixed order, producing impulses and events (spec §8.2).
//!
//! The adapter calls [`World::begin`] with the quantised bodies, lets the custom rules add to the
//! [`StepOutput`], then calls [`World::finish`], which caps the events and gives them their tick
//! and ids. [`World::step`] does both with no custom rules.

use crate::data::kinds::AnyKind;
use crate::error::{DataProblem, SimError};
use crate::rules::body::QuantBody;
use crate::rules::caps::{Caps, Counters};
use crate::rules::env_state::{CORE_SECTION, EnvState, StateWriter, read_sections};
use crate::rules::events::EnvEvent;
use crate::rules::impulse::BodyImpulse;
use crate::rules::test_box::TestBox;
use crate::rules::{Rule, RuleId};
use crate::units::{BodyId, Dir8, MmPerTick, OwnerId, Tick};

/// What every rule may read in a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepContext {
    /// The step's tick.
    pub tick: Tick,
    /// Where the wind blows to; `None` is calm.
    pub wind_dir: Option<Dir8>,
    /// Wind speed.
    pub wind_speed: MmPerTick,
}

/// One step's results: an impulse per body (in body order) and the events in run order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepOutput {
    /// One entry per body of the step, in the same order.
    pub impulses: Vec<BodyImpulse>,
    /// Events in the order the rules pushed them.
    pub events: Vec<EnvEvent>,
}

impl StepOutput {
    /// Adds `impulse` to the body at `index`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] when there is no such body.
    pub fn add_impulse(&mut self, index: usize, impulse: &BodyImpulse) -> Result<(), SimError> {
        self.impulses
            .get_mut(index)
            .ok_or(SimError::OutOfRange("body index"))?
            .add(impulse);
        Ok(())
    }

    /// Pushes an event; [`World::finish`] fills its tick and id (`World::begin` already sets the
    /// tick of the plugin rules' events, so custom rules see it).
    pub fn push_event(
        &mut self,
        kind: i32,
        body: BodyId,
        owner: OwnerId,
        size_class: i32,
        params: [i32; 2],
    ) {
        self.events.push(EnvEvent {
            tick: Tick(0),
            kind,
            event_id: 0,
            body,
            owner,
            size_class,
            params,
        });
    }
}

/// Why [`World::load`] refused a data kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The rule that uses this kind is not built yet.
    NotBuilt(RuleId),
    /// No plugin rule uses this kind (`SPOT` is the game's, `GRND` the field's).
    NotARuleKind,
}

/// The plugin's rules and the environment state.
#[derive(Clone, Debug, Default)]
pub struct World {
    /// The caps.
    pub caps: Caps,
    /// Events dropped by the cap.
    pub counters: Counters,
    /// The step's own state.
    pub env: EnvState,
    /// The stand-in rule (RQ-75).
    pub test_box: TestBox,
}

impl World {
    /// Runs the plugin's rules over `bodies`, in [`RuleId::ORDER`].
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] when `bodies` are not sorted by strictly rising id, and any error
    /// a rule returns. Nothing in `self` but the rules' own state changes before the error.
    pub fn begin(&mut self, tick: Tick, bodies: &[QuantBody]) -> Result<StepOutput, SimError> {
        if bodies.windows(2).any(|w| match w {
            [a, b] => a.id >= b.id,
            _ => false,
        }) {
            return Err(SimError::OutOfRange("body order"));
        }
        let ctx = StepContext {
            tick,
            wind_dir: self.env.wind_dir,
            wind_speed: self.env.wind_speed,
        };
        let mut out = StepOutput {
            impulses: vec![BodyImpulse::default(); bodies.len()],
            events: Vec::new(),
        };
        for id in RuleId::ORDER {
            match id {
                RuleId::TestBox => self.test_box.step(&ctx, bodies, &mut out)?,
                // Filled by WT-085 to WT-088.
                RuleId::Valve
                | RuleId::WaterVolume
                | RuleId::ForceCone
                | RuleId::Spill
                | RuleId::Fire => {}
            }
        }
        for event in &mut out.events {
            event.tick = tick;
        }
        Ok(out)
    }

    /// Caps the events (keeping the first in run order), gives them `tick` and running ids, and
    /// records `tick` as the last step.
    pub fn finish(&mut self, tick: Tick, out: &mut StepOutput) {
        if out.events.len() > self.caps.events {
            let cut = out.events.len().saturating_sub(self.caps.events);
            self.counters.dropped_events = self
                .counters
                .dropped_events
                .saturating_add(u64::try_from(cut).unwrap_or(u64::MAX));
            out.events.truncate(self.caps.events);
        }
        for event in &mut out.events {
            event.tick = tick;
            event.event_id = self.env.next_event_id;
            self.env.next_event_id = if self.env.next_event_id == i32::MAX {
                0
            } else {
                self.env.next_event_id.saturating_add(1)
            };
        }
        self.env.last_tick = tick;
    }

    /// [`Self::begin`] then [`Self::finish`], with no custom rules.
    ///
    /// # Errors
    ///
    /// As [`Self::begin`].
    pub fn step(&mut self, tick: Tick, bodies: &[QuantBody]) -> Result<StepOutput, SimError> {
        let mut out = self.begin(tick, bodies)?;
        self.finish(tick, &mut out);
        Ok(out)
    }

    /// The packed environment state (`env_state`): the core, then each built rule's section.
    #[must_use]
    pub fn write_state(&self) -> Vec<i64> {
        let mut w = StateWriter::default();
        w.section(CORE_SECTION, &self.env.to_ints());
        let mut data = Vec::new();
        self.test_box.write_state(&mut data);
        w.section(RuleId::TestBox.section(), &data);
        w.finish()
    }

    /// Replaces the environment state with `state`. Nothing changes on an error.
    ///
    /// # Errors
    ///
    /// [`SimError::Data`] when `state` is not one [`Self::write_state`] writes, or names a
    /// section no built rule owns.
    pub fn read_state(&mut self, state: &[i64]) -> Result<(), SimError> {
        let mut env = None;
        let mut test_box = TestBox::default();
        for (id, data) in read_sections(state)? {
            if id == CORE_SECTION {
                env = Some(EnvState::from_ints(data)?);
            } else if id == RuleId::TestBox.section() {
                test_box.read_state(data)?;
            } else {
                return Err(SimError::data("state section id", DataProblem::Unknown));
            }
        }
        self.env = env.ok_or(SimError::data("state core", DataProblem::Truncated))?;
        self.test_box = test_box;
        Ok(())
    }

    /// Hands a decoded `.ovcd` kind to the rule that uses it (RQ-79).
    ///
    /// # Errors
    ///
    /// [`Refused`] until that rule is built, or when no rule uses the kind.
    pub fn load(&mut self, kind: &AnyKind) -> Result<(), Refused> {
        match kind {
            AnyKind::Wvol(_) => Err(Refused::NotBuilt(RuleId::WaterVolume)),
            AnyKind::Fcon(_) => Err(Refused::NotBuilt(RuleId::ForceCone)),
            AnyKind::Spil(_) => Err(Refused::NotBuilt(RuleId::Spill)),
            AnyKind::Fire(_) => Err(Refused::NotBuilt(RuleId::Fire)),
            AnyKind::Spot(_) | AnyKind::Grnd(_) => Err(Refused::NotARuleKind),
        }
    }
}
