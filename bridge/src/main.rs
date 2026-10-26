//! Card Z2 bridge: card P combat requests (requests.jsonl) -> TavernGym combats.
//!
//! Read-only wrapper around taverngym (path dependency, no file of it is changed).
//! Setup goes through `taverngym::debug::DebugCmd`; the trial loop mirrors
//! `DebugCmd::CombatPreview` (fresh clone per trial, own seed per trial) but keeps the
//! raw `CombatOutcome::damage` so the capped signed damage can be histogrammed.
//!
//! usage: tg-bridge <requests.jsonl> <out_dir> [n=2000] [threads=8] [limit=0] [only_id]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use serde_json::{Value, json};
use taverngym::cards::{CardKind, db};
use taverngym::debug::{DebugCmd, run_debug};
use taverngym::rng::Rng;
use taverngym::script::implemented;
use taverngym::{Game, RulesConfig};

const ME: usize = 0;
const OPP: usize = 1;

fn crc32(s: &str) -> u32 {
    let mut c: u32 = 0xFFFF_FFFF;
    for &b in s.as_bytes() {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn tribe_name(zh: &str) -> Option<&'static str> {
    Some(match zh {
        "野兽" => "BEAST",
        "恶魔" => "DEMON",
        "龙" => "DRAGON",
        "元素" => "ELEMENTAL",
        "机械" => "MECHANICAL",
        "鱼人" => "MURLOC",
        "海盗" => "PIRATE",
        "野猪人" => "QUILBOAR",
        "亡灵" => "UNDEAD",
        "畸变怪" => "ABERRATION",
        "纳迦" => "NAGA",
        _ => return None,
    })
}

/// Keywords card P converts (same 7); anything else in the log string is dropped.
const KW_OK: [&str; 7] = [
    "TAUNT",
    "DIVINE_SHIELD",
    "REBORN",
    "POISONOUS",
    "WINDFURY",
    "VENOMOUS",
    "STEALTH",
];

struct Gap {
    id: String,
    reason: &'static str,
}

#[derive(Default)]
struct Setup {
    missing: Vec<String>,
    gaps: Vec<Gap>,
}

fn strip_skin(id: &str) -> &str {
    match id.find("_SKIN_") {
        Some(i) => &id[..i],
        None => id,
    }
}

/// Resolve a log card id; record a gap (the combat is then skipped) when it is not usable.
fn resolve(st: &mut Setup, id: &str, want: &[CardKind]) -> Option<String> {
    let base = strip_skin(id);
    let d = db();
    let Some(c) = d.find(base) else {
        st.gaps.push(Gap {
            id: id.to_string(),
            reason: "not_in_36.6.3",
        });
        return None;
    };
    let def = d.get(c);
    if !want.is_empty() && !want.contains(&def.kind) {
        st.gaps.push(Gap {
            id: id.to_string(),
            reason: "wrong_kind",
        });
        return None;
    }
    if !implemented(c) {
        st.gaps.push(Gap {
            id: id.to_string(),
            reason: "present_not_implemented",
        });
        return None;
    }
    if def.kind == CardKind::Hero {
        // Hero Power must be scripted too, else the hero is not one of the 116.
        if let Some(hp) = def.hero_power
            && !implemented(hp)
        {
            st.gaps.push(Gap {
                id: id.to_string(),
                reason: "hero_power_not_implemented",
            });
            return None;
        }
    }
    Some(base.to_string())
}

fn dbg(g: &mut Game, st: &mut Setup, what: &str, cmd: DebugCmd) -> bool {
    let r = run_debug(g, cmd);
    if std::env::var("Z2_TRACE").is_ok() {
        let ids = |p: usize| g.players[p].board.iter().map(|m| db().get(m.card).id.clone()).collect::<Vec<_>>();
        println!("TRACE {what} ok={} me={:?} opp={:?}", r.is_ok(), ids(ME), ids(OPP));
    }
    match r {
        Ok(_) => true,
        Err(e) => {
            st.missing.push(format!("debug_err:{what}:{e}"));
            false
        }
    }
}

/// "BG25_010_G 75/2 REBORN+TAUNT" -> (id, atk, hp, kws)
fn parse_board_entry(s: &str) -> Option<(String, i32, i32, Vec<String>)> {
    let mut it = s.split_whitespace();
    let id = it.next()?.to_string();
    let ah = it.next()?;
    let (a, h) = ah.split_once('/')?;
    let kws = it
        .next()
        .map(|k| k.split('+').map(|x| x.to_string()).collect())
        .unwrap_or_default();
    Some((id, a.parse().ok()?, h.parse().ok()?, kws))
}

fn str_list(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

fn nonzero_buffs(v: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(o) = v.as_object() {
        for (k, b) in o {
            let nz = match b {
                Value::Null => false,
                Value::Object(m) => m.values().any(|x| x.as_f64().is_some_and(|f| f != 0.0)),
                Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
                _ => true,
            };
            if nz {
                out.push(k.clone());
            }
        }
    }
    out
}

fn put_board(g: &mut Game, st: &mut Setup, p: usize, tag: &str, entries: &[String], raw: &Value) {
    let gifts: Vec<Option<String>> = raw
        .as_array()
        .map(|a| {
            a.iter()
                .map(|m| m.get("gift").and_then(|x| x.as_str()).map(String::from))
                .collect()
        })
        .unwrap_or_default();
    if gifts.len() != entries.len() {
        st.missing.push(format!("{tag}:gift_alignment"));
    }
    for (i, e) in entries.iter().enumerate() {
        let Some((id, atk, hp, kws)) = parse_board_entry(e) else {
            st.missing.push(format!("{tag}:unparsed_board_entry:{e}"));
            continue;
        };
        let Some(cid) = resolve(st, &id, &[CardKind::Minion]) else {
            continue;
        };
        let pos = g.players[p].board.len();
        if !dbg(g, st, "add_minion", DebugCmd::AddMinion {
            p,
            zone: "board".into(),
            card: cid,
            pos: None,
            golden: false,
            atk: None,
            hp: None,
        }) {
            continue;
        }
        if gifts.len() == entries.len()
            && let Some(gift) = &gifts[i]
        {
            if db().find(gift).is_some() {
                dbg(g, st, "attach_gift", DebugCmd::EditMinion {
                    p,
                    zone: "board".into(),
                    index: pos,
                    atk: None,
                    hp: None,
                    keywords: None,
                    golden: None,
                    attach: Some(gift.clone()),
                });
            } else {
                st.missing.push(format!("{tag}:gift_not_in_db:{gift}"));
            }
        }
        for k in &kws {
            if !KW_OK.contains(&k.as_str()) {
                st.missing.push(format!("{tag}:kw_dropped:{k}"));
            }
        }
        let kw: Vec<String> = kws.into_iter().filter(|k| KW_OK.contains(&k.as_str())).collect();
        dbg(g, st, "edit_minion", DebugCmd::EditMinion {
            p,
            zone: "board".into(),
            index: pos,
            atk: Some(atk),
            hp: Some(hp),
            keywords: Some(kw),
            golden: None,
            attach: None,
        });
    }
}

/// Hand from the engine-side state (ids "s14_X"); stats of minions as stored there.
fn put_hand_state(g: &mut Game, st: &mut Setup, p: usize, tag: &str, hand: &Value) {
    for h in hand.as_array().into_iter().flatten() {
        let Some(raw) = h.get("id").and_then(|x| x.as_str()) else {
            continue;
        };
        let id = raw.strip_prefix("s14_").unwrap_or(raw);
        put_hand_card(g, st, p, tag, id, h);
    }
}

fn put_hand_card(g: &mut Game, st: &mut Setup, p: usize, tag: &str, id: &str, h: &Value) {
    let d = db();
    let base = strip_skin(id);
    let Some(c) = d.find(base) else {
        st.missing.push(format!("{tag}:hand_not_in_db:{id}"));
        return;
    };
    let def = d.get(c);
    if def.kind == CardKind::Minion {
        let atk = h.get("attack").and_then(|x| x.as_i64()).map(|x| x as i32);
        let hp = h.get("health").and_then(|x| x.as_i64()).map(|x| x as i32);
        dbg(g, st, "hand_minion", DebugCmd::AddMinion {
            p,
            zone: "hand".into(),
            card: base.into(),
            pos: None,
            golden: false,
            atk,
            hp,
        });
    } else if def.kind.is_spell() {
        dbg(g, st, "hand_spell", DebugCmd::AddSpell {
            p,
            zone: "hand".into(),
            card: base.into(),
            data: 0,
        });
    } else {
        st.missing.push(format!("{tag}:hand_kind:{id}"));
    }
}

struct Built {
    g: Game,
    ghost: bool,
    alive: usize,
    turn: u32,
    st: Setup,
}

fn build(req: &Value, seed: u64) -> Built {
    let mut st = Setup::default();
    let s = &req["state"];
    let o = &req["other"];
    let inv = &req["involved"];
    let mut cfg = RulesConfig::default();
    cfg.record_log = false;
    let tribes: Vec<String> = str_list(&s["season"]["tribes"]);
    let mut lobby = Vec::new();
    for t in &tribes {
        match tribe_name(t) {
            Some(n) => lobby.push(n.to_string()),
            None => st.missing.push(format!("tribe_unmapped:{t}")),
        }
    }
    if lobby.is_empty() {
        st.missing.push("lobby_types_unknown".into());
    } else {
        cfg.lobby_races = lobby.len();
        cfg.lobby_types = lobby;
    }
    let mut g = Game::new(seed, cfg);
    let turn = req["round"].as_u64().unwrap_or(1) as u32;
    dbg(&mut g, &mut st, "turn", DebugCmd::SetTurn { turn });

    // Heroes, powers.
    for (p, key) in [(ME, "my_hero"), (OPP, "opp_hero")] {
        let h = inv[key].as_str().unwrap_or("");
        if h.is_empty() {
            st.missing.push(format!("{key}:none"));
            continue;
        }
        if let Some(hid) = resolve(&mut st, h, &[CardKind::Hero]) {
            dbg(&mut g, &mut st, "hero", DebugCmd::SetHero { p, hero: hid });
        }
    }
    for (slot, hp) in str_list(&inv["my_powers"]).iter().enumerate() {
        if let Some(c) = db().find(hp) {
            if !implemented(c) {
                st.missing.push(format!("my_power_not_implemented:{hp}"));
            }
            dbg(&mut g, &mut st, "my_power", DebugCmd::SetHeroPower {
                p: ME,
                slot,
                card: hp.clone(),
            });
        } else {
            st.missing.push(format!("my_power_not_in_db:{hp}"));
        }
    }
    if let Some(hp) = inv["opp_hero_power"]["cardId"].as_str() {
        if let Some(c) = db().find(hp) {
            if !implemented(c) {
                st.missing.push(format!("opp_power_not_implemented:{hp}"));
            }
            dbg(&mut g, &mut st, "opp_power", DebugCmd::SetHeroPower {
                p: OPP,
                slot: 0,
                card: hp.to_string(),
            });
        } else {
            st.missing.push(format!("opp_power_not_in_db:{hp}"));
        }
        if !inv["opp_hero_power"]["uses"].is_null() {
            st.missing.push("opp_power_uses".into());
        }
    }

    // Tier / health / armor.
    let opp_seat = req["opponent"]["player_id"].as_u64();
    let opp_armor = s["opponents"]
        .as_array()
        .and_then(|a| {
            a.iter().find(|x| {
                x["seatIndex"].as_u64().is_some() && opp_seat.is_some()
                    && x["seatIndex"].as_u64().map(|v| v + 1) == opp_seat.map(|v| v)
            })
        })
        .and_then(|x| x["armor"].as_i64());
    for (p, side) in [(ME, s), (OPP, o)] {
        dbg(&mut g, &mut st, "player", DebugCmd::SetPlayer {
            p,
            health: side["health"].as_i64().map(|x| x as i32),
            armor: if p == OPP { opp_armor.map(|x| x as i32) } else { None },
            tier: side["tier"].as_u64().map(|x| x as u8),
            gold: None,
            max_gold_bonus: None,
            gold_next_turn: None,
            free_refreshes: None,
            upgrade_cost: None,
        });
    }

    // Trinkets before the warband: their attach effects must not touch the logged stats.
    for (p, key) in [(ME, "my_trinkets"), (OPP, "opp_trinkets")] {
        for t in str_list(&inv[key]) {
            if t.starts_with("BG30_Trinket_") {
                continue;
            }
            if let Some(tid) = resolve(&mut st, &t, &[CardKind::TrinketLesser, CardKind::TrinketGreater]) {
                dbg(&mut g, &mut st, "trinket", DebugCmd::GiveTrinket { p, card: tid });
            }
        }
    }
    for sc in str_list(&s["season"]["secrets"]) {
        dbg(&mut g, &mut st, "my_secret", DebugCmd::AddSecret { p: ME, card: sc });
    }
    for sc in str_list(&inv["opp_secrets"]["cardIds"]) {
        dbg(&mut g, &mut st, "secret", DebugCmd::AddSecret {
            p: OPP,
            card: sc,
        });
    }
    let n_secret = inv["opp_secrets"]["count"].as_u64().unwrap_or(0) as usize;
    if n_secret > str_list(&inv["opp_secrets"]["cardIds"]).len() {
        st.missing.push("opp_secret_hidden".into());
    }

    // Hand before the warband: adding a third copy to the hand would otherwise run the
    // engine's triple merge on the logged board.
    put_hand_state(&mut g, &mut st, ME, "my", &s["hand"]);
    put_hand_state(&mut g, &mut st, OPP, "opp", &o["hand"]);
    for (p, tag, key) in [(ME, "my", "my_board"), (OPP, "opp", "opp_board")] {
        let entries = str_list(&inv[key]);
        let raw = if p == ME { &s["board"] } else { &o["board"] };
        put_board(&mut g, &mut st, p, tag, &entries, raw);
        if g.players[p].board.len() != entries.len() {
            st.missing.push(format!("{tag}:board_size_after_setup"));
        }
    }
    let n_hand = inv["opp_hand"]["count"].as_u64().unwrap_or(0) as usize;
    if n_hand > str_list(&inv["opp_hand"]["cardIds"]).len() {
        st.missing.push("opp_hand_hidden".into());
    }

    for (key, tag) in [("my_buffs", "my"), ("opp_buffs", "opp")] {
        for b in nonzero_buffs(&inv[key]) {
            st.missing.push(format!("{tag}:buff_not_expressible:{b}"));
        }
    }
    if tribes.iter().any(|t| t == "畸变怪") {
        st.missing.push("deity_not_set".into());
    }

    let alive = 1 + s["opponents"]
        .as_array()
        .map(|a| a.iter().filter(|x| x["health"].as_i64().unwrap_or(1) > 0).count())
        .unwrap_or(7);
    let ghost = req["facts"]["ghost"].as_bool().unwrap_or(false);
    st.missing.sort();
    st.missing.dedup();
    Built {
        g,
        ghost,
        alive,
        turn,
        st,
    }
}

fn simulate(b: &Built, base: u32, n: u32) -> (u32, u32, u32, BTreeMap<i32, u32>, u32) {
    let (mut w, mut t, mut l, mut trunc) = (0u32, 0u32, 0u32, 0u32);
    let mut hist = BTreeMap::new();
    let cap = b.g.cfg.damage_cap(b.turn, b.alive);
    for k in 0..n {
        let mut c = b.g.clone();
        c.rng = Rng::new(base.wrapping_add(k) as u64);
        let (target, ghost) = if b.ghost {
            c.ghost_player = Some(OPP);
            (None, Some((c.players[OPP].board.clone(), c.players[OPP].tier)))
        } else {
            (Some(OPP), None)
        };
        let out = c.simulate_combat(ME, target, ghost);
        trunc += out.truncated as u32;
        let dmg = match cap {
            Some(cp) => out.damage.min(cp),
            None => out.damage,
        };
        let signed = match out.winner {
            0 => {
                w += 1;
                dmg
            }
            1 => {
                l += 1;
                -dmg
            }
            _ => {
                t += 1;
                0
            }
        };
        *hist.entry(signed).or_insert(0) += 1;
    }
    (w, t, l, hist, trunc)
}

fn info() {
    let cfg = RulesConfig::default();
    println!("CONFIG {}", serde_json::to_string(&cfg).unwrap());
    let d = db();
    let mut k: BTreeMap<String, [usize; 4]> = BTreeMap::new();
    for c in d.iter() {
        let key = format!("{:?}", c.kind);
        let e = k.entry(key).or_insert([0; 4]);
        e[0] += 1;
        if implemented(c.cid) {
            e[1] += 1;
        }
        let pooled = match c.kind {
            CardKind::Minion => c.pools.minion && c.normal.is_none(),
            CardKind::Hero => c.pools.hero,
            CardKind::TavernSpell => c.pools.spell,
            CardKind::TrinketLesser | CardKind::TrinketGreater => c.pools.trinket,
            _ => false,
        };
        if pooled {
            e[2] += 1;
            if implemented(c.cid) {
                e[3] += 1;
            }
        }
    }
    println!("FINGERPRINT {:016x} COUNT {}", d.fingerprint, d.len());
    for (kk, v) in k {
        println!("KIND {kk} total {} implemented {} pooled {} pooled_impl {}", v[0], v[1], v[2], v[3]);
    }
}

fn dump(b: &Built) {
    for p in [ME, OPP] {
        let pl = &b.g.players[p];
        let hero = pl.hero.map(|h| db().get(h).id.clone()).unwrap_or_default();
        let powers: Vec<String> = pl.powers.iter().map(|h| db().get(h.card).id.clone()).collect();
        let trinkets: Vec<String> = pl.trinkets.iter().map(|c| db().get(*c).id.clone()).collect();
        let secrets: Vec<String> = pl.secrets.iter().map(|c| db().get(*c).id.clone()).collect();
        println!("seat {p}: hero {hero} powers {powers:?} tier {} hp {} armor {} trinkets {trinkets:?} secrets {secrets:?} hand {}", pl.tier, pl.health, pl.armor, pl.hand.len());
        for m in &pl.board {
            println!("  {} {}/{} kw={:?} golden={} attached={:?}", db().get(m.card).id, m.atk, m.hp,
                taverngym::types::Kw::NAMES.iter().filter(|n| m.kw.has(taverngym::types::Kw::from_name(n))).collect::<Vec<_>>(),
                m.golden, m.attached.iter().map(|c| db().get(*c).id.clone()).collect::<Vec<_>>());
        }
    }
    println!("turn {} alive {} ghost {} cap {:?} missing {:?} gaps {:?}", b.turn, b.alive, b.ghost,
        b.g.cfg.damage_cap(b.turn, b.alive), b.st.missing, b.st.gaps.iter().map(|g| (g.id.clone(), g.reason)).collect::<Vec<_>>());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--info") {
        info();
        return;
    }
    let input = &args[1];
    let out_dir = &args[2];
    let n: u32 = args.get(3).and_then(|x| x.parse().ok()).unwrap_or(2000);
    let threads: usize = args.get(4).and_then(|x| x.parse().ok()).unwrap_or(8).clamp(1, 8);
    let limit: usize = args.get(5).and_then(|x| x.parse().ok()).unwrap_or(0);
    let only = args.get(6).cloned();
    fs::create_dir_all(out_dir).unwrap();
    let text = fs::read_to_string(input).unwrap();
    let mut reqs: Vec<Value> = text
        .lines()
        .map(|l| l.trim_start_matches('\u{feff}'))
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    if let Some(id) = &only {
        reqs.retain(|r| r["id"].as_str() == Some(id.as_str()));
    }
    if limit > 0 {
        reqs.truncate(limit);
    }
    let t0 = Instant::now();
    let next = AtomicUsize::new(0);
    let rows: Mutex<Vec<(String, Value, f64)>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= reqs.len() {
                    break;
                }
                let r = &reqs[i];
                let id = r["id"].as_str().unwrap_or("").to_string();
                let ts = Instant::now();
                let row = if !r["skip"].is_null() {
                    json!({"id": id, "skip": "cardP_skip", "cardP_skip": r["skip"]})
                } else {
                    let base = crc32(&id);
                    let b = build(r, base as u64);
                    if only.is_some() {
                        dump(&b);
                    }
                    if !b.st.gaps.is_empty() {
                        let gaps: Vec<Value> = b
                            .st
                            .gaps
                            .iter()
                            .map(|g| json!({"id": g.id, "reason": g.reason}))
                            .collect();
                        json!({"id": id, "skip": "card_unmapped", "gaps": gaps})
                    } else {
                        let (w, t, l, hist, trunc) = simulate(&b, base, n);
                        let h: BTreeMap<String, u32> =
                            hist.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
                        json!({
                            "id": id, "skip": null, "n": n, "win": w, "tie": t, "loss": l,
                            "truncated": trunc, "damage_hist": h,
                            "cardP_complete": r["complete"], "bridge_missing": b.st.missing,
                            "bridge_complete": r["complete"].as_bool() == Some(true) && b.st.missing.is_empty(),
                            "alive": b.alive, "ghost": b.ghost,
                        })
                    }
                };
                rows.lock().unwrap().push((id, row, ts.elapsed().as_secs_f64()));
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let mut f = fs::File::create(format!("{out_dir}/results.jsonl")).unwrap();
    let mut times = Vec::new();
    for (_, row, dt) in &rows {
        writeln!(f, "{}", serde_json::to_string(row).unwrap()).unwrap();
        times.push(*dt);
    }
    let mut ts = times.clone();
    ts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let q = |p: f64| if ts.is_empty() { 0.0 } else { ts[((ts.len() - 1) as f64 * p) as usize] };
    let timing = json!({
        "combats": rows.len(), "n": n, "threads": threads,
        "wall_s": t0.elapsed().as_secs_f64(), "p50_s": q(0.5), "p95_s": q(0.95), "max_s": q(1.0),
        "card_table_fingerprint": format!("{:016x}", db().fingerprint),
    });
    fs::write(format!("{out_dir}/timing.json"), serde_json::to_string_pretty(&timing).unwrap()).unwrap();
    println!("{}", timing);
}
