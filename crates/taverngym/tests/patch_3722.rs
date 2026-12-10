//! Patch 37.2.2 (Battlegrounds balance update, user 12-10): card numbers, the changed effects,
//! the Timewarp pool rules and costs, hero Armor, returning cards, and the bug fixes the engine
//! is checked against.
mod common;
use common::*;
use taverngym::script::{Me, script};

fn eid(g: &Game, p: PlayerId, i: usize) -> u32 {
    g.players[p].board[i].eid
}

fn me_of(g: &Game, p: PlayerId, i: usize) -> Me {
    let m = &g.players[p].board[i];
    Me {
        side: 0,
        eid: m.eid,
        card: m.card,
        golden: m.golden,
        opt: 0,
        pos: i,
        data: 0,
    }
}

fn answer_target(g: &mut Game, p: PlayerId, target: u32) {
    let Some(Pending::Target { options, .. }) = g.players[p].pending.last() else {
        panic!("expected a target choice, got {:?}", g.players[p].pending)
    };
    let i = options.iter().position(|e| *e == target).expect("legal target");
    g.apply(p, Action::Choose(i)).unwrap();
}

fn deity(g: &Game, p: PlayerId) -> (i32, i32) {
    let d = g.players[p].deity.as_ref().expect("a Deity");
    (d.atk, d.hp)
}

fn hand_cards(g: &Game, p: PlayerId) -> Vec<CardId> {
    g.players[p].hand.iter().map(|h| h.item.card()).collect()
}

// ------------------------------------------------------------------ card data

