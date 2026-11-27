//! Player report of 11-27: a Golden Dream Inquisitor ("deal 1 damage to your hero ... twice")
//! gave Timewarped Archimonde only one Tavern spell discount. The Golden hits the hero twice,
//! so each hit is rewound and discounts the next Tavern spell by (1).

mod common;
use common::*;

const GOLDEN_INQUISITOR: &str = "BG32_892_G";
const ARCHIMONDE: &str = "BG34_Giant_596";
const STAFF: &str = "BG28_886"; // Staff of Enrichment, Tavern spell

#[test]
fn a_golden_dream_inquisitor_hits_the_hero_twice() {
    let mut g = game(12);
    set_board(&mut g, 0, &[GOLDEN_INQUISITOR, ARCHIMONDE]);
    let hp = g.players[0].health + g.players[0].armor;
    give(&mut g, 0, STAFF);
    play_last(&mut g, 0);
    assert_eq!(g.players[0].health + g.players[0].armor, hp, "both hits rewound");
    assert_eq!(g.players[0].stats.spell_discount_next, 2, "one discount per hit");
}
