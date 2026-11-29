//! Groove (combat FR-018, FR-019).

/// The Groove tier, ×1 to ×4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    pub fn tier(self) -> u8 {
        self.tier
    }

    /// Extra damage on every Attack hit: one per tier above ×1 (combat FR-019).
    pub fn damage_bonus(self) -> u32 {
        u32::from(self.tier - 1)
    }

    /// Settles one round (combat FR-018). `clean` is whether a card fired and
    /// every judged slot was Perfect or Good; `lost_hp` whether the player lost HP during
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
    fn a_clean_round_raises_the_tier_up_to_four() {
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
    fn losing_hp_resets_even_a_clean_round() {
        let mut g = at(3);
        g.settle(true, true);
        assert_eq!(g.tier(), 1);
    }

    #[test]
    fn each_tier_above_one_adds_a_point_of_damage() {
        assert_eq!(Groove::default().damage_bonus(), 0);
        assert_eq!(at(4).damage_bonus(), 3);
    }
}
