//! Patch-preview cards: every card of tools/overlays/preview.json is in the table, after the
//! frozen registry, with its golden form linked. Card effects get their own tests below.

mod common;
use common::*;
use taverngym::cards::{FROZEN_LEN, db};

fn preview_ids() -> Vec<String> {
    let spec: serde_json::Value =
        serde_json::from_str(include_str!("../../../tools/overlays/preview.json")).unwrap();
    spec["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn preview_cards_are_appended_and_linked() {
    let d = db();
    for id in preview_ids() {
        let c = d.id(&id);
        assert!(c.idx() >= FROZEN_LEN, "{id} inside the frozen registry");
        let card = d.get(c);
        if card.kind == taverngym::cards::CardKind::Minion {
            let g = card
                .golden
                .unwrap_or_else(|| panic!("{id} has no golden form"));
            assert_eq!(d.get(g).normal, Some(c), "{id}_G not linked back");
        }
    }
    let _ = game(1);
}

// ------------------------------------------------------------------ patch 37.2 new cards

const SKELETON: &str = "BG_ICC_026t";

/// Run the warband's end of turn effects (player 0).
fn eot(g: &mut Game) {
    g.with_recruit(0, |c| c.run_board_hook(0, |s| s.end_of_turn, 1, "end of turn"));
}

fn in_hand(g: &Game, id: &str) -> usize {
    let c = cid(id);
    g.players[0]
        .hand
        .iter()
        .filter(|h| h.item.card() == c)
        .count()
}

/// A game whose lobby has minion type `r`.
fn game_with(r: Races) -> Game {
    (1..200)
        .map(game)
        .find(|g| g.lobby_races.intersects(r))
        .unwrap()
}

#[test]
fn resilient_cards_and_the_two_gold_crewman() {
    let mut g = game(11);
    assert!(minion(&mut g, 0, "PREVIEW_029").has(Kw::RESILIENT));
    let imp = minion(&mut g, 0, "PREVIEW_031");
    assert!(imp.has(Kw::RESILIENT) && imp.has(Kw::TAUNT));
    let crew = minion(&mut g, 0, "PREVIEW_010");
    let other = minion(&mut g, 0, SKELETON);
    g.players[0].shop.clear();
    for m in [crew, other] {
        g.players[0]
            .shop
            .push(taverngym::state::ShopSlot::new(m.eid, Item::Minion(m)));
    }
    assert_eq!(g.slot_price(0, 0).unwrap().0, 2, "Cut-rate Crewman costs (2)");
    assert_eq!(g.slot_price(0, 1).unwrap().0, 3);
}

#[test]
fn invocations_buff_and_give_elementals_a_keyword_until_next_turn() {
    let mut g = game(12);
    // Driftaway Djinni (Elemental 6/5): gains +3/+4 when a friendly minion gains a Bonus Keyword.
    set_board(&mut g, 0, &["PREVIEW_014", SKELETON]);
    give(&mut g, 0, "PREVIEW_071");
    cast_on(&mut g, 0, 0);
    let d = &g.players[0].board[0];
    assert!(d.has(Kw::TAUNT) && d.temp_kw.has(Kw::TAUNT));
    assert_eq!((d.atk, d.hp), (6 + 3 + 3, 5 + 3 + 4));
    // Not an Elemental: the stats only, and no keyword gain for the Djinni.
    give(&mut g, 0, "PREVIEW_071");
    cast_on(&mut g, 0, 1);
    let s = &g.players[0].board[1];
    assert!(!s.has(Kw::TAUNT));
    assert_eq!(stats(&g, 0), vec![(12, 12), (1 + 3, 1 + 3)]);
    // Command the Elements: all four Invocations.
    give(&mut g, 0, "PREVIEW_067");
    play_last(&mut g, 0);
    for id in ["PREVIEW_070", "PREVIEW_071", "PREVIEW_072", "PREVIEW_073"] {
        assert_eq!(in_hand(&g, id), 1);
    }
}

#[test]
fn crafty_cookfire_mission_counts_new_bonus_keywords_once() {
    let mut g = game(13);
    set_board(&mut g, 0, &["PREVIEW_006", SKELETON, SKELETON]);
    let (a, b) = (g.players[0].board[1].eid, g.players[0].board[2].eid);
    g.with_recruit(0, |c| {
        for k in [Kw::TAUNT, Kw::DIVINE_SHIELD, Kw::REBORN, Kw::WINDFURY] {
            c.give_kw(a, k);
        }
        for k in [Kw::TAUNT, Kw::DIVINE_SHIELD, Kw::REBORN] {
            c.give_kw(b, k);
        }
        // A keyword it already has is not a gain.
        c.give_kw(b, Kw::TAUNT);
    });
    assert_eq!(in_hand(&g, "BG26_175"), 0, "7 gains so far");
    g.with_recruit(0, |c| c.give_kw(b, Kw::RESILIENT));
    assert_eq!(in_hand(&g, "BG26_175"), 1, "the 8th gain completes the Mission");
    g.with_recruit(0, |c| c.give_kw(b, Kw::VENOMOUS));
    assert_eq!(in_hand(&g, "BG26_175"), 1, "a Mission pays once");
}

#[test]
fn goldrinns_blessing_reaches_beasts_in_play_and_in_hand() {
    let mut g = game(14);
    set_board(&mut g, 0, &["PREVIEW_066", SKELETON]); // Young Mukla: a 1/1 Beast
    give(&mut g, 0, "PREVIEW_066");
    give(&mut g, 0, "PREVIEW_069");
    play_last(&mut g, 0);
    assert_eq!(stats(&g, 0), vec![(2, 2), (1, 1)]);
    let h = g.players[0].hand[0].item.as_minion().unwrap();
    assert_eq!((h.atk, h.hp), (2, 2));
    // A Beast made later has it too.
    assert_eq!(minion(&mut g, 0, "PREVIEW_066").atk, 2);
}

#[test]
fn unholy_ritual_gives_an_undead_a_skeleton_deathrattle() {
    let mut g = game(15);
    set_board(&mut g, 0, &[SKELETON]);
    set_board(&mut g, 1, &[SKELETON]);
    give(&mut g, 0, "PREVIEW_075");
    cast_on(&mut g, 0, 0);
    let mut c = combat_ctx(&mut g);
    let e = c.boards[0][0].eid;
    c.destroy(e);
    c.resolve_deaths();
    assert_eq!(c.boards[0].len(), 2, "two 1/1 Skeletons");
}

#[test]
fn scaled_sovereign_casts_dragonstorm_and_future_fighter_discounts_a_battlecry() {
    let mut g = game(16);
    set_board(&mut g, 0, &["PREVIEW_047", "PREVIEW_022"]); // Dragons 5/7 and 2/2
    g.players[0].gold = 10;
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].gold, 8);
    eot(&mut g);
    assert_eq!(stats(&g, 0), vec![(7, 9), (4, 4)]);
    assert_eq!(g.players[0].stats.battlecry_discount_next, 1);
    // The next Battlecry minion costs (1) less; a minion without one does not.
    let bc = minion(&mut g, 0, "PREVIEW_066");
    let plain = minion(&mut g, 0, SKELETON);
    g.players[0].shop.clear();
    for m in [bc, plain] {
        g.players[0]
            .shop
            .push(taverngym::state::ShopSlot::new(m.eid, Item::Minion(m)));
    }
    assert_eq!(g.slot_price(0, 0).unwrap().0, 2);
    assert_eq!(g.slot_price(0, 1).unwrap().0, 3);
    g.apply(0, Action::Buy(0)).unwrap();
    assert_eq!(g.players[0].stats.battlecry_discount_next, 0);
}

