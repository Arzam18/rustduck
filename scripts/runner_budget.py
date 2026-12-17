#!/usr/bin/env python3
"""Runner accounting for GitHub Actions (stdlib only).

The account has RUNNERS concurrent jobs. The merge queue reserves one for its
own job and `lanes.background_parallel` for the background lane
(scripts/queue-settings.json). Every other live run holds the jobs it has not
finished yet, queued ones included: that is its real width, not a guess per
workflow. A run whose matrix has not expanded yet (its plan job is still
running) is charged its workflow's declared width (DECLARED).

`wave` sizes one SPRT wave to the runners that are free: fewer shards with
proportionally more rounds each, so a wave plays about the same number of
games without leaving runners idle at the wave barrier while some shards wait
for a free runner. Used by .github/workflows/sprt.yml's plan job.

    python3 scripts/runner_budget.py wave --shards 18 --rounds 6 --exclude-run 123
    -> {"shards": 7, "rounds": 16, "free": 7, "held": 12, "who": [...]}
"""
import argparse
import json
import math
import os
import subprocess
import sys

RUNNERS = 20
# Lanes the queue reserves itself: its own job and the background lane.
RESERVED_WORKFLOWS = ("queue.yml", "datagen.yml")
# Charged before a run's matrix expands (only its setup job exists yet).
DECLARED = {"spsa.yml": 12, "train-sweep.yml": 16, "sprt.yml": 18,
            "ccrl-ladder.yml": 18, "peer-match.yml": 18}
SETUP_JOBS = ("plan", "build", "report", "merge", "setup")
# A wave never drops below this many shards, nor stretches a shard's rounds
# beyond MAX_STRETCH x the nominal (the play job's timeout is 340 minutes and
# the longest nominal LTC shard takes about an hour). 17 Dec: 4 -> 2. A wave
# cannot grow once dispatched, so a wave sized while SPSA held 12 runners ran
# 6 shards at 3x rounds and left ~14 runners idle after the SPSA ended; at 2x
# such a wave ends sooner and the next one is sized on the free runners.
MIN_SHARDS = 4
MAX_STRETCH = 2


def background_parallel(settings_path=None):
    path = settings_path or os.path.join(os.path.dirname(os.path.abspath(__file__)), "queue-settings.json")
    try:
        with open(path) as fh:
            return int(json.load(fh).get("lanes", {}).get("background_parallel", 1))
    except (OSError, ValueError):
        return 1


def _gh_json(args):
    res = subprocess.run(["gh", *args], capture_output=True, text=True, check=True)
    return json.loads(res.stdout)


def run_width(workflow, jobs):
    """Runners a live run holds: its unfinished jobs, or its declared width
    while only setup jobs exist (the matrix has not expanded yet)."""
    if not jobs:
        # Dispatched but never assigned a job by GitHub: holds no runner.
        return 0
    live = [j for j in jobs if j.get("status") != "completed"]
    matrix = [j for j in jobs if not str(j.get("name", "")).lower().startswith(SETUP_JOBS)]
    if not matrix:
        return max(len(live), DECLARED.get(workflow, len(live)))
    return len(live)


def held_by_others(runs, jobs_of, exclude_run=None):
    """(runners held, [labels]) over live runs other than exclude_run and the
    queue's reserved lanes. runs: dicts with id, path or name, status,
    display_title; jobs_of(run_id) -> list of job dicts."""
    used, who = 0, []
    for r in runs:
        if r.get("status") == "completed" or str(r.get("id")) == str(exclude_run):
            continue
        wf = os.path.basename(r.get("path") or r.get("name") or "")
        if wf in RESERVED_WORKFLOWS:
            continue
        n = run_width(wf, jobs_of(r["id"]))
        if n:
            used += n
            who.append(f"{r.get('display_title') or wf} ({n})")
    return used, who


def size_wave(shards, rounds, free):
    """Shards and rounds per shard for a wave with `free` runners."""
    eff = max(MIN_SHARDS, min(shards, free))
    stretched = min(math.ceil(shards * rounds / eff), rounds * MAX_STRETCH)
    return eff, max(rounds, stretched)


def live_runs(repo):
    runs = []
    for status in ("in_progress", "queued"):
        page = _gh_json(["api", f"repos/{repo}/actions/runs?status={status}&per_page=100"])
        runs += page.get("workflow_runs", [])
    return runs


def main(argv=None):
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    w = sub.add_parser("wave")
    w.add_argument("--shards", type=int, required=True)
    w.add_argument("--rounds", type=int, required=True)
    w.add_argument("--exclude-run", default=os.environ.get("GITHUB_RUN_ID"))
    w.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", "dukky/rustduck"))
    a = ap.parse_args(argv)
    try:
        runs = live_runs(a.repo)
        used, who = held_by_others(
            runs, lambda rid: _gh_json(["api", f"repos/{a.repo}/actions/runs/{rid}/jobs?per_page=100"]).get("jobs", []),
            a.exclude_run)
    except (subprocess.CalledProcessError, ValueError, KeyError) as e:
        # No accounting: keep the nominal wave rather than fail the test.
        print(json.dumps({"shards": a.shards, "rounds": a.rounds, "error": str(e)[:200]}))
        return 0
    free = RUNNERS - 1 - background_parallel() - used
    shards, rounds = size_wave(a.shards, a.rounds, free)
    print(json.dumps({"shards": shards, "rounds": rounds, "free": free, "held": used, "who": who}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
