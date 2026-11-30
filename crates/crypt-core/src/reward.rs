//! Card rewards between rooms (card-rewards).

use crate::card::{Card, Style};
use crate::rng::SplitMix64;

/// card-rewards FR-003: one card from each style's pool, each with equal
/// chance, in the order Groove, Syncopation, Control.
pub fn offer(rng: &mut SplitMix64) -> [Card; 3] {
    Style::ALL.map(|style| {
        let pool = style.pool();
        pool[rng.below(pool.len())]
    })
}

/// The seed of the offer after room `room` (0-based), derived from the
/// run's seed (card-rewards FR-003).
pub fn offer_seed(run_seed: u64, room: usize) -> u64 {
    (run_seed ^ 0xC0FF_EE00_D15C_0BA1)
        .wrapping_add((room as u64 + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93))
}

/// A group of the deck list: the starter cards (`None`) or one style's cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckGroup {
    pub style: Option<Style>,
    /// Each card once, with its copies, in the order first met in the deck.
    pub cards: Vec<(Card, usize)>,
}

/// card-rewards FR-007: the deck grouped for the end of the run, starter
/// cards first, then each style that has cards, in style order.
pub fn deck_list(deck: &[Card]) -> Vec<DeckGroup> {
    std::iter::once(None)
        .chain(Style::ALL.map(Some))
        .filter_map(|style| {
            let mut cards: Vec<(Card, usize)> = Vec::new();
            for &card in deck.iter().filter(|c| c.style() == style) {
                match cards.iter_mut().find(|(c, _)| *c == card) {
                    Some((_, n)) => *n += 1,
                    None => cards.push((card, 1)),
                }
            }
            (!cards.is_empty()).then_some(DeckGroup { style, cards })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Card::*;
    use crate::card::starter_deck;

    #[test]
    fn an_offer_holds_one_card_of_each_style_in_order() {
        for seed in 0..200 {
            let cards = offer(&mut SplitMix64::new(seed));
            let styles = cards.map(Card::style);
            assert_eq!(styles, Style::ALL.map(Some));
        }
    }

    #[test]
    fn every_pool_card_can_be_offered_and_the_seed_decides() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..500 {
            seen.extend(offer(&mut SplitMix64::new(seed)));
        }
        let pool: usize = Style::ALL.map(|s| s.pool().len()).iter().sum();
        assert_eq!(seen.len(), pool);
        let a = offer(&mut SplitMix64::new(offer_seed(9, 0)));
        assert_eq!(a, offer(&mut SplitMix64::new(offer_seed(9, 0))));
        let differs = (1..20).any(|room| offer(&mut SplitMix64::new(offer_seed(9, room))) != a);
        assert!(differs, "later rooms offer other cards");
    }

    #[test]
    fn the_deck_list_puts_the_starter_first_then_each_style() {
        let mut deck = starter_deck();
        deck.extend([Clave, GhostNote, Clave]);
        let list = deck_list(&deck);
        assert_eq!(
            list,
            [
                DeckGroup {
                    style: None,
                    cards: vec![
                        (StickStrike, 4),
                        (GuardRoll, 3),
                        (KickDrum, 1),
                        (SnareRoll, 1),
                        (DrumFill, 1)
                    ],
                },
                DeckGroup {
                    style: Some(Style::Groove),
                    cards: vec![(GhostNote, 1)],
                },
                DeckGroup {
                    style: Some(Style::Syncopation),
                    cards: vec![(Clave, 2)],
                },
            ]
        );
    }
}
