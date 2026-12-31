#!/usr/bin/env python3
"""Compare ladder anchor sets before playing: expected interval and bias.

    python3 scripts/ladder_design.py --rating 3732 --set old=a,b,c --set new=d,e,f

For each set it simulates whole ladders and fits them with ccrl_ladder.py's own
code. Pair-score variance by rating difference comes from the 3,000-game
ladders in tests/ladder-log.jsonl. The scores are drawn from two truths:
  logistic  the curve the fit assumes: checks the printed interval;
  ccrl      the curve CCRL's own head-to-head results follow between engines
            rated 3640-3800 (list of 25 Dec 2026, 1,271 pairings): a win/draw/
            loss model with a draw width of 325 Elo. There the stronger engine
            scores more than the logistic says (+20 Elo at a 100 difference),
            so weak anchors make a ladder read high.
Anchor errors: each simulated ladder also moves every anchor's true rating by
its CCRL error.
"""
import argparse
import json
import math
import os
import random
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from ccrl_ladder import Z95, analyse, expected, ml_rating, score_sum_variance  # noqa: E402

DRAW_WIDTH = 325.0


def ccrl_curve(diff):
    x = 10 ** (-DRAW_WIDTH / 400)
    d = diff * (1 + x) ** 2 / (4 * x)
    win, loss = expected(d, DRAW_WIDTH), expected(-d, DRAW_WIDTH)
    return 0.5 * (1 + win - loss)


def pair_variances(log):
    """[(rating - anchor, variance of a pair's score)] from the 3,000-game ladders."""
    out = []
    with open(log) as fh:
        for line in fh:
            row = json.loads(line)
            if row.get("games", 0) < 3000:
                continue
            for a in row["anchors"]:
                m = sum(a.get("penta") or [])
                if m >= 100:
                    out.append((row["rating"] - a["ccrl"], score_sum_variance(a) / m))
    return out


def variance_at(points, diff, width=25.0):
    w = [(math.exp(-((d - diff) / width) ** 2 / 2), v) for d, v in points]
    total = sum(x for x, _ in w)
    return sum(x * v for x, v in w) / total if total > 1e-6 else statistics.mean(v for _, v in points)


def sample_pairs(rng, mean, var, m):
    """Five-way counts of m pairs with about this mean and variance: each pair is
    the mean rounded to a half point at random, plus symmetric half-point noise."""
    lo = math.floor(2 * mean) / 2
    p_up = (mean - lo) * 2
    q = min(1.0, max(0.0, (var - p_up * (1 - p_up) / 4) * 4))
    penta = [0] * 5
    for _ in range(m):
        x = lo + 0.5 * (rng.random() < p_up)
        if rng.random() < q:
            x += rng.choice((-0.5, 0.5))
        penta[min(4, max(0, round(2 * x)))] += 1
    return penta


def simulate(anchors, rating, games, curve, points, rng, reps):
    est, halves = [], []
    pairs = games // len(anchors) // 2
    for _ in range(reps):
        rows = []
        for a in anchors:
            truth = a["ccrl"] + rng.gauss(0, (a.get("ccrl_err") or 20) / Z95)
            penta = sample_pairs(rng, 2 * curve(rating - truth), variance_at(points, rating - truth), pairs)
            score = sum(c * i / 2 for i, c in enumerate(penta)) / (2 * pairs)
            rows.append({"anchor": a["name"], "ccrl": a["ccrl"], "ccrl_err": a.get("ccrl_err"), "games": 2 * pairs,
                         "score": score, "penta": penta, "unpaired": [0, 0, 0], "wins": 0, "draws": 0, "losses": 0})
        res = analyse(rows, binomial=False)
        est.append(res["rating"])
        halves.append((res["ci"][1] - res["ci"][0]) / 2)
    return statistics.mean(est) - rating, Z95 * statistics.stdev(est), statistics.mean(halves)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--anchors", default=os.path.join(HERE, "anchors-elite.json"))
    ap.add_argument("--log", default=os.path.join(HERE, "..", "tests", "ladder-log.jsonl"))
    ap.add_argument("--set", action="append", required=True, metavar="NAME=a,b,c")
    ap.add_argument("--rating", type=float, action="append", required=True)
    ap.add_argument("--games", type=int, action="append")
    ap.add_argument("--reps", type=int, default=400)
    args = ap.parse_args()
    with open(args.anchors) as fh:
        meta = {a["name"]: a for a in json.load(fh)["anchors"]}
    points = pair_variances(args.log)
    print("set    rating games  mean anchor  mean score | logistic truth: bias, 95% spread, printed +- | CCRL-curve truth: bias")
    for spec in args.set:
        name, _, members = spec.partition("=")
        anchors = [meta[n] for n in members.split(",")]
        for rating in args.rating:
            noiseless = [{"ccrl": a["ccrl"], "games": 1, "score": ccrl_curve(rating - a["ccrl"])} for a in anchors]
            exact = ml_rating(noiseless) - rating
            for games in args.games or [600, 3000]:
                rng = random.Random(1)
                b, spread, half = simulate(anchors, rating, games, lambda d: expected(d, 0), points, rng, args.reps)
                print(f"{name:6} {rating:.0f}  {games:5}  {statistics.mean(a['ccrl'] for a in anchors):8.0f}"
                      f"  {statistics.mean(expected(rating, a['ccrl']) for a in anchors):10.3f}"
                      f"  | {b:+5.1f}  {spread:5.1f}  {half:5.1f} | {exact:+5.1f}")


if __name__ == "__main__":
    main()
