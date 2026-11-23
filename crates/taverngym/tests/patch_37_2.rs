//! Patch 37.2 rules (official early look of 2026-11-23): the Resilient keyword, the Bonus
//! Keyword pool (Resilient in, Stealth out), the Deity summon rule and the timing of "once you
//! have space" effects.

mod common;
use common::*;
use taverngym::engine::SpaceReq;

const SKELETON: &str = "BG_ICC_026t";
const TENTACLE: &str = "BGFYM_002t"; // an Aberration token

#[test]
fn resilient_halves_the_damage_of_an_attack_rounded_up() {
    let mut g = game(1);
    set_board(&mut g, 0, &[SKELETON]);
    set_board(&mut g, 1, &[SKELETON]);
    g.players[0].board[0].set_stats(7, 50);
    g.players[1].board[0].set_stats(5, 50);
    g.players[1].board[0].give(Kw::RESILIENT);
    let mut c = combat_ctx(&mut g);
    let (a, d) = (c.boards[0][0].eid, c.boards[1][0].eid);
    taverngym::combat::do_attack(&mut c, 0, a, d);
    assert_eq!(c.boards[1][0].hp, 50 - 4, "7 damage halved, rounded up");
    assert_eq!(c.boards[0][0].hp, 50 - 5, "the attacker takes the full counter-damage");
    // Resilient only helps when attacked: attacking, it takes full damage.
    taverngym::combat::do_attack(&mut c, 1, d, a);
    assert_eq!(c.boards[1][0].hp, 46 - 7);
    assert_eq!(c.boards[0][0].hp, 45 - 5);
}

#[test]
fn resilient_replaces_stealth_in_the_bonus_keyword_pool() {
    assert!(Kw::BONUS.contains(&Kw::RESILIENT));
    assert!(!Kw::BONUS.contains(&Kw::STEALTH));
    assert_eq!(Kw::from_name("RESILIENT"), Kw::RESILIENT);
    // The observation layout of the baseline is unchanged: 12 keyword bits.
    assert_eq!(Kw::OBS_COUNT, 12);
    assert!(Kw::RESILIENT.0 >= 1 << Kw::OBS_COUNT);
}

#[test]
fn the_deity_needs_four_dead_aberrations_and_comes_where_the_last_one_died() {
    let mut g = game(3);
    set_board(
        &mut g,
        0,
        &[SKELETON, TENTACLE, TENTACLE, TENTACLE, TENTACLE, SKELETON],
    );
    set_board(&mut g, 1, &[SKELETON]);
    let mut c = combat_ctx(&mut g);
    for n in 1..=4 {
        let e = c.boards[0][1].eid;
        c.destroy(e);
        c.resolve_deaths();
        if n < 4 {
            assert_eq!(c.cs[0].deity_eid, 0, "{n} Aberrations died: no Deity yet");
        }
    }
    assert_eq!(c.boards[0].len(), 3);
    assert_eq!(
        c.cs[0].deity_eid, c.boards[0][1].eid,
        "the Deity stands where the last Aberration died, between the two Skeletons"
    );
}

#[test]
fn once_you_have_space_effects_wait_for_start_of_combat_to_finish() {
    let mut g = game(4);
    set_board(&mut g, 0, &[SKELETON]);
    set_board(&mut g, 1, &[SKELETON]);
    let mut c = combat_ctx(&mut g);
    c.soc_hold = true;
    let m = c.new_minion(0, cid(SKELETON));
    c.when_space(0, SpaceReq::Minion(m));
    assert_eq!(c.boards[0].len(), 1, "held while Start of Combat effects resolve");
    c.soc_hold = false;
    c.flush_waiting();
    assert_eq!(c.boards[0].len(), 2);
}
