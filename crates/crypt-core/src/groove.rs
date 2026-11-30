//! Groove (combat FR-018, FR-019).

/// The Groove tier, ×1 to ×4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Groove {
    tier: u8,
}

pub const MAX_TIER: u8 = 4;

impl Default for Groove {
    fn default() -> Self {
        Groove { tier: 1 }
    }
}

impl Groove {
    /// A Groove at `tier`, for tests.
    #[cfg(test)]
    pub(crate) const fn at(tier: u8) -> Self {
        Groove { tier }
    }

    pub fn tier(self) -> u8 {
        self.tier
    }

    /// Extra damage on every Attack hit: one per tier above ×1 (combat FR-019).
    pub fn damage_bonus(self) -> u32 {
        u32::from(self.tier - 1)
    }

    /// One tier higher, capped at ×4 (card-rewards FR-011).
    pub fn raised(self) -> Self {
        Groove {
            tier: (self.tier + 1).min(MAX_TIER),
        }
    }

    /// Settles one measure (combat FR-018). `clean` is whether every judged
    /// note was Perfect or Good; `lost_hp` whether the player lost HP during
    /// it, which overrides everything else.
    pub fn settle(&mut self, clean: bool, lost_hp: bool) {
        self.tier = if lost_hp {
            1
        } else if clean {
            (self.tier + 1).min(MAX_TIER)
        } else {
            (self.tier - 1).max(1)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(tier: u8) -> Groove {
        Groove { tier }
    }

    #[test]
    fn a_clean_measure_raises_the_tier_up_to_four() {
        let mut g = Groove::default();
        g.settle(true, false);
        assert_eq!(g.tier(), 2);
        let mut g = at(4);
        g.settle(true, false);
        assert_eq!(g.tier(), 4);
    }

    #[test]
    fn a_miss_lowers_the_tier_down_to_one() {
        let mut g = at(3);
        g.settle(false, false);
        assert_eq!(g.tier(), 2);
        let mut g = Groove::default();
        g.settle(false, false);
        assert_eq!(g.tier(), 1);
    }

    #[test]
    fn losing_hp_resets_even_a_clean_measure() {
        let mut g = at(3);
        g.settle(true, true);
        assert_eq!(g.tier(), 1);
    }

    #[test]
    fn raising_stops_at_four_and_tiers_order() {
        assert_eq!(at(2).raised(), at(3));
        assert_eq!(at(4).raised(), at(4));
        assert!(at(1) < at(2));
    }

    #[test]
    fn each_tier_above_one_adds_a_point_of_damage() {
        assert_eq!(Groove::default().damage_bonus(), 0);
        assert_eq!(at(4).damage_bonus(), 3);
    }
}
