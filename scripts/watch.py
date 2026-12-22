#!/usr/bin/env python3
"""Watch a long job until it finishes, fails, stalls or times out; print why.

One tested watcher for every long job, instead of a hand-written shell loop each time.
Those loops kept failing (20 Dec):
- zsh does not word-split `set -- $o`, so done-checks never matched;
- `gh run watch` at its 3 s default burned the GitHub API limit;
- one loop looked for the wrong process name;
- one remote start kept ssh open and hung.

Usage (the check command runs under bash, every --every seconds):
  python3 scripts/watch.py --every 300 \\
      --cmd "~/rustduck-data/dssh 'cat /mnt/e/run/summary.log'" \\
      --done 'TRAINING_DONE' --fail 'FAILED|panicked|Traceback' --stall-min 60

- Exit 0 when --done matches; it prints the matching lines and the tail of the output.
- Exit 1 when --fail matches.
- Exit 3 when the check prints TAILSCALE_REAUTH_NEEDED (dssh exit 2). Give the owner the link at once.
- Exit 4 when the output has not changed for --stall-min minutes. 0 turns the stall check off;
  the job may have died.
- Exit 5 at --timeout-h.
- Exit 6 when the check command itself fails --max-errors times in a row.

The first check runs at once and prints what it sees. If that first look already matches --done,
the watcher says so and exits 0, so a wrong pattern shows up immediately rather than hours later.
Patterns are Python regexes matched against each line (re.search). Stdlib only.
"""
import argparse
import re
import subprocess
import sys
import time


def run(cmd, timeout):
    try:
        p = subprocess.run(["/bin/bash", "-c", cmd], capture_output=True, text=True, timeout=timeout)
        return p.returncode, (p.stdout + p.stderr)
    except subprocess.TimeoutExpired:
        return 124, f"check timed out after {timeout}s"


def matches(pattern, text):
    if not pattern:
        return []
    rx = re.compile(pattern)
    return [l for l in text.splitlines() if rx.search(l)]


def tail(text, n=8):
    return "\n".join(text.strip().splitlines()[-n:])


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter,
                                 allow_abbrev=False)  # `--timeout 900` used to mean 900 hours
    ap.add_argument("--cmd", required=True, help="check command (bash)")
    ap.add_argument("--done", required=True, help="regex: a matching line means finished")
    ap.add_argument("--fail", default=r"FAILED|panicked|Traceback|No such file", help="regex: a matching line means failed")
    ap.add_argument("--every", type=float, default=300, help="seconds between checks (default 300)")
    ap.add_argument("--stall-min", type=float, default=0, help="minutes of identical output = stalled (0 = off)")
    ap.add_argument("--timeout-h", type=float, default=24)
    ap.add_argument("--max-errors", type=int, default=3, help="consecutive non-zero check exits before giving up")
    ap.add_argument("--check-timeout", type=float, default=120, help="seconds one check may take")
    a = ap.parse_args(argv)

    start = time.time()
    last_out, last_change, errors, first = None, time.time(), 0, True
    while True:
        rc, out = run(a.cmd, a.check_timeout)
        if "TAILSCALE_REAUTH_NEEDED" in out:
            print(out.strip())
            return 3
        if first:
            print(f"first check (rc {rc}):\n{tail(out)}\n---", flush=True)
        if rc != 0 and not out.strip():
            errors += 1
            if errors >= a.max_errors:
                print(f"check failed {errors} times in a row (rc {rc})")
                return 6
        else:
            errors = 0
        bad = matches(a.fail, out)
        if bad:
            print("FAIL:\n" + "\n".join(bad[-5:]) + "\n--- tail:\n" + tail(out))
            return 1
        good = matches(a.done, out)
        if good:
            print(("DONE (already at the first check: check the pattern if unexpected)" if first else "DONE")
                  + ":\n" + "\n".join(good[-5:]) + "\n--- tail:\n" + tail(out))
            return 0
        if out != last_out:
            last_out, last_change = out, time.time()
        elif a.stall_min and time.time() - last_change > a.stall_min * 60:
            print(f"STALLED: output unchanged for {a.stall_min:.0f} min:\n{tail(out)}")
            return 4
        if time.time() - start > a.timeout_h * 3600:
            print(f"TIMEOUT after {a.timeout_h} h:\n{tail(out)}")
            return 5
        first = False
        time.sleep(a.every)


if __name__ == "__main__":
    sys.exit(main())
