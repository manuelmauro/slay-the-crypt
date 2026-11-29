//! Groove (combat FR-012).

/// The Groove tier (×1 to ×4) and the streak towards the next tier (0 to 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Groove {
    tier: u8,
    streak: u8,
}

pub const MAX_TIER: u8 = 4;
const STREAK_PER_TIER: u8 = 4;

impl Default for Groove {
    fn default() -> Self {
        Groove { tier: 1, streak: 0 }
    }
}

impl Groove {
    pub fn tier(self) -> u8 {
        self.tier
    }

    pub fn streak(self) -> u8 {
        self.streak
    }

    /// Settles one beat (combat FR-012). `clean` is whether the beat was
    /// graded Perfect or Good or was a held charge beat; `lost_hp` whether
    /// the player lost HP during it, which overrides everything else.
    pub fn settle(&mut self, clean: bool, lost_hp: bool) {
        if lost_hp {
            *self = Groove::default();
        } else if clean {
            self.streak += 1;
            if self.streak == STREAK_PER_TIER {
                self.tier = (self.tier + 1).min(MAX_TIER);
                self.streak = 0;
            }
        } else {
            self.tier = (self.tier - 1).max(1);
            self.streak = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(beats: &[(bool, bool)]) -> Groove {
        let mut g = Groove::default();
        for &(clean, lost) in beats {
            g.settle(clean, lost);
        }
        g
    }

    const CLEAN: (bool, bool) = (true, false);
    const MISS: (bool, bool) = (false, false);

    #[test]
    fn four_clean_beats_raise_the_tier_three_do_not() {
        // Wrong-answer: a tier per clean beat, or a tier every three.
        assert_eq!(after(&[CLEAN; 3]), Groove { tier: 1, streak: 3 });
        assert_eq!(after(&[CLEAN; 4]), Groove { tier: 2, streak: 0 });
        assert_eq!(after(&[CLEAN; 9]), Groove { tier: 3, streak: 1 });
    }

    #[test]
    fn the_tier_is_capped_at_four() {
        assert_eq!(after(&[CLEAN; 15]), Groove { tier: 4, streak: 3 });
        assert_eq!(after(&[CLEAN; 16]), Groove { tier: 4, streak: 0 });
    }

    #[test]
    fn a_miss_drops_one_tier_and_the_streak_not_everything() {
        // Wrong-answer: a miss that resets to ×1.
        let mut beats = vec![CLEAN; 10]; // ×3, streak 2
        beats.push(MISS);
        assert_eq!(after(&beats), Groove { tier: 2, streak: 0 });
    }

    #[test]
    fn a_miss_never_drops_below_one() {
        assert_eq!(after(&[MISS, MISS]), Groove { tier: 1, streak: 0 });
    }

    #[test]
    fn losing_hp_resets_to_one_even_on_a_clean_beat() {
        let mut beats = vec![CLEAN; 10];
        beats.push((true, true));
        assert_eq!(after(&beats), Groove { tier: 1, streak: 0 });
    }
}
