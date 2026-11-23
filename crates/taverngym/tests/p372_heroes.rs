//! Tests of the patch 37.2 package `p372_heroes` (one test per card at least).

mod common;
#[allow(unused_imports)]
use common::*;
use taverngym::types::Races;

fn power(g: &Game, p: PlayerId) -> &taverngym::state::HeroPowerState {
    &g.players[p].powers[0]
}

fn start_of_turn(g: &mut Game, p: PlayerId) {
    g.with_recruit(p, |c| {
        c.run_player_hook(0, |s| s.start_of_turn, "start of turn")
    });
}

/// The tiers of the top Discover's options.
fn discover_tiers(g: &Game, p: PlayerId) -> Vec<u8> {
    let Some(Pending::Discover { options, .. }) = g.players[p].pending.last() else {
        panic!("expected a Discover")
    };
    options.iter().map(|i| db().get(i.card()).tier).collect()
}

#[test]
fn strategic_edge_discovers_a_tier_one_minion_improved_by_minions_bought_this_turn() {
    let mut g = game(37300);
    g.players[0].set_hero_power(0, cid("PREVIEW_300p"));
    g.players[0].gold = 20;
    g.apply(0, Action::HeroPower(0)).unwrap();
    let tiers = discover_tiers(&g, 0);
    assert!(!tiers.is_empty() && tiers.iter().all(|t| *t == 1), "{tiers:?}");
    g.apply(0, Action::Choose(0)).unwrap();
    // Next turn's use, after buying two minions: Tier 3.
    let mut g = game(37301);
    g.players[0].set_hero_power(0, cid("PREVIEW_300p"));
    g.players[0].gold = 20;
    g.players[0].tier = 3;
    for _ in 0..2 {
        let slot = g.players[0]
            .shop
            .iter()
            .position(|s| s.item.as_minion().is_some())
            .unwrap();
        g.apply(0, Action::Buy(slot)).unwrap();
    }
    g.apply(0, Action::HeroPower(0)).unwrap();
    let tiers = discover_tiers(&g, 0);
    assert!(!tiers.is_empty() && tiers.iter().all(|t| *t == 3), "{tiers:?}");
}

#[test]
fn strategic_edge_counts_minions_not_spells_and_starts_over_each_turn() {
    let mut g = game(37302);
    g.players[0].set_hero_power(0, cid("PREVIEW_300p"));
    let hp = cid("PREVIEW_300p");
    g.with_recruit(0, |c| {
        c.emit(taverngym::event::Event::Bought {
            side: 0,
            card: cid("BG28_897"),
            eid: 0,
            sid: 0,
            price: 1,
        })
    });
    assert_eq!(g.with_recruit(0, |c| c.turn_data(0, hp)), 0, "a spell");
    g.players[0].turn_data.push((hp, 9));
    end_turn_all(&mut g);
    assert_eq!(g.with_recruit(0, |c| c.turn_data(0, hp)), 0, "a new turn");
    // Capped at the highest regular Tier.
    g.players[0].turn_data.push((hp, 9));
    g.players[0].gold = 20;
    g.apply(0, Action::HeroPower(0)).unwrap();
    let tiers = discover_tiers(&g, 0);
    assert!(!tiers.is_empty() && tiers.iter().all(|t| *t == 6), "{tiers:?}");
}

