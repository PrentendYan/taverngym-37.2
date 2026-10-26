# -*- coding: utf-8 -*-
"""Card BB regression gate: card P real combats -> TavernGym (bridge) -> Brier vs the real
results, written to <out>/summary.json. Exit code 0 = pass, 1 = fail.

usage: python gate.py [--requests R] [--per-combat P] [--out DIR] [--exe EXE] [--n 2000]
                      [--threads 8] [--max-brier-all 0.2437] [--min-both 1894] [--no-rerun]

Defaults: the card P h9 batch on devbox and this crate's release bridge. Pass = bridge ran,
both-runnable combats >= --min-both, Brier (all both-runnable) <= --max-brier-all, and a
second run gives byte-identical results (determinism).

Threshold (card BC): the integration merge baseline (integration b2e5436: Brier all 0.2387 on the
1894 h9 combats) + 0.005 = 0.2437. Re-baseline when the engine or bridge changes on purpose.
"""
import argparse
import hashlib
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
H9 = r"D:\user\data\combat-replay\254477-volunteer\20261026_r8ed7c7ee_h9"
GROUP_KEYS = ["all", "cardP_complete", "cardP_incomplete", "clean", "complete_with_gaps"]
# Card Z2 (TavernGym fb61201, DebugCmd bridge exe 332F3516) on the same h9 combats.
Z2_H9 = {"all": 0.2709, "cardP_complete": 0.1867, "clean": 0.1139, "clean_n": 164}
# Card BC: integration b2e5436 (rules-fix + arch-ab) on the same combats; the gate allows +0.005.
BASELINE = {"all": 0.2387, "cardP_complete": 0.1812, "clean": 0.1815, "clean_n": 600}
MAX_BRIER_ALL = round(BASELINE["all"] + 0.005, 4)


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()[:16]


def run_bridge(exe, req, out, n, threads):
    t = time.time()
    p = subprocess.run([exe, req, out, str(n), str(threads)], capture_output=True, text=True)
    if p.returncode != 0:
        sys.exit(f"bridge failed ({p.returncode}): {p.stderr[-2000:]}")
    return time.time() - t


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--requests", default=os.path.join(H9, "requests.jsonl"))
    ap.add_argument("--per-combat", default=os.path.join(H9, "per_combat.jsonl"))
    ap.add_argument("--out", default=os.path.join(HERE, "gate-out"))
    ap.add_argument("--exe", default=os.path.join(HERE, "target", "release", "tg-bridge.exe"))
    ap.add_argument("--n", type=int, default=2000)
    ap.add_argument("--threads", type=int, default=8)
    ap.add_argument("--max-brier-all", type=float, default=MAX_BRIER_ALL)
    ap.add_argument("--min-both", type=int, default=1894)
    ap.add_argument("--no-rerun", action="store_true")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    run1 = os.path.join(a.out, "run1")
    wall = run_bridge(a.exe, a.requests, run1, a.n, a.threads)
    res1 = os.path.join(run1, "results.jsonl")
    deterministic = None
    if not a.no_rerun:
        run2 = os.path.join(a.out, "run2")
        run_bridge(a.exe, a.requests, run2, a.n, a.threads)
        deterministic = sha(res1) == sha(os.path.join(run2, "results.jsonl"))
    metrics = os.path.join(a.out, "metrics.json")
    m = subprocess.run(
        [sys.executable, "-I", os.path.join(HERE, "metrics.py"), a.per_combat, res1, metrics],
        capture_output=True,
        text=True,
    )
    if m.returncode != 0:
        sys.exit(f"metrics failed: {m.stderr[-2000:]}")
    with open(metrics, encoding="utf-8") as f:
        mt = json.load(f)
    groups = {k: g for k, g in zip(GROUP_KEYS, mt["groups"])}
    inv = 0
    with open(res1, encoding="utf-8") as f:
        for line in f:
            r = json.loads(line)
            inv += bool(r.get("bridge_invariants"))
    with open(os.path.join(run1, "timing.json"), encoding="utf-8") as f:
        timing = json.load(f)
    checks = {
        "both_runnable": {"value": mt["both"], "min": a.min_both, "ok": mt["both"] >= a.min_both},
        "brier_all": {
            "value": groups["all"].get("brier_t"),
            "max": a.max_brier_all,
            "ok": groups["all"].get("brier_t", 9) <= a.max_brier_all,
        },
        "deterministic": {"value": deterministic, "ok": deterministic is not False},
    }
    summary = {
        "requests": a.requests,
        "requests_sha256_16": sha(a.requests),
        "per_combat_sha256_16": sha(a.per_combat),
        "exe": a.exe,
        "exe_sha256_16": sha(a.exe),
        "card_table_fingerprint": timing.get("card_table_fingerprint"),
        "n_trials": a.n,
        "threads": a.threads,
        "wall_s": round(wall, 2),
        "counts": {
            k: mt[k] for k in ("ours_runnable", "tg_runnable", "both", "only_ours", "only_tg", "tg_skip")
        },
        "groups": groups,
        "z2_h9_reference": Z2_H9,
        "gap_by_reason_combats": mt["gap_by_reason_combats"],
        "bridge_missing_counts": mt["bridge_missing_counts"],
        "combats_with_invariant_warnings": inv,
        "truncated_combats_tg": mt["truncated_combats_tg"],
        "checks": checks,
        "pass": all(c["ok"] for c in checks.values()),
    }
    with open(os.path.join(a.out, "summary.json"), "w", encoding="utf-8") as f:
        json.dump(summary, f, ensure_ascii=False, indent=1)
    print(json.dumps({k: summary[k] for k in ("counts", "checks", "pass")}, ensure_ascii=False))
    print("all", groups["all"], "\nclean", groups["clean"])
    sys.exit(0 if summary["pass"] else 1)


if __name__ == "__main__":
    main()
