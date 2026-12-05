//! `register_rule(id, rule)`: custom rules from GDScript or another GDExtension (spec §8.2).
//!
//! A rule is any `Object` with a method
//! `step(tick: int, states: PackedInt64Array, proxies: PackedInt64Array, events: RheoEnvEvents)
//! -> PackedInt64Array`. It runs once per step after the plugin's rules, in the order the rules
//! were registered. `states` holds 22 integers per body and `proxies` 40 (see `RheoPhysics`
//! constants); the result holds 7 integers per impulse: body id, linear xyz (g·mm per tick),
//! angular xyz (g·mm²·turn16 per tick).

use godot::builtin::{GString, PackedInt64Array, PackedStringArray, StringName, Variant};
use godot::meta::ToGodot;
use godot::obj::WithBaseField;
use godot::prelude::{Gd, Object, godot_api};
use rheo_sim::rules::body::QuantBody;
use rheo_sim::rules::impulse::{BodyImpulse, IMPULSE_INTS};
use rheo_sim::units::{AngImpulse, BodyId, GMmPerTick, Tick};

use super::RheoPhysics;
use super::env_events::RheoEnvEvents;

/// The registered rules in registration order.
#[derive(Default)]
pub struct CustomRules {
    rules: Vec<(StringName, Gd<Object>)>,
}

impl CustomRules {
    /// Whether no rule is registered.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Removes rules whose object was freed; returns their ids.
    fn drop_freed(&mut self) -> Vec<StringName> {
        let mut freed = Vec::new();
        self.rules.retain(|(id, rule)| {
            let alive = rule.is_instance_valid();
            if !alive {
                freed.push(id.clone());
            }
            alive
        });
        freed
    }
}

/// Parses a rule's impulses and adds them to `impulses` (one per body, in body order).
///
/// # Errors
///
/// A message for a wrong length or an unknown body id; nothing is added then.
pub fn add_impulses(
    packed: &[i64],
    bodies: &[QuantBody],
    impulses: &mut [BodyImpulse],
) -> Result<(), String> {
    if !packed.len().is_multiple_of(IMPULSE_INTS) {
        return Err(format!("impulses have {IMPULSE_INTS} integers each"));
    }
    let mut parsed = Vec::new();
    let (records, _) = packed.as_chunks::<IMPULSE_INTS>();
    for &[id, lx, ly, lz, ax, ay, az] in records {
        let index = u32::try_from(id)
            .ok()
            .and_then(|id| bodies.binary_search_by_key(&BodyId(id), |b| b.id).ok())
            .ok_or_else(|| format!("impulse for body {id}, which is not registered"))?;
        let impulse = BodyImpulse {
            linear: [GMmPerTick(lx), GMmPerTick(ly), GMmPerTick(lz)],
            angular: [AngImpulse(ax), AngImpulse(ay), AngImpulse(az)],
        };
        parsed.push((index, impulse));
    }
    for (index, impulse) in parsed {
        if let Some(slot) = impulses.get_mut(index) {
            slot.add(&impulse);
        }
    }
    Ok(())
}

impl RheoPhysics {
    /// Calls every custom rule for `tick` with `bodies` and the open `events` batch, and adds
    /// their impulses to `impulses`. A failing rule is reported and adds nothing: its impulses
    /// are dropped and the events it pushed are taken back out of the batch.
    ///
    /// The rules run from a snapshot of the list, so a rule may call back into this node (queries,
    /// `get_quantised_states`, `register_rule`, `unregister_rule`); a change of the list takes
    /// effect at the next step. A rule whose object was freed is removed and reported.
    pub(super) fn run_custom_rules(
        &mut self,
        tick: Tick,
        bodies: &[QuantBody],
        impulses: &mut [BodyImpulse],
        events: &Gd<RheoEnvEvents>,
    ) {
        for id in self.custom.drop_freed() {
            self.fail(&format!("custom rule {id} was freed; it is unregistered"));
        }
        let mut states = Vec::new();
        let mut proxies = Vec::new();
        for body in bodies {
            body.write_state(&mut states);
            body.write_proxy(&mut proxies);
        }
        let args = [
            tick.0.to_variant(),
            PackedInt64Array::from(states.as_slice()).to_variant(),
            PackedInt64Array::from(proxies.as_slice()).to_variant(),
            events.to_variant(),
        ];
        let snapshot = self.custom.rules.clone();
        for (id, rule) in snapshot {
            let before = events.bind().len();
            // The guard lets the rule call back into this node while it runs.
            let result = {
                let _guard = self.base_mut();
                call(rule, &args)
            };
            let outcome =
                result.and_then(|packed| add_impulses(packed.as_slice(), bodies, impulses));
            if let Err(e) = outcome {
                events.clone().bind_mut().truncate(before);
                self.fail(&format!("custom rule {id}: {e}"));
            }
        }
    }
}