#[test]
fn dawn_of_the_infinite_skips_turn_one_for_the_major_timewarp_and_locks_its_cards() {
    let mut g = game(37303);
    g.players[0].set_hero_power(0, cid("PREVIEW_301p"));
    assert_eq!(g.turn, 1);
    start_of_turn(&mut g, 0);
    assert_eq!(g.players[0].gold, 0);
    assert!(g.players[0].skipping, "the first turn is skipped");
    let Some(Pending::Timewarp {
        options,
        chronum,
        major,
    }) = g.players[0].pending.last().cloned()
    else {
        panic!("expected the Timewarp")
    };
    assert!(major, "the Major Timewarp");
    // Buy a minion from it, then leave.
    let i = options
        .iter()
        .position(|(item, cost)| item.as_minion().is_some() && *cost <= chronum)
        .expect("an affordable minion");
    let bought = options[i].0.card();
    g.apply(0, Action::Choose(i)).unwrap();
    if let Some(Pending::Timewarp { options, .. }) = g.players[0].pending.last().cloned() {
        g.apply(0, Action::Choose(options.len())).unwrap();
    }
    assert!(g.players[0].pending.is_empty());
    let hid = g.players[0]
        .hand
        .iter()
        .find(|h| h.item.card() == bought)
        .map(|h| h.hid)
        .expect("the bought card is in the hand");
    g.apply(0, Action::EndTurn).unwrap();
    let card = |g: &Game| g.players[0].hand.iter().find(|h| h.hid == hid).cloned().unwrap();
    assert!(card(&g).locked > 0 && card(&g).held, "locked after the visit");
    // A second start of turn does not visit again.
    start_of_turn(&mut g, 0);
    assert!(g.players[0].pending.is_empty());
    // Unlocked after 45 Gold spent.
    g.players[0].gold = 100;
    g.with_recruit(0, |c| c.spend_gold(0, 44));
    assert!(card(&g).locked > 0, "1 Gold left");
    assert_eq!(power(&g, 0).counter, 44);
    g.with_recruit(0, |c| c.spend_gold(0, 1));
    assert_eq!(card(&g).locked, 0, "unlocked");
    assert!(!card(&g).held);
}

#[test]
fn dawn_of_the_infinite_does_not_lock_cards_from_elsewhere() {
    let mut g = game(37304);
    g.players[0].set_hero_power(0, cid("PREVIEW_301p"));
    let before = give(&mut g, 0, "BG28_897");
    start_of_turn(&mut g, 0);
    // Leave without buying; a card arrives from elsewhere during the turn.
    if let Some(Pending::Timewarp { options, .. }) = g.players[0].pending.last().cloned() {
        g.apply(0, Action::Choose(options.len())).unwrap();
    }
    let later = give(&mut g, 0, "BG36_345");
    g.apply(0, Action::EndTurn).unwrap();
    for hid in [before, later] {
        let h = g.players[0].hand.iter().find(|h| h.hid == hid).unwrap();
        assert_eq!(h.locked, 0, "not bought in the Timewarp");
    }
}

/// 37.2 lobby limits (opt-in `hero_lobby_37_2`).
#[test]
fn hero_lobby_limits_of_37_2() {
    let lobby = |seed: u64, p372: bool| {
        let cfg = RulesConfig {
            aberration_forced: true,
            hero_lobby_37_2: p372,
            ..RulesConfig::default()
        };
        Game::new(seed, cfg)
    };
    let seed = (0..500u64)
        .find(|s| lobby(*s, false).lobby_races.intersects(Races::PIRATE))
        .expect("a lobby with Pirates and Aberrations");
    let ids = |g: &Game| -> Vec<String> { g.lobby_heroes().map(|c| c.id.clone()).collect() };
    let old = ids(&lobby(seed, false));
    let new = ids(&lobby(seed, true));
    for h in ["TB_BaconShop_HERO_27", "TB_BaconShop_HERO_49"] {
        assert!(old.contains(&h.to_string()), "{h} in a 36.6.3 Pirate lobby");
        assert!(!new.contains(&h.to_string()), "{h} out of a 37.2 Pirate lobby");
    }
    for h in ["BG34_HERO_000", "BG34_HERO_004"] {
        assert!(!old.contains(&h.to_string()), "{h} out of a 36.6.3 Aberration lobby");
        assert!(new.contains(&h.to_string()), "{h} back in a 37.2 Aberration lobby");
    }
    // The default stays 36.6.3: the same lobby, the same random stream.
    assert_eq!(lobby(seed, false).lobby_races, lobby(seed, true).lobby_races);
}