#[test]
fn crooked_banker_makes_the_tavern_cheaper() {
    let mut g = game(17);
    set_board(&mut g, 0, &["PREVIEW_007"]);
    g.players[0].gold = 10;
    let n = g.players[0].shop.len();
    assert!(n > 0);
    let before: Vec<i32> = (0..n).map(|i| g.slot_price(0, i).unwrap().0).collect();
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].gold, 9);
    for (i, b) in before.iter().enumerate() {
        assert_eq!(g.slot_price(0, i).unwrap().0, (b - 1).max(0));
    }
}

#[test]
fn pain_promoter_grows_with_the_damage_your_hero_took() {
    let mut g = game(18);
    set_board(&mut g, 0, &["PREVIEW_040"]);
    give(&mut g, 0, "PREVIEW_040");
    g.with_recruit(0, |c| c.hero_damage(0, 3));
    assert_eq!(stats(&g, 0), vec![(6 + 3, 3 + 6)]);
    let h = g.players[0].hand[0].item.as_minion().unwrap();
    assert_eq!((h.atk, h.hp), (9, 9));
}

#[test]
fn patron_gatherer_mission_pays_once_when_the_warband_is_full() {
    let mut g = game(19);
    set_board(
        &mut g,
        0,
        &["PREVIEW_042", SKELETON, SKELETON, SKELETON, SKELETON, SKELETON],
    );
    give(&mut g, 0, SKELETON);
    play_last(&mut g, 0);
    assert_eq!(stats(&g, 0)[0], (2 + 2, 3 + 1));
    assert_eq!(stats(&g, 0)[6], (1 + 2, 1 + 1));
    g.apply(0, Action::Sell(6)).unwrap();
    give(&mut g, 0, SKELETON);
    play_last(&mut g, 0);
    assert_eq!(stats(&g, 0)[0], (4, 4), "the Mission is complete");
}

