"""Analyse paired decisions from the archived learn-1228 search and judge outputs.

Usage: python3 scripts/diag/peer_choices.py PICK_DIR AFTER_DIR JUDGE_SCALES_JSON
Scoring only. The archive includes held-out positions. No training or engine calls.
"""
from collections import defaultdict
import gzip
import json
from math import exp, sqrt
from pathlib import Path
import sys

ENGINES = ("stockfish-19", "gaia-4.5.2", "triumviratus-9.0", "incipit-0.7.0", "rd11")
JUDGES = ("plentychess-8.0.0", "obsidian-16.0")


def read(folder, prefix, engine, budget, col):
    result = {}
    for f in sorted(Path(folder).rglob(f"{prefix}.{engine}.{budget}.*.txt.gz")):
        with gzip.open(f, "rt") as src:
            for line in src:
                fields = line.rstrip("\n").split("\t")
                key, value = fields[0], fields[col]
                if value in ("None", "-", ""):
                    continue
                if result.setdefault(key, value) != value:
                    raise ValueError(f"conflicting records for {key} in {f}")
    if not result:
        raise ValueError(f"missing {engine} / {budget}")
    return result


def group(key):
    parts = key.split("|")
    return tuple(parts[:3] if parts[0] == "g" else parts[:2])


def interval(rows):
    # Cluster sandwich for an unweighted mean, clustered by game.
    totals = defaultdict(float)
    mean = sum(x for _, x in rows) / len(rows)
    for key, x in rows:
        totals[group(key)] += x - mean
    g = len(totals)
    half = 1.96 * sqrt(sum(x*x for x in totals.values()) * g / (g-1)) / len(rows)
    return " ".join(f"{100*x:.3f}" for x in (mean, mean-half, mean+half))


def interval_for_subset(rows):
    extra = sum(peer - own for _, peer, own, _ in rows)
    fill = extra / sum(not own for _, _, own, _ in rows)
    assert 0 <= fill <= 1
    return interval([(k, gain*(peer-(1 if own else fill))) for k, peer, own, gain in rows])


