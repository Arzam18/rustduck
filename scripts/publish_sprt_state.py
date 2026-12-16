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


def read_existing_history(repo, existing):
    """Return history from the current sprt-state/latest.json, if any."""
    if existing.returncode != 0:
        return []
    try:
        body = json.loads(existing.stdout)
        content = body.get("content") or ""
        raw = base64.b64decode(content).decode("utf-8")
        old = json.loads(raw)
    except (ValueError, TypeError, KeyError):
        return []
    hist = old.get("history") or []
    if not isinstance(hist, list):
        return []
    return [h for h in hist if isinstance(h, dict)]


def history_entry(d):
    return {k: d.get(k) for k in (
        "test_id", "wave", "games", "llr", "llr_bounds", "elo", "elo_ci95",
        "ptnml", "status", "final", "tc", "elo0", "elo1", "updated_at")}


def main():
    if not os.path.exists(RESULT):
        print("no sprt-result.json; nothing to publish", file=sys.stderr)
        return 0
    with open(RESULT, encoding="utf-8") as fh:
        data = json.load(fh)
    test_id = str(data.get("test_id") or "")
    if not test_id.startswith("q-"):
        print(f"not a merge-queue test ({test_id}); not publishing to {BRANCH}", file=sys.stderr)
        return 0
    data["updated_at"] = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    repo = os.environ["GITHUB_REPOSITORY"]
    # Create the state branch on first use, pointing at this run's commit.
    ref = gh("api", f"repos/{repo}/git/ref/heads/{BRANCH}", check=False)
    if ref.returncode != 0:
        sha = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
        gh("api", "--method", "POST", f"repos/{repo}/git/refs",
           "-f", f"ref=refs/heads/{BRANCH}", "-f", f"sha={sha}")
    existing = gh("api", f"repos/{repo}/contents/{PATH}?ref={BRANCH}", check=False)
    file_sha = None
    old_history = read_existing_history(repo, existing)
    if existing.returncode == 0:
        try:
            file_sha = json.loads(existing.stdout).get("sha")
        except ValueError:
            pass
    # Keep the per-wave history for this test; a new test starts a clean list.
    incoming = data.pop("history", None) or []
    history = incoming if incoming else old_history
    history = [h for h in history if h.get("test_id") == data.get("test_id")]
    entry = history_entry(data)
    by_key = {(h.get("test_id"), h.get("wave")): h for h in history}
    by_key[(entry.get("test_id"), entry.get("wave"))] = entry
    history = sorted(by_key.values(), key=lambda h: (h.get("test_id") or "", h.get("wave") or 0))
    data["history"] = history
    payload = json.dumps(data, indent=2) + "\n"
    b64 = base64.b64encode(payload.encode("utf-8")).decode("ascii")
    args = ["api", "--method", "PUT", f"repos/{repo}/contents/{PATH}",
            "-f", f"message=SPRT state: {data.get('test_id', 'test')} wave {data.get('wave', '?')}",
            "-f", f"content={b64}", "-f", f"branch={BRANCH}"]
    if file_sha:
        args += ["-f", f"sha={file_sha}"]
    gh(*args)
    print(f"published {data.get('test_id')} wave {data.get('wave')} "
          f"(LLR {data.get('llr')}, {len(history)} wave points) to {BRANCH}/{PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
