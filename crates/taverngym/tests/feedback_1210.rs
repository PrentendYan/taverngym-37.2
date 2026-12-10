//! Patch 37.2.1 (official hotfix, 12-07; user 12-10: follow it).

mod common;
use common::*;

const TUMULTUOUS: &str = "PREVIEW_074";
const SR_SCOUT: &str = "PREVIEW_133";
const ZERUS: &str = "BG34_Giant_671";

/// 37.2.1: "Tumultuous Growth can no longer be cast by effects that cast random Tavern spells."
/// The spell those effects draw (`content::random_spell_to_cast`) is never Tumultuous Growth,
/// while a plain random Tavern spell still can be.
#[test]
fn random_casts_never_pick_tumultuous_growth() {
    let mut g = game(1210);
    g.players[0].tier = 6;
    let tg = cid(TUMULTUOUS);
    let (cast, plain) = g.with_recruit(0, |c| {
        let cast: Vec<CardId> = (0..600)
            .filter_map(|_| taverngym::content::random_spell_to_cast(c, |d| d.tier <= 6))
            .collect();
        let plain: Vec<CardId> = (0..600).filter_map(|_| c.random_spell(|d| d.tier <= 6)).collect();
        (cast, plain)
    });
    assert!(plain.contains(&tg), "Tumultuous Growth is in the spell pool");
    assert!(!cast.is_empty());
    assert!(!cast.contains(&tg), "never cast by a random-cast effect");
}

fn scout_discover_tiers(tier7: bool) -> Vec<u8> {
    let mut g = game(1211);
    g.turn = 12;
    g.players[0].tier = if tier7 { 7 } else { 6 };
    g.players[0].tier7 = tier7;
    set_board(&mut g, 0, &["BG36_345"]);
    let mut scout = minion(&mut g, 0, SR_SCOUT);
    scout.counter = 5; // 5 turns on the board: Tier 2 + 10, capped
    g.players[0].board.push(scout);
    g.apply(0, Action::Sell(1)).unwrap();
    let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
        panic!("a Discover, got {:?}", g.players[0].pending)
    };
    options.iter().map(|o| db().get(db().normal_of(o.card())).tier).collect()
}

/// 37.2.1: "When Tavern Tier 7 is unlocked, Timewarped Sr. Scout can improve up to Tier 7."
#[test]
fn sr_scout_improves_to_tier_7_once_it_is_unlocked() {
    let without = scout_discover_tiers(false);
    assert!(!without.is_empty() && without.iter().all(|t| *t == 6), "{without:?}");
    let with = scout_discover_tiers(true);
    assert!(!with.is_empty() && with.iter().all(|t| *t == 7), "{with:?}");
}

/// 37.2.1: "Timewarped Zerus can no longer transform into Timewarped Sr. Scout or minions with
/// Mission."
#[test]
fn zerus_never_offers_sr_scout_or_mission_minions() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..300 {
        let mut g = game(5000 + seed);
        set_board(&mut g, 0, &[ZERUS]);
        g.apply(0, Action::Activate(0)).unwrap();
        let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
            panic!("expected a choice")
        };
        for o in options {
            let n = db().normal_of(o.card());
            assert_ne!(n, cid(SR_SCOUT), "seed {seed}: Sr. Scout offered");
            assert!(
                taverngym::content::preview::mission_goal(n).is_none(),
                "seed {seed}: a Mission minion offered: {}",
                db().get(n).name
            );
            seen.insert(n);
        }
    }
    assert!(seen.len() >= 10, "the choice still has variety: {}", seen.len());
}
