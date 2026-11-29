//! Player reports of 11-30.

mod common;
use common::*;
use taverngym::types::Races;

/// User ruling 11-30: Demonology (Rally: add a Fodder to your next 3 Refreshes) is not offered
/// in a lobby without Demons, even on a Demon of another type (a Demon / Elemental through the
/// Elementals).
#[test]
fn demonology_needs_demons_in_the_lobby() {
    use taverngym::content::gift_fits;
    let gift = cid("BG36_MidGameEffect_000t66");
    let demon = db().get(cid("BG26_174"));
    assert!(demon.races.intersects(Races::DEMON));
    let mut g = game(1130);
    g.lobby_races = Races(Races::DEMON.0 | Races::ELEMENTAL.0 | Races::MECH.0);
    assert!(g.with_recruit(0, |c| gift_fits(c, 0, gift, demon, 1)), "Demons in the lobby");
    g.lobby_races = Races(Races::DRAGON.0 | Races::ELEMENTAL.0 | Races::MECH.0 | Races::UNDEAD.0);
    assert!(!g.with_recruit(0, |c| gift_fits(c, 0, gift, demon, 1)), "no Demons in the lobby");
}

/// User 11-30: the opponent list shows each opponent's current Hero Powers.
#[test]
fn opponents_view_lists_current_hero_powers() {
    let mut g = game(1132);
    g.players[1].powers.clear();
    g.players[1].set_hero_power(0, cid("BG24_HERO_100p"));
    let v = taverngym::debug::public_view(&g, 0);
    let o = v["opponents"].as_array().unwrap().iter().find(|o| o["id"] == 1).unwrap();
    let ids: Vec<&str> = o["powers"].as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap()).collect();
    assert_eq!(ids, vec!["BG24_HERO_100p"]);
}
