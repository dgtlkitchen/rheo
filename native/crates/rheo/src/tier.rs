//! Quality tiers (spec §5.4): low, medium, high, very high, ultra. Tiers change only GPU and
//! presentation costs, never what the simulation computes. Every module has one; WT-007 adds the per-module tier resources.

/// A quality tier. The ids are the strings `RheoRig.tier` holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    /// Low: the Steam Deck budget (spec §5.4, §5.11).
    Low,
    /// Medium, the default.
    #[default]
    Medium,
    /// High.
    High,
    /// Very high.
    VeryHigh,
    /// Ultra.
    Ultra,
}

impl Tier {
    /// Every tier, lowest first.
    pub const ALL: [Self; 5] = [
        Self::Low,
        Self::Medium,
        Self::High,
        Self::VeryHigh,
        Self::Ultra,
    ];

    /// The tier's id.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::VeryHigh => "very_high",
            Self::Ultra => "ultra",
        }
    }

    /// The tier with this id, or `None` for an unknown id.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::Tier;

    #[test]
    fn ids_round_trip() {
        for tier in Tier::ALL {
            assert_eq!(Tier::from_id(tier.id()), Some(tier));
        }
        assert_eq!(Tier::from_id("potato"), None);
    }
}
