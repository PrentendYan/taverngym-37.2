//! Patch 37.2 fuzz findings (p372-fuzzfix).

mod common;
use common::*;

const DREAM_INQUISITOR: &str = "BG32_892"; // a Tavern spell cast deals 1 damage to your hero
const UNTAMED_SORCERY: &str = "BG28_Reward_514"; // start of turn: cast 5 random Tavern spells

/// fuzz372 tw seed 6015855: a hero died in the recruit phase, the combat round it started
/// ran on into the next turn, and a start-of-turn effect (Dream Inquisitor + spells cast by
/// Yogg-Tastic Pastry) took another hero below 0 Health; nobody eliminated it.
#[test]
fn a_hero_killed_at_the_start_of_the_next_turn_is_eliminated_too() {
    let mut g = game(6015855);
    set_board(&mut g, 2, &[DREAM_INQUISITOR]);
    g.players[2].rewards.push(cid(UNTAMED_SORCERY));
    g.players[2].health = 1;
    g.players[2].armor = 0;
    for p in 1..8 {
        g.apply(p, Action::EndTurn).unwrap();
    }
    let turn = g.turn;
    // The last seat dies in its recruit phase (Lich Baz'hial's power): the round is fought.
    g.players[0].health = 2;
    g.players[0].armor = 0;
    g.players[0].gold = 10;
    g.set_hero_power(0, 0, cid("TB_BaconShop_HP_049"));
    g.apply(0, Action::HeroPower(0)).unwrap();
    if !g.players[0].pending.is_empty() {
        g.apply(0, Action::Choose(0)).unwrap();
    }
    assert!(!g.players[0].alive);
    assert_eq!(g.turn, turn + 1, "the round was fought and the next turn began");
    assert!(g.players[2].health <= 0, "Untamed Sorcery's spells hurt p2 through Dream Inquisitor");
    assert!(!g.players[2].alive, "eliminated at once");
    assert!(taverngym::invariants::check(&g).is_empty(), "{:?}", taverngym::invariants::check(&g));
}
