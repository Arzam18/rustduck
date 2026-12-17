# Rustduck progress dashboard (Dokku)

A live status page at https://rustduck-dash.dev.duk.im (Dokku app `rustduck-dash`, renamed from
`rustfish-dash` on 12 Dec 2026; the old https://rustfish-dash.dev.duk.im address still serves the same
app). Written for visitors first: each figure appears once, strength comes first, internals last.
Top to bottom:

1. Intro line, then four tiles: strength (labelled self-tested, CCRL Blitz scale, not an official
   CCRL rating), the comparable place on the CCRL Blitz list, the next goal, and the Computer
   Chess Index (E1) rating. CCI is independent testing on its own scale: the tile leads with
   VLTC (the closest match to the 120+1 ladder) and lists LTC/STC, the range, games and the
   published date.
2. Strength over time: a one-line method note, the ladder chart (95% interval band, goal lines,
   merged changes as diamonds; "All" or "Last 4 weeks", which phones start on), the changes merged
   since the last ladder (collapsed), and the ladder runs as a table.
3. Being tested now: the item the merge queue is testing and the pending queue.
4. Results: recent test results and all accepted changes (test Elo bars).
5. Neural networks: one row per net (shape, test Elo, status; training data and recipe in the
   row's hover text) and the older v1 nets.
6. Elsewhere: the Lichess bot card, then `plan.md` (the roadmap) rendered.
7. Infrastructure: recent commits, GitHub Actions runners and, once a training box pushes its
   status, the training machines.

Long lists show their newest rows with a "Show all" button (the choice
survives the minute refresh); the plan is clamped behind "Show the full plan".
The layout is checked at 390 px wide (phone) as well as desktop.

`server.py` is Python stdlib only. It reads public data (no token):

- `raw.githubusercontent.com`: `tests/ladder-log.jsonl`, `tests/sprt-log.jsonl`,
  `plan.md`, `scripts/queue-settings.json` (wave sizes, time controls),
  `scripts/ccrl-targets.json` (CCRL list thresholds) and `docs/releases.json` (published releases:
  chart line, Releases card, ladder-table badge, intro link; add a row with each release) on `main`; `queue.json`
  and `log.jsonl` on `queue-state`; `net/experiments.jsonl` (main, else the
  `netloop` branch) and the v1 `net/chain.json`. The NNUE panel lists every net
  branch's latest gate status straight from the queue log joined by branch
  name to its `netloop record` row; a gated net with no row is still listed
  (`scripts/check_net_records.py` finds them), and rows with branch `local-<id>` (laptop-only
  experiments, `netloop record-local`) show as "local only".
- `raw.githubusercontent.com/computer-chess-index/cci/main/engines/Rustduck.json`: the
  independent Computer Chess Index rating (E1/P1 test machines, STC/LTC/VLTC, published per
  version; the `DetailedEvaluationResults` detail gives range, games and score). Cached 6 h
  (`TTL_CCI`), refreshed only when a page asks; failure keeps the last good value and shows
  the standard banner. The tile shows the E1 variant.
- `computer-chess-index.github.io/cci/CCIRatings2.html`: the CCI E1 ratings table, parsed
  for Rustduck's rank per time control (same 6 h TTL).
- `api.github.com` (unauthenticated, 60 req/h): every in-progress Actions run
  (`actions/runs?status=in_progress`, so a long SPSA round is never missed),
  the latest 30 runs (queued runs and the last finished SPRT wave), the job
  list of each live multi-job run, and recent `main` commits.
- `lichess.org` (public API, no token) for the Lichess bot card, served
  separately as `/api/lichess`: `/api/user/{name}` (ratings and game counts per
  speed), `/api/users/status?ids={name}` (online / playing),
  `/api/games/user/{name}?max=10` (NDJSON, recent games) and
  `/api/user/{name}/rating-history` (sparklines, last 60 days played). Each is
  cached 5 minutes (at most 4 requests per 5 minutes) with a descriptive
  User-Agent; a failure is remembered for a minute before retrying. The page
  fetches it on its own, so if Lichess is down only that card says
  "unavailable". The account is bound to the bot's token, not named in
  `deploy/lichess-bot/config.yml`, so set it once:
  `ssh dokku@dev.duk.im config:set rustduck-dash LICHESS_USER=<bot account>`
  (unset: the card says "not configured" and makes no requests).
  Tests: `python3 deploy/dashboard/test_lichess.py` (no network).

Each upstream URL is cached in memory and refreshed only when a page asks,
with ETags: raw files 2 min, the in-progress runs list 3 min, the recent runs
list 6 min, commits 20 min, the CCI rating 6 h, and the live runs' job lists share a budget of 20
fetches an hour (each run's TTL is `max(3 min, 3600 s x live runs / 20)`).
Worst case ~53 requests/hour, under the 60/hour limit even with the page open
all day; ETag 304s do not count. If GitHub is unreachable the last good data
is served with a warning banner. The page polls `/api/status` every minute.

### CCRL position cache
`fetch_ccrl.py` fetches the CCRL Blitz single-CPU list at Docker build time
(falling back to the committed `ccrl-blitz-1cpu.json` if the site refuses) and
stores the 908 ranked best versions with their rating/error and the list's
computed date. `/api/status` returns `strength.positions.measured` and
`.estimated`: the approximate rank at that rating (engines strictly above +1),
plus the three nearest engines. The headline "Comparable place" tile uses the
estimated position and the list date. Rank-based goals (top 100 / top 10) are
derived from that same list, so the top-10 number moves with the position; the
fixed short-term 3400 goal stays as written. `scripts/ccrl-targets.json` still
supplies the goal names and the fixed rating.

### CCI rating
`build_cci(doc)` reads `engines/Rustduck.json` from the CCI repo and returns
`cci: {engine, generated, url, ccrl_fit, variants: [{id, cpu, version, published, stc, ltc, vltc}]}`
where each time-control object has `elo` plus `range`, `matches`, `score`,
`avg_opp` from `DetailedEvaluationResults`. Only variants with entries are
returned (E1, P1; T1 is empty today). The headline tile uses E1 — CCI's own
scale, not CCRL's — because that is the variant our notes quote; VLTC is the
headline number (its 2m24s+1.12s is the closest to our 120+1 ladder), LTC/STC
sit in the second sub line with the tested version and the published date.

- **Rank.** The public `CCIRatings2.html` (the E1 table) is fetched and parsed
  by `parse_cci_ratings` (engine, version, tc, cElo, games per row).
  `cci_ranks` gives Rustduck's place per time control: 1 + the number of
  entries with a strictly higher cElo; `of` is the table size for that time
  control. Ranks attach to the E1 variant's `stc`/`ltc`/`vltc` objects
  (`rank`, `of`); the tile shows the VLTC rank and the other two in the sub
  line. The HTML is cached 6 h like the JSON (`sources.cci_table`).
- **Fitted CCRL conversion.** `CCI_CCRL_FIT` in server.py holds the OLS fit
  from `docs/cci-analysis-2026-12-16.md`: CCRL Blitz 1CPU = a + b * CCI E1
  (VLTC: 776.9 + 0.8247 * CCI, n=77, R^2 0.977, RMSE 23.1; LTC and STC fits
  too, only VLTC is quoted). `build_cci` adds `ccrl_est` (rounded) to each
  time-control object; the tile shows the VLTC one as "≈ 3,660 CCRL Blitz
  (fitted)" with the formula, n, R^2 and RMSE in its hover text. The fit is a
  fixed 16 Dec 2026 measurement, not refitted per request; update the
  constants and the doc together if it is redone.

`sources.cci` carries the fetch time so the freshness line and banner work as
for every other source; the `local: true` sources (the committed CCRL list
snapshot) are excluded from the page's "GitHub data from" line, which is
about GitHub fetches only.

### Test details and partial SPRT results
Click a test name in **Now testing** or a row in **Recent outcomes** to open
the test dialog: candidate/base, mode, time control, state, wave/shards, LLR
with bounds, Elo/CI, games, ptnml and the Actions link. The in-flight SPRT
shows the cumulative result of its last completed wave (`sprt-state/latest.json`),
so the page has an LLR and Elo while the next wave is still running. The
`sprt.yml` report job publishes that file to the `sprt-state` branch after
each wave; the server reads it from raw.githubusercontent.com. Each published
state keeps the per-wave `history` for the current test. The test dialog plots
two inline SVG charts from those points: **LLR over games** with the pass/fail
bounds and continue band, and **Elo over games** with each wave's 95% confidence
band and the H0/H1 Elo lines; each dot's tooltip has wave, Elo, LLR and games.
Pass is LLR ≥ the upper bound (usually +2.944), fail is LLR ≤ the lower bound;
H0/H1 are the Elo endpoints, and the pass/fail decision is read from the LLR
chart rather than the Elo estimate.

### CI runners
The panel counts what is actually running, not the queue's lane settings: the
in-progress jobs (and jobs waiting for a runner) of every live run, from each
run's Actions job list, grouped by workflow file into SPRT / queue
(`sprt.yml`, `queue.yml`), SPSA (`spsa.yml`), CCRL ladder
(`ccrl-ladder.yml`) and other (CI, datagen, train-sweep, ...), out of the
account's 20 concurrent jobs. Single-job workflows (`queue.yml`, `ci.yml`)
count as one job without a fetch. A run whose job list can't be fetched is
listed as "jobs unknown" and the total shows as a lower bound (">= n"). The
stc shard count from `scripts/queue-settings.json` is shown as context only.
Logic: `build_runner_usage` in `server.py`.

### NNUE generations
One row per trainer-v2 net (`net/experiments.jsonl` joined by branch to the
queue log), grouped by generation (the `gN` in the id or branch; E1-E3 as
"E"), newest first, the net on main at the top: shape (hidden width H, output buckets,
king-bucket layout, threat inputs) and the gate (mode, Elo +- CI, games, status). Training data,
pool size (`positions_per_epoch`), recipe and notes are in each row's hover text; the API still
carries the best-scale val losses (`best_scale_val` / `best_scale_val17x2`) for tools. A net that
passed its gate stays "merged" through its post-merge check. A gated net with no experiments row is
still listed, with its shape read from the branch name (`nnue-g8h1024kb8m-ep`: gen 8, H1024, kb8m,
threats ep; marked `*`).
Collapsed view: merged nets, anything testing or queued, the last 2 days, and
the newest net of a generation that never merged. Optional record fields the
table understands: `threats` (or `inputs`), `train_data`, `best_scale_val`,
`best_scale_val17x2`. Logic: `build_generations` in `server.py`.

Ladder runs with far fewer games than planned (a cancelled or partial run) are
flagged `partial` and drawn hollow with their own CI bar.

## Run locally
```bash
PORT=8765 python3 deploy/dashboard/server.py   # http://localhost:8765
```

## One-time setup (done)
```bash
ssh dokku@dev.duk.im apps:create rustduck-dash
ssh dokku@dev.duk.im builder-dockerfile:set rustduck-dash dockerfile-path deploy/dashboard/Dockerfile
ssh dokku@dev.duk.im ps:set rustduck-dash procfile-path deploy/dashboard/Procfile
ssh dokku@dev.duk.im resource:limit rustduck-dash --memory 128m
ssh dokku@dev.duk.im ports:set rustduck-dash http:80:5000
git remote add dokku-dash dokku@dev.duk.im:rustduck-dash
git push dokku-dash main
ssh dokku@dev.duk.im ps:scale rustduck-dash web=1
ssh dokku@dev.duk.im letsencrypt:enable rustduck-dash
```

## Redeploy
```bash
git push dokku-dash main            # or <branch>:main
ssh dokku@dev.duk.im logs rustduck-dash -t
```

## Machine status push
A training box (the desktop: GPU training, CPU datagen) reports through
`POST /api/machine`: a JSON object (<16 KB) with
`Authorization: Bearer $MACHINE_TOKEN` (constant-time compare; the legacy
`LAPTOP_TOKEN` is accepted too; rejected when neither is set). The server keeps
the latest payload per `machine` name (up to 8; also in
`$DATA_DIR/machines.json` if `DATA_DIR` is set) and `/api/status` returns them
as `machines: [{name, schema, payload, received, age_s}]`. The page shows a
"Training machines" card only for payloads with `"schema": "machine-status/1"`
(stale past 15 minutes) and hides it when there are none. The old
`POST /api/laptop` still works (stored as machine `laptop`), but the laptop
card is gone, so `scripts/laptop_status.py`'s payloads are no longer shown.

Payload (`machine-status/1`, what `scripts/machine_status.py` sends):
```json
{"schema": "machine-status/1", "machine": "desktop", "ts": 1794529069,
 "gpu": {"name": "g9h1024kb8m", "log": "~/rustduck-data/g9h1024kb8m.log",
         "hidden": 1024, "buckets": 8, "king_buckets": "kb8m", "threats": null,
         "epoch": 3, "epochs": 10, "positions": 3201732989, "val": 0.025601, "val_q": 0.025611,
         "pos_s": 2250000, "progress": 0.34, "eta_s": 9300, "done": false, "keep_best": null,
         "out": null, "updated_s": 400, "idle": false},
 "datagen": {"name": "D2005", "log": "~/rustduck-data/D2005.log", "seed": 2005, "nodes": 5000,
             "out": "D2005.txt", "games_done": 120000, "games_total": 200000,
             "positions": 9480000, "games_s": 9.8, "pos_s": 774, "eta_s": 8160,
             "done": false, "updated_s": 30, "idle": false},
 "disk": [{"path": "~/rustduck-data", "free_gb": 180.2, "total_gb": 1000.0}],
 "load": [9.1, 9.0, 8.8]}
```
`gpu` / `datagen` are `null` when no matching log is found. GPU progress is
epochs done plus the share of the current epoch implied by the time since the
log was last written (the trainer writes once per epoch) at the last pos/s.

`scripts/machine_status.py` (stdlib, read-only) builds it from log paths:
```bash
python3 scripts/machine_status.py --machine desktop \
  --gpu-log '~/rustduck-data/*.log' --datagen-log '~/rustduck-data/D*.log' \
  --disk ~/rustduck-data --print          # show the payload, post nothing
```
`--gpu-log` takes nnue-trainer logs (CPU, CUDA, Metal: same `train H=...` and
`epoch k ...` lines; a chain log's last stage wins), `--datagen-log` the
stderr of `rustduck datagen`; both take paths or globs, repeat, and use the
most recently modified matching log. A log untouched for `--gpu-idle`
(default 3 h) / `--datagen-idle` (30 min) is reported idle. Token: env
`MACHINE_TOKEN`, else `--token-file` (default `~/.config/rustduck/machine-token`);
`--url` overrides the endpoint. Not installed anywhere yet. To run it on the
desktop every 5 minutes:
```bash
TOKEN=$(openssl rand -hex 24)
ssh dokku@dev.duk.im config:set rustduck-dash MACHINE_TOKEN=$TOKEN   # restarts the app
mkdir -p ~/.config/rustduck && (umask 077; printf '%s\n' "$TOKEN" > ~/.config/rustduck/machine-token)
crontab -e   # */5 * * * * python3 ~/dev/rustduck/scripts/machine_status.py --machine desktop --gpu-log '...' --datagen-log '...' --disk ~/rustduck-data
```

Tests (no network): `python3 deploy/dashboard/test_status.py` (CI runner
grouping, the generation table, `build_status` end to end),
`python3 deploy/dashboard/test_machine.py` (push endpoint, auth, parsers) and
`python3 deploy/dashboard/test_lichess.py`.