/// (id, tier, attack, health, cost) after 37.2.2; cost = Chronum for Timewarp cards, Gold for
/// Tavern spells, -1 = not checked.
const DATA: &[(&str, u8, i32, i32, i32)] = &[
    ("PREVIEW_037", 2, 3, 3, -1),
    ("PREVIEW_055", 5, 6, 8, -1),
    ("PREVIEW_015", 5, 8, 6, -1),
    ("PREVIEW_051", 4, 4, 6, -1),
    ("BG36_116", 2, 2, 1, -1),
    ("BG36_116_G", 2, 4, 2, -1),
    ("BG36_109", 6, 10, 10, -1),
    ("PREVIEW_044", 5, 3, 9, -1),
    ("PREVIEW_017", 6, 12, 8, -1),
    ("BGS_018", 6, 6, 6, -1),
    ("TB_BaconUps_085", 6, 12, 12, -1),
    ("BG35_602", 5, 3, 9, -1),
    ("BGS_078", 4, 4, 3, -1),
    ("TB_BaconUps_135", 4, 8, 6, -1),
    ("BG26_805", 2, 1, 3, -1),
    ("PREVIEW_029", 2, 2, 4, -1),
    ("PREVIEW_031", 3, 3, 5, -1),
    ("BG32_873", 4, 8, 8, -1),
    ("BG35_152", 5, 5, 5, -1),
    ("BG36_762", 5, 4, 8, -1),
    ("PREVIEW_032", 6, 9, 3, -1),
    ("PREVIEW_065", 5, 4, 9, -1),
    ("BG34_856", 3, 3, 1, -1),
    ("PREVIEW_043", 4, 2, 6, -1),
    ("BG32_172", 3, 2, 2, -1),
    ("PREVIEW_027", 4, 5, 6, -1),
    ("BG32_336", 3, 3, 3, -1),
    ("BG33_823", 6, 6, 10, -1),
    ("BG32_235", 3, 3, 5, -1),
    ("PREVIEW_056", 3, 5, 6, -1),
    ("PREVIEW_064", 5, 6, 7, -1),
    ("BG35_431", 6, 4, 8, -1),
    ("PREVIEW_011", 4, 5, 5, -1),
    ("BG35_432", 2, 4, 3, -1),
    ("BG20_101", 2, 2, 5, -1),
    ("BG34_690", 4, 6, 3, -1),
    ("BG34_320", 7, 8, 8, -1),
    ("EBG_Spell_017", 6, 0, 0, 5),
    // Timewarp
    ("PREVIEW_129", 3, 3, 4, -1),
    ("PREVIEW_132", 3, 5, 7, 2),
    ("BG34_Giant_300", 3, 6, 7, -1),
    ("PREVIEW_114", 3, 3, 3, -1),
    ("BG34_Giant_202", 3, 5, 4, -1),
    ("PREVIEW_111", 3, 4, 8, -1),
    ("PREVIEW_126", 3, 6, 8, -1),
    ("BG34_Giant_207", 3, 9, 5, -1),
    ("BG34_Giant_306", 3, 6, 3, -1),
    ("BG34_Giant_069", 3, 2, 10, -1),
    ("BG34_Giant_581", 3, 3, 4, -1),
    ("BG34_Giant_605", 3, 3, 8, -1),
    ("PREVIEW_119", 3, 6, 6, -1),
    ("BG34_Giant_074t", 3, 8, 4, -1),
    ("BG34_Giant_017", 3, 5, 5, -1),
    ("BG34_Giant_602", 3, 5, 7, -1),
    ("BG34_PreMadeChamp_078", 5, 8, 14, -1),
    ("PREVIEW_235", 5, 8, 8, -1),
    ("PREVIEW_208", 5, 8, 6, -1),
    ("PREVIEW_219", 5, 7, 8, -1),
    ("PREVIEW_205", 5, 3, 12, 1),
    ("PREVIEW_231", 5, 10, 7, -1),
    ("BG34_PreMadeChamp_083", 5, 10, 8, -1),
    ("PREVIEW_223", 5, 10, 12, -1),
    ("BG34_Giant_313", 5, 11, 11, -1),
    ("BG34_Giant_120", 5, 6, 6, -1),
    ("BG34_Giant_609", 5, 6, 14, -1),
    ("BG34_Giant_327", 5, 8, 4, -1),
    ("BG34_PreMadeChamp_013", 5, 13, 8, -1),
    ("BG34_PreMadeChamp_065", 5, 13, 6, -1),
    ("BG34_PreMadeChamp_004", 5, 8, 11, -1),
    ("BG34_PreMadeChamp_049", 5, 5, 14, -1),
    ("BG34_Giant_032", 5, 9, 9, -1),
    ("BG34_PreMadeChamp_011", 5, 5, 13, -1),
    ("PREVIEW_210", 5, 6, 13, -1),
    // Timewarp costs
    ("PREVIEW_131", 3, -1, -1, 2),
    ("PREVIEW_135", 3, -1, -1, 2),
    ("PREVIEW_121", 3, -1, -1, 2),
    ("PREVIEW_123", 3, -1, -1, 1),
    ("BG34_Giant_305", 3, -1, -1, 1),
    ("BG34_Giant_064", 3, -1, -1, 1),
    ("PREVIEW_128", 3, -1, -1, 1),
    ("PREVIEW_136", 3, -1, -1, 1),
    ("BG34_Giant_362", 5, -1, -1, 2),
    ("PREVIEW_239", 5, -1, -1, 2),
    ("BG34_Giant_331", 5, -1, -1, 2),
    ("BG34_PreMadeChamp_032", 5, -1, -1, 1),
    ("PREVIEW_201", 5, -1, -1, 1),
    ("PREVIEW_226", 5, -1, -1, 1),
    ("PREVIEW_215", 5, -1, -1, 1),
];

#[test]
fn card_numbers_match_the_patch() {
    for &(id, tier, atk, hp, cost) in DATA {
        let d = db().get(cid(id));
        assert_eq!(d.tier, tier, "{id} tier");
        if atk >= 0 {
            assert_eq!((d.atk, d.hp), (atk, hp), "{id} stats");
        }
        if cost >= 0 {
            assert_eq!(d.cost, cost, "{id} cost");
            if let Some(gd) = d.golden {
                assert_eq!(db().get(gd).cost, cost, "{id} golden cost");
            }
        }
    }
}

