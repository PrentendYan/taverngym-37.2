//! Player reports of 11-26: Polarization in a lobby without Magnetic Mechs, and Tavern spell
//! cost reductions on Ruthless Pursuer's (1)-cost Bounties.

mod common;
use common::*;
use taverngym::content::{gift_fits, is_bounty};

const POLARIZATION: &str = "BG36_MidGameEffect_000t65";
const GATE_AMALGAM: &str = "BG36_640";
const PURSUER: &str = "PREVIEW_045";
const MIRAGE: &str = "BG28_Reward_500";

// ---------------------------------------------------------------- Polarization

#[test]
fn polarization_is_not_offered_when_the_lobby_has_no_magnetic_mech() {
    let mut g = game(1126);
    g.turn = 6;
    g.players[0].tier = 4;
    let amalgam = db().get(cid(GATE_AMALGAM));
    // Report lobby: Beast, Elemental, Murloc, Pirate, Aberration (no Mech, no Undead).
    g.lobby_races = Races(
        Races::BEAST.0 | Races::ELEMENTAL.0 | Races::MURLOC.0 | Races::PIRATE.0 | Races::ABERRATION.0,
    );
    g.universe.retain(|c| !db().get(*c).races.intersects(Races::MECH));
    assert!(
        !g.with_recruit(0, |c| gift_fits(c, 0, cid(POLARIZATION), amalgam, 1)),
        "nothing to Magnetize: no Mech in the lobby"
    );
}

#[test]
fn polarization_still_fits_an_all_type_minion_when_magnetic_mechs_exist() {
    let mut g = game(1127);
    g.turn = 6;
    g.players[0].tier = 4;
    g.lobby_races = g.lobby_races.union(Races::MECH);
    if !g.universe.contains(&cid("BG_BOT_911")) {
        g.universe.push(cid("BG_BOT_911"));
    }
    let amalgam = db().get(cid(GATE_AMALGAM));
    assert!(g.with_recruit(0, |c| gift_fits(c, 0, cid(POLARIZATION), amalgam, 1)));
}

// ---------------------------------------------------------------- Bounty cost

#[test]
fn spell_cost_reductions_apply_to_ruthless_pursuers_one_cost_bounties() {
    let mut g = game(1128);
    g.players[0].gold = 10;
    g.players[0].rewards.push(cid(MIRAGE));
    set_board(&mut g, 0, &[PURSUER]);
    g.apply(0, Action::Sell(0)).unwrap();
    let bounties: Vec<usize> = g.players[0]
        .shop
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            matches!(s.item, Item::Spell { card, .. } if is_bounty(card)) && s.price == Some(1)
        })
        .map(|(i, _)| i)
        .collect();
    assert_eq!(bounties.len(), 2);
    for i in bounties {
        assert_eq!(g.slot_price(0, i).unwrap().0, 0, "Beyond the Mirage: (1) less");
    }
}

#[test]
fn ruthless_pursuers_bounties_cost_one_without_reductions() {
    let mut g = game(1129);
    g.players[0].gold = 10;
    set_board(&mut g, 0, &[PURSUER]);
    g.apply(0, Action::Sell(0)).unwrap();
    let prices: Vec<i32> = (0..g.players[0].shop.len())
        .filter(|i| g.players[0].shop[*i].price == Some(1))
        .map(|i| g.slot_price(0, i).unwrap().0)
        .collect();
    assert_eq!(prices, vec![1, 1]);
}
