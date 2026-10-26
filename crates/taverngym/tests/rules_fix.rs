//! Rules the fork follows where the user's rulings differ from upstream (branch `rules-fix`).

mod common;
use common::*;

/// Every log line of the last simulated combat (needs `record_log`).
fn combat_log(g: &Game) -> Vec<String> {
    g.last_frames.iter().flat_map(|f| f.log.clone()).collect()
}

/// Which side's minion made the first attack of the last simulated combat.
fn first_attack_side(g: &Game) -> Option<char> {
    combat_log(g)
        .iter()
        .find(|l| l.contains(" attacks "))
        .and_then(|l| l.split("'s ").next())
        .and_then(|w| w.chars().last())
}

#[test]
fn first_attacker_ignores_tavern_tier() {
    // Same number of minions: random, whatever the Tavern Tiers are.
    let mut seen = [0; 2];
    for seed in 0..60 {
        let mut g = game(10_000 + seed);
        g.cfg.record_log = true;
        g.players[0].tier = 6;
        g.players[1].tier = 1;
        set_board(&mut g, 0, &["BG36_345"]);
        set_board(&mut g, 1, &["BG36_345"]);
        fight(&mut g);
        match first_attack_side(&g) {
            Some('0') => seen[0] += 1,
            Some('1') => seen[1] += 1,
            other => panic!("no first attack: {other:?}"),
        }
    }
    assert!(seen[0] > 0 && seen[1] > 0, "both sides go first sometimes: {seen:?}");
}