#[test]
fn hero_armor_matches_the_patch() {
    for (id, armor) in [
        ("BG36_HERO_000", 10),
        ("BG27_HERO_801", 15),
        ("BG23_HERO_306", 8),
        ("BG34_HERO_004", 7),
        ("PREVIEW_301", 15),
        ("TB_BaconShop_HERO_02", 16),
        ("TB_BaconShop_HERO_16", 13),
        ("TB_BaconShop_HERO_29", 10),
        ("TB_BaconShop_HERO_41", 10),
        ("TB_BaconShop_HERO_39", 18),
        ("BG31_HERO_802", 20),
        ("BG31_HERO_801", 20),
        ("TB_BaconShop_HERO_56", 10),
        ("TB_BaconShop_HERO_25", 20),
        ("BG31_HERO_811", 18),
        ("BG20_HERO_100", 20),
        ("TB_BaconShop_HERO_01", 18),
        ("BG20_HERO_282", 15),
        ("TB_BaconShop_HERO_59", 16),
        ("BG22_HERO_305", 15),
        ("TB_BaconShop_HERO_95", 18),
        ("BG32_HERO_001", 17),
    ] {
        assert_eq!(db().get(cid(id)).armor, armor, "{id}");
    }
}

#[test]
fn returning_cards_are_in_their_pools() {
    for id in ["BG35_881", "BG36_181"] {
        assert!(db().get(cid(id)).pools.minion, "{id} in the minion pool");
    }
    assert!(db().get(cid("BG35_911")).pools.spell, "Arcane Absorption in the spell pool");
}

#[test]
fn sea_glass_lost_divine_shield_and_sanctifier_gained_it() {
    let mut g = game(1);
    assert!(!minion(&mut g, 0, "BG34_Giant_110").has(Kw::DIVINE_SHIELD));
    assert!(!minion(&mut g, 0, "BG34_Giant_110_G").has(Kw::DIVINE_SHIELD));
    assert!(minion(&mut g, 0, "PREVIEW_053").has(Kw::DIVINE_SHIELD));
}

// ------------------------------------------------------------------ changed effects

#[test]
fn sindorei_removes_only_taunt_reborn_and_resilient() {
    let mut g = game(2);
    set_board(&mut g, 0, &["BG25_016"]);
    set_board(&mut g, 1, &["PREVIEW_029"]);
    let mut c = combat_ctx(&mut g);
    let t = c.boards[1][0].eid;
    for k in Kw::BONUS {
        c.give_kw(t, k);
    }
    // (Its Rally can't be triggered by effects: run its own script.)
    let shot = c.boards[0][0].eid;
    let me = Me {
        side: 0,
        eid: shot,
        card: cid("BG25_016"),
        golden: false,
        opt: 0,
        pos: 0,
        data: 0,
    };
    let rally = script(cid("BG25_016")).unwrap().rally.unwrap();
    rally(&mut c, me, t);
    let m = c.boards[1].iter().find(|m| m.eid == t).unwrap();
    for k in [Kw::TAUNT, Kw::REBORN, Kw::RESILIENT] {
        assert!(!m.has(k), "{k:?} removed");
    }
    for k in [Kw::DIVINE_SHIELD, Kw::VENOMOUS, Kw::WINDFURY] {
        assert!(m.has(k), "{k:?} stays");
    }
}

#[test]
fn unholy_ritual_summons_one_skeleton() {
    let mut g = game(3);
    set_board(&mut g, 0, &["PREVIEW_029"]);
    let me = Me {
        side: 0,
        eid: 0,
        card: cid("PREVIEW_075"),
        golden: false,
        opt: 0,
        pos: 1,
        data: 0,
    };
    let dr = script(cid("PREVIEW_075")).unwrap().deathrattle.unwrap();
    g.with_recruit(0, |c| dr(c, me));
    assert_eq!(g.players[0].board.len(), 2, "one Skeleton");
}

#[test]
fn dauntless_adventurer_activates_on_another_friendly_minion() {
    let mut g = game(4);
    set_board(&mut g, 0, &["PREVIEW_011", "PREVIEW_029"]);
    g.players[0].gold = 10;
    let before = stats(&g, 0)[1];
    g.apply(0, Action::Activate(0)).unwrap();
    let t = eid(&g, 0, 1);
    answer_target(&mut g, 0, t);
    assert_eq!(g.players[0].gold, 9, "Activate (1)");
    let after = stats(&g, 0)[1];
    assert!(after.0 > before.0, "a non-Quilboar got the Blood Gems: {before:?} -> {after:?}");
    assert!(g.apply(0, Action::Activate(0)).is_err(), "once per turn");
}

