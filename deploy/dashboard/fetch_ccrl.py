#!/usr/bin/env python3
"""Fetch the current CCRL Blitz single-CPU list for the dashboard.

The CCRL site rejects plain urllib requests with 403; r.jina.ai returns a
readable markdown copy of the same page.  The page includes every listed
version (about 2,700) and ranks only the 908 best versions.  We keep the
ranked best versions for the dashboard's position estimate.

Run at Docker build time; if the network refuses, the committed snapshot is
left in place so the dashboard still has a list.
"""
import datetime
import json
import os
import re
import sys
import urllib.request

SOURCE = ("https://computerchess.org.uk/ccrl/404/cgi/compare_engines.cgi"
          "?class=Single-CPU+engines&print=Rating+list&cross_tables_for_best_versions_only=1")
JINA = "https://r.jina.ai/" + SOURCE
DEFAULT_OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "ccrl-blitz-1cpu.json")
ROW_RE = re.compile(r"^([^\t]*)\t([^\t]+)\t(\d+)\t(?:\+(\d+)\t)?[−-](\d+)(.*)$")


def fetch(url):
    req = urllib.request.Request(url, headers={"User-Agent": "rustduck-dashboard/1.0"})
    with urllib.request.urlopen(req, timeout=45) as resp:
        return resp.read().decode("utf-8", "replace")


def parse(body):
    rows = []
    for line in body.splitlines():
        m = ROW_RE.match(line)
        if not m:
            continue
        raw, name, rating, plus, minus, rest = m.groups()
        raw = raw.replace("\xa0", " ").strip()
        # Ranks can be ties like "38-40"; the first number is the position.
        rank_start = None
        if raw:
            mm = re.search(r"\d+", raw)
            if mm:
                rank_start = int(mm.group(0))
        cols = rest.lstrip("\t").split("\t") if rest else []
        games = None
        for c in cols:
            c = c.replace("\xa0", " ").strip()
            if c.isdigit():
                games = int(c)
                break
        score = cols[0].strip() if len(cols) > 0 else None
        rows.append({
            "rank": raw,
            "rank_start": rank_start,
            "name": name.strip(),
            "rating": int(rating),
            "error": int(plus or minus),
            "score": score if score and score.endswith("%") else None,
            "games": games,
        })
    best = [r for r in rows if r["rank"]]
    best.sort(key=lambda r: (r["rank_start"] if r["rank_start"] is not None else 10**9))
    computed = None
    m = re.search(r"Computed on ([A-Za-z]+ \d+, \d{4})", body)
    if m:
        try:
            computed = datetime.datetime.strptime(m.group(1), "%B %d, %Y").date().isoformat()
        except ValueError:
            computed = m.group(1)
    return {
        "source": "CCRL Blitz rating list, single-CPU engines, best versions only",
        "url": SOURCE,
        "computed": computed,
        "fetched": datetime.datetime.now(datetime.timezone.utc).date().isoformat(),
        "engines_listed": len(best),
        "all_engines_listed": len(rows),
        "best_versions": best,
    }


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_OUT
    body = None
    for url in (SOURCE, JINA):
        try:
            body = fetch(url)
            # The direct site can return an HTML error/challenge page with 200.
            if parse(body)["best_versions"]:
                break
        except Exception as exc:
            print(f"CCRL fetch {url[:40]} failed: {exc}", file=sys.stderr)
    if body is None:
        if os.path.exists(out):
            print(f"keeping existing {out}", file=sys.stderr)
            return 0
        return 1
    data = parse(body)
    if not data["best_versions"]:
        print("CCRL fetch returned no ranked engines", file=sys.stderr)
        if os.path.exists(out):
            print(f"keeping existing {out}", file=sys.stderr)
            return 0
        return 1
    with open(out, "w", encoding="utf-8") as fh:
        json.dump(data, fh, indent=1)
    print(f"wrote {out}: {data['engines_listed']} ranked / {data['all_engines_listed']} listed, computed {data['computed']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