#[test]
fn saronite_colossus_feeds_on_excess_summons() {
    let mut g = game(20);
    set_board(
        &mut g,
        0,
        &["PREVIEW_046", SKELETON, SKELETON, SKELETON, SKELETON, SKELETON, SKELETON],
    );
    g.with_recruit(0, |c| {
        c.summon_card(0, 7, cid(SKELETON), 2);
    });
    assert_eq!(stats(&g, 0)[0], (4 + 20, 6 + 20));
}

#[test]
fn ambitious_cannoneer_mission_raises_maximum_gold_once() {
    let mut g = game(21);
    set_board(&mut g, 0, &["PREVIEW_001"]);
    let base = g.players[0].max_gold_bonus;
    eot(&mut g);
    assert_eq!(g.players[0].max_gold_bonus, base, "1 Attack: not yet");
    let e = g.players[0].board[0].eid;
    g.with_recruit(0, |c| c.buff(e, 6, 0));
    eot(&mut g);
    assert_eq!(g.players[0].max_gold_bonus, base + 1);
    eot(&mut g);
    assert_eq!(g.players[0].max_gold_bonus, base + 1);
}

#[test]
fn imp_erial_and_loti_missions_progress_in_combat() {
    let mut g = game_with(Races::DEMON);
    set_board(&mut g, 0, &["PREVIEW_031", "PREVIEW_034"]);
    set_board(&mut g, 1, &[SKELETON]);
    g.players[0].board[0].set_stats(4, 100);
    g.players[1].board[0].set_stats(1, 500);
    {
        let mut c = combat_ctx(&mut g);
        let (imp, loti, sk) = (c.boards[0][0].eid, c.boards[0][1].eid, c.boards[1][0].eid);
        for _ in 0..5 {
            taverngym::combat::do_attack(&mut c, 1, sk, imp);
        }
        // Loti (10 Attack) deals 60 damage in 6 attacks.
        for _ in 0..6 {
            taverngym::combat::do_attack(&mut c, 0, loti, sk);
        }
    }
    let hand: Vec<&Minion> = g.players[0]
        .hand
        .iter()
        .filter_map(|h| h.item.as_minion())
        .collect();
    assert_eq!(hand.len(), 2);
    assert!(hand[0].golden && hand[0].is(Races::DEMON), "a random Golden Demon");
    assert_eq!(hand[1].tier, 7, "a random Tier 7 minion");
    assert!(g.players[0].board[0].counter >= 5 && g.players[0].board[1].counter >= 60);
}

#[test]
fn cunning_chameleon_copies_a_deathrattle_until_next_turn() {
    let mut g = game(23);
    set_board(&mut g, 0, &["PREVIEW_009"]);
    g.players[0].gold = 10;
    g.players[0].tier = 4;
    g.apply(0, Action::Activate(0)).unwrap();
    let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
        panic!("expected a Discover")
    };
    assert!(!options.is_empty());
    for o in options {
        assert!(db().get(o.card()).mech.has(taverngym::types::Mech::DEATHRATTLE));
    }
    g.apply(0, Action::Choose(0)).unwrap();
    assert!(g.players[0].hand.is_empty(), "the pick is not kept");
    let m = &g.players[0].board[0];
    assert_eq!((m.gained_dr.len(), m.temp_dr), (1, 1));
}