#[test]
fn geopriestess_and_earthsong_skip_themselves() {
    let mut g = game(5);
    set_board(&mut g, 0, &["PREVIEW_064", "PREVIEW_029"]);
    let base = stats(&g, 0);
    let t = eid(&g, 0, 1);
    g.with_recruit(0, |c| c.give_kw(t, Kw::TAUNT));
    let s = stats(&g, 0);
    assert_eq!(s[0], base[0], "Geopriestess casts no gems on itself");
    assert!(s[1].0 > base[1].0);

    let mut g = game(6);
    set_board(&mut g, 0, &["BG35_431", "PREVIEW_029"]);
    let base = stats(&g, 0);
    let me = me_of(&g, 0, 0);
    let eot = script(cid("BG35_431")).unwrap().end_of_turn.unwrap();
    g.with_recruit(0, |c| eot(c, me));
    let s = stats(&g, 0);
    assert_eq!(s[0], base[0], "Earthsong plays no gems on itself");
    assert!(s[1].0 > base[1].0);
}

#[test]
fn humming_bird_gives_all_minions_attack_for_the_combat() {
    let mut g = game(7);
    set_board(&mut g, 0, &["BG26_805", "PREVIEW_029"]);
    set_board(&mut g, 1, &["PREVIEW_029"]);
    let me = me_of(&g, 0, 0);
    let soc = script(cid("BG26_805")).unwrap().start_of_combat.unwrap();
    let mut c = combat_ctx(&mut g);
    soc(&mut c, me);
    assert_eq!(c.boards[0][1].atk, 3, "a Demon gets +1 Attack");
    let e = c.summon_card(0, 2, cid("PREVIEW_029"), 1);
    let m = c.boards[0].iter().find(|m| m.eid == e[0]).unwrap();
    assert_eq!(m.atk, 3, "a later non-Beast summon too");
}

#[test]
fn reverber_drake_targets_any_friendly_minion() {
    let mut g = game(8);
    set_board(&mut g, 0, &["PREVIEW_029"]);
    let spec = script(cid("BG31_300")).unwrap().battlecry_target;
    let t = eid(&g, 0, 0);
    let targets = g.with_recruit(0, |c| c.legal_targets(0, spec, 0));
    assert!(targets.contains(&t), "a Demon is a legal target");
}

#[test]
fn cage_gnawer_avenge_3_casts_goldrinns_blessing() {
    let mut g = game(9);
    set_board(&mut g, 0, &["PREVIEW_205", "PREVIEW_029", "PREVIEW_029", "PREVIEW_029"]);
    set_board(&mut g, 1, &["PREVIEW_029"]);
    {
        let mut c = combat_ctx(&mut g);
        for i in 1..4 {
            let e = c.boards[0][i].eid;
            c.destroy(e);
        }
        c.resolve_deaths();
    }
    // Goldrinn's Blessing: your Beasts have +2/+2 this game (37.2.2: was +1/+1).
    assert_eq!(
        (g.players[0].stats.beast_atk, g.players[0].stats.beast_hp),
        (2, 2)
    );
}

#[test]
fn recyclebot_gives_two_satellites_and_golden_two_golden_ones() {
    for (id, golden) in [("PREVIEW_126", false), ("PREVIEW_126_G", true)] {
        let mut g = game(10);
        set_board(&mut g, 0, &[id]);
        let (a, h) = stats(&g, 0)[0];
        g.apply(0, Action::Sell(0)).unwrap();
        let sats: Vec<&Minion> = g.players[0]
            .hand
            .iter()
            .filter_map(|x| x.item.as_minion())
            .collect();
        assert_eq!(sats.len(), 2, "{id}");
        for m in sats {
            assert_eq!(m.golden, golden, "{id}");
            assert_eq!((m.atk, m.hp), (a, h), "{id}");
        }
    }
}

#[test]
fn soldier_feeds_the_deity_only_outside_combat() {
    let mut g = game(11);
    set_board(&mut g, 0, &["PREVIEW_132"]);
    set_board(&mut g, 1, &["PREVIEW_029"]);
    let t = eid(&g, 0, 0);
    let d0 = deity(&g, 0);
    g.with_recruit(0, |c| c.buff(t, 2, 2));
    let d1 = deity(&g, 0);
    assert_eq!((d1.0 - d0.0, d1.1 - d0.1), (2, 2), "outside combat");
    {
        let mut c = combat_ctx(&mut g);
        let e = c.boards[0][0].eid;
        c.buff(e, 3, 3);
    }
    assert_eq!(deity(&g, 0), d1, "not in combat");
}

