//! User 12-11: C'Thun's Hero Power is no longer a paid power; it fires on its own at the end of
//! every turn.

mod common;
use common::*;

const CTHUN_HP: &str = "TB_BaconShop_HP_104";

#[test]
fn cthun_power_fires_at_end_of_turn_without_being_used() {
    let mut g = game(1211);
    g.set_hero_power(0, 0, cid(CTHUN_HP));
    g.players[0].pending.clear();
    set_board(&mut g, 0, &["BG36_345"]);
    g.turn = 3;
    let before = stats(&g, 0)[0];
    g.apply(0, Action::EndTurn).unwrap();
    let after = stats(&g, 0)[0];
    // turn 3: +1/+1, repeated 2 more times, all on the only friendly minion
    assert_eq!((after.0 - before.0, after.1 - before.1), (3, 3));
}

#[test]
fn cthun_power_cannot_be_used() {
    let mut g = game(1212);
    g.set_hero_power(0, 0, cid(CTHUN_HP));
    g.players[0].pending.clear();
    g.players[0].gold = 10;
    assert!(g.apply(0, Action::HeroPower(0)).is_err());
    assert_eq!(g.players[0].gold, 10);
}