/// Calls `rule.step(...)` and checks the result type.
fn call(mut rule: Gd<Object>, args: &[Variant]) -> Result<PackedInt64Array, String> {
    let value = rule
        .try_call("step", args)
        .map_err(|e| format!("step failed: {e}"))?;
    value
        .try_to::<PackedInt64Array>()
        .map_err(|_| "step must return a PackedInt64Array".to_owned())
}

#[godot_api(secondary)]
impl RheoPhysics {
    /// Registers `rule` under `id`. It needs a `step(tick, states, proxies, events)` method that
    /// returns a `PackedInt64Array` (7 integers per impulse). Rules run after the plugin's rules,
    /// in registration order; registering an id again replaces the rule in its place. Returns
    /// whether it was registered (no `step` method, or the cap of 16 rules, refuse it).
    #[func]
    fn register_rule(&mut self, id: StringName, rule: Gd<Object>) -> bool {
        self.last_error = GString::new();
        if !rule.has_method("step") {
            self.fail(&format!("register_rule {id}: the rule has no step method"));
            return false;
        }
        if let Some(slot) = self.custom.rules.iter_mut().find(|(i, _)| *i == id) {
            slot.1 = rule;
            return true;
        }
        let cap = self.world.caps.custom_rules;
        if self.custom.rules.len() >= cap {
            self.fail(&format!("register_rule {id}: at most {cap} custom rules"));
            return false;
        }
        self.custom.rules.push((id, rule));
        true
    }

    /// Removes the rule `id`. Returns whether it was registered.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn unregister_rule(&mut self, id: StringName) -> bool {
        let before = self.custom.rules.len();
        self.custom.rules.retain(|(i, _)| *i != id);
        self.custom.rules.len() != before
    }

    /// The ids of the custom rules in the order they run.
    #[func]
    fn rule_ids(&self) -> PackedStringArray {
        self.custom
            .rules
            .iter()
            .map(|(id, _)| id.to_string().as_str().into())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use rheo_sim::rules::body::QuantBody;
    use rheo_sim::rules::impulse::BodyImpulse;
    use rheo_sim::units::{BodyId, GMmPerTick};

    use super::add_impulses;

    #[test]
    fn impulses_land_on_their_body_or_not_at_all() {
        let bodies = [
            QuantBody {
                id: BodyId(3),
                ..QuantBody::default()
            },
            QuantBody {
                id: BodyId(8),
                ..QuantBody::default()
            },
        ];
        let mut impulses = [BodyImpulse::default(); 2];
        assert!(add_impulses(&[8, 1, 2, 3, 0, 0, 0], &bodies, &mut impulses).is_ok());
        assert_eq!(
            impulses[1].linear,
            [GMmPerTick(1), GMmPerTick(2), GMmPerTick(3)]
        );
        // One bad record refuses the whole result.
        let bad = [3, 1, 0, 0, 0, 0, 0, 4, 1, 0, 0, 0, 0, 0];
        assert!(add_impulses(&bad, &bodies, &mut impulses).is_err());
        assert_eq!(impulses[0], BodyImpulse::default());
        assert!(add_impulses(&[3, 1], &bodies, &mut impulses).is_err());
    }
}
