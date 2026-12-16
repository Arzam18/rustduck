#!/usr/bin/env python3
"""Publish the latest SPRT wave result to the public sprt-state branch.

Called by .github/workflows/sprt.yml after each wave.  The dashboard reads
sprt-state/latest.json to show the cumulative LLR/Elo while the next wave is
still running.  Uses the workflow's GITHUB_TOKEN; no secret is stored in the
repo or the dashboard.
"""
import base64
import datetime
import json
import os
import subprocess
import sys

RESULT = "sprt-result.json"
BRANCH = "sprt-state"
PATH = "latest.json"


def gh(*args, check=True):
    return subprocess.run(["gh", *args], check=check, capture_output=True, text=True)


def main():
    if not os.path.exists(RESULT):
        print("no sprt-result.json; nothing to publish", file=sys.stderr)
        return 0
    with open(RESULT, encoding="utf-8") as fh:
        data = json.load(fh)
    data["updated_at"] = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    payload = json.dumps(data, indent=2) + "\n"
    repo = os.environ["GITHUB_REPOSITORY"]
    # Create the state branch on first use, pointing at this run's commit.
    ref = gh("api", f"repos/{repo}/git/ref/heads/{BRANCH}", check=False)
    if ref.returncode != 0:
        sha = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
        gh("api", "--method", "POST", f"repos/{repo}/git/refs",
           "-f", f"ref=refs/heads/{BRANCH}", "-f", f"sha={sha}")
    existing = gh("api", f"repos/{repo}/contents/{PATH}?ref={BRANCH}", check=False)
    file_sha = None
    if existing.returncode == 0:
        try:
            file_sha = json.loads(existing.stdout).get("sha")
        except ValueError:
            pass
    b64 = base64.b64encode(payload.encode("utf-8")).decode("ascii")
    args = ["api", "--method", "PUT", f"repos/{repo}/contents/{PATH}",
            "-f", f"message=SPRT state: {data.get('test_id', 'test')} wave {data.get('wave', '?')}",
            "-f", f"content={b64}", "-f", f"branch={BRANCH}"]
    if file_sha:
        args += ["-f", f"sha={file_sha}"]
    gh(*args)
    print(f"published {data.get('test_id')} wave {data.get('wave')} (LLR {data.get('llr')}) to {BRANCH}/{PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