#[test]
fn spawn_of_nzoth_gives_only_its_attack() {
    let mut g = game(12);
    set_board(&mut g, 0, &["PREVIEW_235"]);
    let d0 = deity(&g, 0);
    let e = eid(&g, 0, 0);
    g.with_recruit(0, |c| c.trigger_deathrattles(0, e));
    let d1 = deity(&g, 0);
    assert_eq!((d1.0 - d0.0, d1.1 - d0.1), (8, 0));
}

#[test]
fn activate_costs_changed() {
    for (id, cost) in [
        ("PREVIEW_110", 3),
        ("PREVIEW_120", 2),
        ("PREVIEW_118", 2),
        ("PREVIEW_011", 1),
    ] {
        let a = script(cid(id)).unwrap().activate.expect("an Activate");
        assert_eq!(a.0, cost, "{id}");
    }
    assert_eq!(script(cid("PREVIEW_044")).unwrap().avenge.unwrap().0, 3);
    assert_eq!(script(cid("BG34_Giant_605")).unwrap().avenge.unwrap().0, 3);
    assert_eq!(script(cid("PREVIEW_205")).unwrap().avenge.unwrap().0, 3);
}

#[test]
fn mission_goals_changed() {
    use taverngym::content::preview::mission_goal;
    assert_eq!(mission_goal(cid("PREVIEW_034")), Some(40));
    assert_eq!(mission_goal(cid("PREVIEW_027")), Some(15));
    assert_eq!(mission_goal(cid("PREVIEW_008")), Some(15));
    assert_eq!(mission_goal(cid("BG36_763")), Some(30));
}

#[test]
fn greymist_counts_damage_it_deals() {
    let mut g = game(13);
    set_board(&mut g, 0, &["PREVIEW_027"]);
    set_board(&mut g, 1, &["BG34_Giant_313"]);
    {
        let mut c = combat_ctx(&mut g);
        let (me, foe) = (c.boards[0][0].eid, c.boards[1][0].eid);
        c.damage(foe, me, 3);
        assert_eq!(c.boards[0][0].counter, 0, "damage taken no longer counts");
        c.damage(me, foe, 5);
        assert_eq!(c.boards[0][0].counter, 5, "damage dealt counts");
    }
}

// ------------------------------------------------------------------ Timewarp pool rules

fn timewarp_game(seed: u64) -> Game {
    let mut g = game(seed);
    g.cfg = RulesConfig {
        aberration_forced: true,
        triple_copies: 99,
        ..RulesConfig::patch_37_2()
    };
    g
}

fn offerable(g: &mut Game, major: bool) -> Vec<CardId> {
    g.with_recruit(0, |c| {
        taverngym::content::timewarp::eligible_cards(c, 0, major)
    })
}

#[test]
fn trainer_skipper_and_future_fighter_bans_by_hero_power() {
    let trainer = cid("PREVIEW_110");
    let skipper = cid("BG34_Giant_072");
    let fighter = cid("PREVIEW_215");
    // Quilboar and Murlocs on board: the type rules allow Clan Trainer / Skipper.
    let base = |seed: u64| {
        let mut g = timewarp_game(seed);
        g.lobby_races = Races::ALL;
        set_board(
            &mut g,
            0,
            &["BG35_432", "BG35_432", "BG35_432", "BG32_336", "BG32_336", "BG32_336"],
        );
        g
    };
    let mut g = base(20);
    let (minor, major) = (offerable(&mut g, false), offerable(&mut g, true));
    assert!(minor.contains(&trainer) && minor.contains(&skipper), "allowed by default");
    assert!(major.contains(&fighter), "allowed by default");
    // Reno's Hero Power (also as a second Hero Power): all three are banned.
    let mut g = base(21);
    g.players[0].set_hero_power(1, cid("TB_BaconShop_HP_046"));
    let (minor, major) = (offerable(&mut g, false), offerable(&mut g, true));
    assert!(!minor.contains(&trainer) && !minor.contains(&skipper));
    assert!(!major.contains(&fighter));
    // Mirok: Trainer and Skipper only.
    let mut g = base(22);
    g.players[0].set_hero_power(0, cid("BG34_HERO_004p"));
    let (minor, major) = (offerable(&mut g, false), offerable(&mut g, true));
    assert!(!minor.contains(&trainer) && !minor.contains(&skipper));
    assert!(major.contains(&fighter));
    // Kael'thas: Future Fighter only (Skipper was banned for his hero before already).
    let mut g = base(23);
    g.players[0].set_hero_power(0, cid("TB_BaconShop_HP_066"));
    let (minor, major) = (offerable(&mut g, false), offerable(&mut g, true));
    assert!(minor.contains(&trainer));
    assert!(!major.contains(&fighter));
}

