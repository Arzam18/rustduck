#!/usr/bin/env python3
import argparse
import os
import re
import subprocess
import sys
import time


ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GAUNTLET = os.path.join(ROOT, "scripts", "gauntlet.py")
BENCH = os.path.join(ROOT, "scripts", "bench.py")
OPENINGS = os.path.join(ROOT, "scripts", "openings.txt")
ENGINE = "./target/release/rustduck"


def run_step(name: str, cmd: list[str], allow_fail: bool = False) -> int:
    print(f"\n== {name} ==", flush=True)
    print("+", " ".join(cmd), flush=True)
    proc = subprocess.run(cmd, cwd=ROOT)
    if proc.returncode != 0 and not allow_fail:
        raise SystemExit(proc.returncode)
    return proc.returncode


def check_engine(name: str, commands: str, expected: list[str]) -> None:
    print(f"\n== {name} ==", flush=True)
    proc = subprocess.run(
        [ENGINE], input=commands + "\nquit\n", text=True,
        stdout=subprocess.PIPE, cwd=ROOT, timeout=120,
    )
    print(proc.stdout, end="", flush=True)
    proc.check_returncode()
    for pattern in expected:
        if not re.search(pattern, proc.stdout, re.MULTILINE):
            raise SystemExit(f"{name} failed: missing expected output matching {pattern}")


def main() -> int:
    ap = argparse.ArgumentParser(description="One-command correctness/performance/benchmark validation")
    ap.add_argument("--baseline", default=None, help="Optional frozen baseline engine for A/B smoke")
    ap.add_argument("--games", type=int, default=24)
    ap.add_argument("--movetime", type=int, default=20)
    ap.add_argument("--max-plies", type=int, default=160)
    ap.add_argument("--parallel", type=int, default=4)
    ap.add_argument("--depth", type=int, default=5, help="Bench depth")
    ap.add_argument("--hash", type=int, default=256)
    ap.add_argument("--jsonl-dir", default=os.path.join(ROOT, "tmp", "test-change"))
    ap.add_argument("--openings-file", default=OPENINGS)
    ap.add_argument(
        "--candidate-option",
        action="append",
        default=[],
        help="Repeated UCI option in Name=Value form for the candidate engine",
    )
    ap.add_argument(
        "--baseline-option",
        action="append",
        default=[],
        help="Repeated UCI option in Name=Value form for the baseline engine",
    )
    args = ap.parse_args()

    os.makedirs(args.jsonl_dir, exist_ok=True)
    stamp = time.strftime("%Y%m%d_%H%M%S", time.gmtime())

    run_step("cargo check", ["cargo", "check"])
    run_step("release build", ["cargo", "build", "--release"])
    check_engine("perfttest", "perfttest", [r"^info string perfttest summary ([1-9][0-9]*)/\1 passed\b"])
    check_engine("selftest", "selftest 100", [r"^info string selftest ok positions 100 makeundo_checks [1-9][0-9]*$"])
    check_engine(
        "uci smoke", "uci\nisready\nposition startpos\ngo depth 4",
        [r"^uciok$", r"^readyok$", r"^info depth 4 ", r"^bestmove [a-h][1-8][a-h][1-8][qrbn]?$"],
    )
    bench_cmd = [sys.executable, BENCH, "--engine", ENGINE, "--depth", str(args.depth)]
    for option in args.candidate_option:
        bench_cmd.extend(["--engine-option", option])
    run_step("bench", bench_cmd)

    if args.baseline:
        jsonl_path = os.path.join(args.jsonl_dir, f"{stamp}_ab_smoke.jsonl")
        gauntlet_cmd = [
            sys.executable,
            GAUNTLET,
            "--engine-a",
            ENGINE,
            "--engine-b",
            args.baseline,
            "--engine-a-name",
            "candidate",
            "--engine-b-name",
            "baseline",
            "--engine-a-option",
            "OwnBook=false",
            "--engine-b-option",
            "OwnBook=false",
            "--engine-a-option",
            f"Hash={args.hash}",
            "--engine-b-option",
            f"Hash={args.hash}",
            "--games",
            str(args.games),
            "--movetime",
            str(args.movetime),
            "--max-plies",
            str(args.max_plies),
            "--parallel",
            str(args.parallel),
            "--jsonl",
            jsonl_path,
        ]
        for option in args.candidate_option:
            gauntlet_cmd.extend(["--engine-a-option", option])
        for option in args.baseline_option:
            gauntlet_cmd.extend(["--engine-b-option", option])
        if args.openings_file:
            gauntlet_cmd.extend(["--openings-file", args.openings_file])
        run_step("A/B smoke", gauntlet_cmd)
        print(f"\nA/B JSONL: {jsonl_path}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