def main(pick, after, scales):
    scale = json.loads(Path(scales).read_text())
    scores = [{k: 1 / (1 + exp(max(-40, min(40, int(s) / scale[j]))))
               for k, s in read(after, "after", j, 1000000, 1).items()} for j in JUDGES]
    moves = [read(pick, "pick", e, n, 2) for n in (25000, 500000) for e in ENGINES]
    keys = sorted(set.intersection(*(set(m) for m in moves)))
    rows = []
    for key in keys:
        m = [d[key] for d in moves]
        ids = [key + "|" + x for x in m]
        if all(i in s for i in ids for s in scores):
            v = [[s[i] for i in ids] for s in scores]
            rows.append((key, m, v))
    print("complete roots", len(rows), "of", len(keys), "games", len({group(k) for k, _, _ in rows}))
    # A consequential difference requires agreement of both judges.
    for e, rival in [(0, 1), (1, 0), (4, 0)]:
        print(ENGINES[e], "vs", ENGINES[rival])
        for subset in ("all", "g", "t"):
            sample = [r for r in rows if subset == "all" or r[0].startswith(subset+"|")]
            print(subset, len(sample))
            for label, keep in [
                ("all", lambda m: True),
                ("agree25", lambda m: m[e] == m[rival]),
                ("differ25", lambda m: m[e] != m[rival]),
            ]:
                selected = [(k, m, v) for k, m, v in sample if keep(m)]
                delta = [(k, sum(s[e+5]-s[e] for s in v)/2) for k, _, v in selected]
                wins = sum(all(s[e+5]-s[e] >= .05 for s in v) for _, _, v in selected)
                losses = sum(all(s[e]-s[e+5] >= .05 for s in v) for _, _, v in selected)
                print(label, len(delta), "deep minus short (100x)", interval(delta), "repairs/spoils", wins, losses)
            print("500k disagree", sum(m[e+5] != m[rival+5] for _, m, _ in sample),
                  "rival better/worse by .05 on both",
                  *(sum(all(sign*(s[rival+5]-s[e+5]) >= .05 for s in v)
                        for _, _, v in sample) for sign in (1, -1)))

    early = read(pick, "pick", "rd11", 12500, 2)
    # Weaker signal and disjoint pair. Neither disjoint move enters the outcome.
    for i in (0, 1):
        for same in (True, False):
            for label, keep in [
                ("rd12.5", lambda k, m: k in early and (m[i] == early[k]) == same),
                ("independent", lambda k, m: (m[2] == m[3]) == same),
            ]:
                data = [(k, sum(s[i+5]-s[i] for s in v)/2)
                        for k, m, v in rows if keep(k, m)]
                print(label, ENGINES[i], "agree", same, len(data), interval(data))
    for stable in (True, False):
        for same in (True, False):
            data = [(k, sum(s[9]-s[4] for s in v)/2) for k, m, v in rows
                    if k in early and (m[4] == early[k]) == stable and (m[4] == m[0]) == same]
            print("rd11 stable, agrees with SF", stable, same, len(data), interval(data))

    # Does the same shallow scout keep working as the main search gets larger?
    for n in (25000, 50000, 100000):
        start = read(pick, "pick", "rd11", n, 2)
        for j in (0, 1, 4):
            if j == 4 and n == 25000:
                continue
            for same in (True, False):
                data = []
                for k, m, v in rows:
                    u = k + "|" + start.get(k, "-")
                    if (start.get(k) == m[j]) == same and all(u in s for s in scores):
                        data.append((k, sum(x[9]-s[u] for x, s in zip(v, scores))/2))
                print("to 500k", n, ENGINES[j], "agree", same, len(data), interval(data))

    # Control for the same engine's stability at 25k vs 100k.
    start = read(pick, "pick", "rd11", 100000, 2)
    for stable in (True, False):
        for same in (True, False):
            data = []
            for k, m, v in rows:
                u = k + "|" + start.get(k, "-")
                if (start.get(k) == m[4]) != stable or (start.get(k) == m[0]) != same:
                    continue
                if all(u in s for s in scores):
                    data.append((k, sum(x[9]-s[u] for x, s in zip(v, scores))/2))
            print("100k stable, agrees with SF", stable, same, len(data), interval(data))

    # Compare the selective choice directly with each of its components.
    for j in (0, 1, 4):
        a = []
        for k, m, v in rows:
            u = k + "|" + start.get(k, "-")
            if all(u in s for s in scores):
                deep = sum(x[9] for x in v) / 2
                scout = sum(x[j] for x in v) / 2
                quick = sum(s[u] for s in scores) / 2
                value = quick if start[k] == m[j] else deep
                a.append((k, value-deep, value-scout, value-quick))
        for idx, label in enumerate(("rd500", "scout", "rd100"), 1):
            print("selective", ENGINES[j], "minus", label, interval([(x[0], x[idx]) for x in a]))

    # Equal share sent deeper. Fill spare slots uniformly among stable roots.
    for j in (0, 1):
        a = []
        for k, m, v in rows:
            u = k + "|" + start.get(k, "-")
            if all(u in s for s in scores):
                gain = sum(x[9]-s[u] for x, s in zip(v, scores))/2
                a.append((k, start[k] != m[j], start[k] != m[4], gain))
        print("equal coverage", ENGINES[j], "minus own stability", interval_for_subset(a))

        for tag in ("g", "t"):
            subset = [x for x in a if x[0].startswith(tag + "|")]
            print("equal coverage", ENGINES[j], tag, interval_for_subset(subset))

    # Compare with a fixed budget. A search at 100k replaces the move on disagreement.
    # Account for either continuing at 25k or discarding that work and restarting.
    more = read(pick, "pick", "rd11", 50000, 2)
    high = read(pick, "pick", "rd11", 100000, 2)
    for i in (0, 1, 2, 3):
        a = []
        for k, m, v in rows:
            u, w = (k + "|" + d.get(k, "-") for d in (more, high))
            if all(u in s and w in s for s in scores):
                base = sum(s[4] for s in v) / 2
                mid, top = (sum(s[z] for s in scores) / 2 for z in (u, w))
                a.append((k, m[4] != m[i], base, mid, top))
        p = sum(d for _, d, *_ in a) / len(a)
        print(ENGINES[i], "n", len(a), "fraction", round(p, 4),
              "budget before scout, continue/restart in k", round(25+75*p, 2), round(25+100*p, 2))
        for label, same in (("agree", False), ("differ", True)):
            print(label, "100k minus 25k", interval([(k, top-base)
                  for k, d, base, _, top in a if d == same]))
        for name, col in (("50k", 3), ("100k", 4)):
            print("selective minus", name, interval([(row[0], (row[4] if row[1] else row[2])-row[col])
                  for row in a]))


if __name__ == "__main__":
    main(*sys.argv[1:])