#[test]
fn squirky_makes_one_spell_card_give_more() {
    let mut g = game(24);
    set_board(&mut g, 0, &["PREVIEW_052", SKELETON]);
    give(&mut g, 0, "PREVIEW_071");
    g.apply(0, Action::Activate(0)).unwrap();
    g.apply(0, Action::Choose(0)).unwrap();
    cast_on(&mut g, 0, 1);
    assert_eq!(stats(&g, 0)[1], (1 + 3 + 3, 1 + 3 + 3));
    // Another copy of the spell is not improved.
    give(&mut g, 0, "PREVIEW_071");
    cast_on(&mut g, 0, 1);
    assert_eq!(stats(&g, 0)[1], (7 + 3, 7 + 3));
}

// ------------------------------------------------------------------ Growing Ooze

const OOZE: &str = "PREVIEW_078";

fn discard_first(g: &mut Game, id: &str) {
    let hid = g.players[0]
        .hand
        .iter()
        .find(|h| h.item.card() == cid(id))
        .map(|h| h.hid)
        .unwrap();
    g.with_recruit(0, |c| {
        taverngym::recruit::discard_card(c, 0, hid).unwrap();
    });
}

#[test]
fn growing_ooze_buffs_minions_and_deity_when_discarded_and_improves() {
    let mut g = game(31);
    let d = db().get(cid(OOZE));
    assert_eq!((d.tier, d.atk, d.hp), (1, 2, 1));
    assert!(d.races == Races::ABERRATION && !d.pools.minion);
    set_board(&mut g, 0, &[SKELETON, SKELETON]);
    let deity = |g: &Game| {
        let d = g.players[0].deity.as_ref().unwrap();
        (d.atk, d.hp)
    };
    let d0 = deity(&g);
    give(&mut g, 0, OOZE);
    give(&mut g, 0, OOZE);
    discard_first(&mut g, OOZE);
    assert_eq!(stats(&g, 0), vec![(3, 2), (3, 2)]);
    assert_eq!(deity(&g), (d0.0 + 2, d0.1 + 1));
    // The second one is improved: +4/+2.
    discard_first(&mut g, OOZE);
    assert_eq!(stats(&g, 0), vec![(7, 4), (7, 4)]);
    assert_eq!(deity(&g), (d0.0 + 6, d0.1 + 3));
    assert_eq!(g.players[0].stats.oozes_discarded, 2);
    // Played from hand it is a plain 2/1.
    give(&mut g, 0, OOZE);
    play_last(&mut g, 0);
    assert_eq!(stats(&g, 0)[2], (2, 1));
}

#[test]
fn growing_ooze_cannot_be_tripled() {
    let mut g = game(32);
    g.cfg.triple_copies = 3;
    for _ in 0..4 {
        give(&mut g, 0, OOZE);
    }
    g.with_recruit(0, |c| c.check_triples(0));
    assert_eq!(in_hand(&g, OOZE), 4);
    assert!(g.players[0].hand.iter().all(|h| !h.item.as_minion().unwrap().golden));
}

#[test]
fn ominous_ooze_sickly_ooze_and_rot_give_growing_oozes() {
    let mut g = game(33);
    // Ominous Ooze: Battlecry and Deathrattle.
    give(&mut g, 0, "PREVIEW_038");
    play_last(&mut g, 0);
    assert_eq!(in_hand(&g, OOZE), 1);
    set_board(&mut g, 1, &[SKELETON]);
    {
        let mut c = combat_ctx(&mut g);
        let e = c.boards[0][0].eid;
        c.destroy(e);
        c.resolve_deaths();
    }
    assert_eq!(in_hand(&g, OOZE), 2);
    // Sickly Ooze: Rally (golden: 2).
    g.players[0].hand.clear();
    set_board(&mut g, 0, &["PREVIEW_051", "PREVIEW_051_G"]);
    {
        let mut c = combat_ctx(&mut g);
        let (a, b, t) = (c.boards[0][0].eid, c.boards[0][1].eid, c.boards[1][0].eid);
        c.trigger_rally(0, a, t);
        c.trigger_rally(0, b, t);
    }
    assert_eq!(in_hand(&g, OOZE), 3);
    // Timewarped Rot: after a spell is cast on it (twice per turn).
    g.players[0].hand.clear();
    set_board(&mut g, 0, &["PREVIEW_129"]);
    for _ in 0..3 {
        give(&mut g, 0, "BG28_897");
        cast_on(&mut g, 0, 0);
    }
    assert_eq!(in_hand(&g, OOZE), 2);
}