#[test]
fn power_of_clocksworth_is_not_offered_with_double_time() {
    let mut g = timewarp_game(24);
    g.players[0].set_hero_power(0, cid("BG34_HERO_002p"));
    for _ in 0..200 {
        let offer = g.with_recruit(0, |c| taverngym::content::timewarp::offer(c, 0, false));
        assert!(offer.iter().all(|x| x.0.card() != cid("PREVIEW_102")));
    }
}

#[test]
fn reno_can_make_a_timewarped_minion_golden() {
    let mut g = game(25);
    set_board(&mut g, 0, &["PREVIEW_129"]);
    let spec = script(cid("TB_BaconShop_HP_046")).unwrap().hero_power_target;
    let t = eid(&g, 0, 0);
    let targets = g.with_recruit(0, |c| c.legal_targets(0, spec, 0));
    assert!(targets.contains(&t));
}

// ------------------------------------------------------------------ bug fixes (engine check)

#[test]
fn efficient_engineer_triggers_timewarped_murk_eye() {
    let mut g = game(26);
    set_board(&mut g, 0, &["BG31_301", "BG34_Giant_318", "PREVIEW_026"]);
    g.players[0].gold = 10;
    g.apply(0, Action::Activate(0)).unwrap();
    let t = eid(&g, 0, 1);
    answer_target(&mut g, 0, t);
    // Murk-Eye's end of turn triggered Great Wolf Cub's Battlecry: a Goldrinn's Blessing.
    assert!(hand_cards(&g, 0).contains(&cid("PREVIEW_069")));
}

#[test]
fn huhuran_triggers_both_deathrattle_and_rally() {
    let mut g = game(27);
    set_board(&mut g, 0, &["PREVIEW_218"]);
    g.players[0].gold = 10;
    // Timeless Mount: Deathrattle and Rally: get an Echoing Roar.
    give(&mut g, 0, "PREVIEW_058");
    play_last(&mut g, 0);
    let roars = hand_cards(&g, 0)
        .into_iter()
        .filter(|c| *c == cid("BG28_814"))
        .count();
    assert_eq!(roars, 2);
}

#[test]
fn amalgam_discover_triggers_hooktusk() {
    let mut g = game(28);
    // Aberrations are always in the test lobby: the Discover has options.
    set_board(&mut g, 0, &["PREVIEW_106", "BG36_344", "PREVIEW_010", "BG36_116"]);
    g.players[0].gold = 10;
    let before = stats(&g, 0)[2];
    g.apply(0, Action::Activate(0)).unwrap();
    let t = eid(&g, 0, 3);
    answer_target(&mut g, 0, t);
    g.apply(0, Action::Choose(0)).unwrap();
    let after = stats(&g, 0)[2];
    assert_eq!((after.0 - before.0, after.1 - before.1), (2, 2));
}

#[test]
fn ruthless_pursuer_bounties_keep_their_cost_when_frozen() {
    let mut g = game(29);
    set_board(&mut g, 0, &["PREVIEW_045"]);
    g.apply(0, Action::Sell(0)).unwrap();
    let cheap = |g: &Game| {
        (0..g.players[0].shop.len())
            .filter(|i| g.players[0].shop[*i].price == Some(1))
            .count()
    };
    assert_eq!(cheap(&g), 2);
    g.apply(0, Action::Freeze).unwrap();
    end_turn_all(&mut g);
    assert_eq!(cheap(&g), 2, "still (1) after the Freeze");
    for i in 0..g.players[0].shop.len() {
        if g.players[0].shop[i].price == Some(1) {
            assert_eq!(g.slot_price(0, i).map(|x| x.0), Some(1));
        }
    }
}
