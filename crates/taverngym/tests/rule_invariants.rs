//! Rule-level invariants from card AH (invariants::check): states that break a game rule,
//! not just the data structure.

use serde_json::json;
use taverngym::inject::game_from_json;
use taverngym::invariants::check;

fn violations(state: serde_json::Value) -> Vec<String> {
    let g = game_from_json(&json!({"seed": 1, "state": state})).unwrap();
    check(&g)
}

fn has(v: &[String], what: &str) -> bool {
    v.iter().any(|x| x.contains(what))
}

#[test]
fn no_trinket_before_turn_5() {
    let early =
        violations(json!({"turn": 4, "players": {"0": {"trinkets": ["@BG30_MagicItem_434"]}}}));
    assert!(has(&early, "trinket before turn 5"), "{early:?}");
    let offer = violations(
        json!({"turn": 3, "players": {"0": {"pending": [{"Trinket": {"options": ["@BG30_MagicItem_434"]}}]}}}),
    );
    assert!(has(&offer, "trinket before turn 5"), "{offer:?}");
    let ok =
        violations(json!({"turn": 6, "players": {"0": {"trinkets": ["@BG30_MagicItem_434"]}}}));
    assert!(!has(&ok, "trinket before turn 5"), "{ok:?}");
}

#[test]
fn upgrade_cost_is_not_negative() {
    let v = violations(json!({"turn": 3, "players": {"0": {"upgrade_cost": -1}}}));
    assert!(has(&v, "upgrade cost -1"), "{v:?}");
}

#[test]
fn hero_power_uses_stay_within_the_limit() {
    let hero = json!({"powers": [{"card": "@TB_BaconShop_HP_041", "uses_turn": 2}]});
    let v = violations(json!({"turn": 3, "players": {"0": hero}}));
    assert!(has(&v, "Hero Power used 2 times"), "{v:?}");
    let once = json!({"powers": [{"card": "@TB_BaconShop_HP_041", "uses_turn": 1}]});
    let v = violations(json!({"turn": 3, "players": {"0": once}}));
    assert!(!has(&v, "Hero Power used"), "{v:?}");
    // Sous Chef Sticker: one extra use.
    let sticker = json!({"trinkets": ["@BG35_MagicItem_801"],
        "powers": [{"card": "@TB_BaconShop_HP_041", "uses_turn": 2}]});
    let v = violations(json!({"turn": 6, "players": {"0": sticker}}));
    assert!(!has(&v, "Hero Power used"), "{v:?}");
}

#[test]
fn a_fresh_game_breaks_none() {
    let v = violations(json!({}));
    assert!(v.is_empty(), "{v:?}");
}
