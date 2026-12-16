# Rustduck roadmap

Rustduck (called rustfish until 12 December 2026) is a no-dependency Rust chess engine. This file is the
current roadmap: where the engine stands, what is running, what comes next and the known problems. It is
kept short on purpose. The full dated working log up to 12 December 2026 (every result, decision and
incident, verbatim) is in [`docs/archive/plan-log-2026-12-12.md`](docs/archive/plan-log-2026-12-12.md).

How changes are tested and merged: [`docs/development.md`](docs/development.md). Net experiments:
[`docs/nnue-experiments.md`](docs/nnue-experiments.md). Raw results: `tests/*.jsonl`, `net/chain.json` and the
`queue-state` branch. Live state (current test, queue, results, strength chart) is on the dashboard,
**https://rustduck-dash.dev.duk.im**. Update this file whenever work starts, lands or is closed; add dated
detail to a new log file under `docs/archive/` rather than growing this one.

_Last updated: 2026-12-16 20:30 (UK)._

## Status

| | |
|---|---|
| Strength | **3677** (self-tested, CCRL Blitz scale; not an official CCRL rating) on 15 December, 95% interval 3663–3690, `738bc4c`. Previous post-revert baseline: 3676 [3662, 3690] on `06ff1b5`; the 1.0 release measured 3690 [3676, 3704] on `c4d4828`. All ladders used 440 games at 120+1 against 11 anchors. See `tests/ladder-log.jsonl`. |
| Targets | Places on the CCRL Blitz single-CPU list, compared with our self-tested CCRL-scale number (`scripts/ccrl-targets.json`): 3400 (reached 6 Nov), top 100 = 3506 (reached 13 Nov), **next 3700**, long term top 10 = 3751. |
| Net | H1536 on the gen 18 recipe (merged 12 Dec, STC +11.9, individual LTC unmeasured): (768 inputs x 16 mirrored king buckets -> 1536) x 2 -> pairwise head -> 8 output buckets. Trained on our own self-play plus Leela Chess Zero test80 data (ODbL; see `CREDITS.md`). |
| Search | PVS alpha-beta with aspiration windows, TT, null move, reverse futility, futility, LMP, LMR, ProbCut, singular extensions, IIR, SEE, history tables (quiet, capture, continuation, correction), cycle detection, Syzygy probing, Lazy SMP. Stacks 3a and 3b reverted on main on 13 Dec. |
| Against Clover 9.1 (benchmark only) | 15 Dec 10+0.1, 792 games: **−68.9 [−82.5, −55.5]** (W139 D359 L294, 40.2%), improved from −93.4 on 12 Dec; still a large gap. 60+0.6 remains −90.0 (13 Dec). 12 Dec: −45.9 at 200k reported nodes. [15 Dec depth comparison](docs/archive/clover-depth-gap-2026-12-15.md), 127 positions: 2.00× the reported nodes at depth 12, 2.43× at depth 16. At depth 12 the traced subset was 2.03× reported and 1.61× after removing our duplicate qsearch handoffs. |
| Compute | GitHub Actions plays every test game and the ladders; one desktop (Ryzen 9600X, GTX 1080 Ti) runs training and local tuning; a laptop is used occasionally. GPU time is not free: a net job runs only with a stated expected gain. |

## 15 December 2026 — post-ladder handoff

**Today's results (UK):**

- **Ladder on `738bc4c`:** 440 games, 120+1, 11 anchors: **3676.8 [3663.4, 3690.2]**, draw-aware 3681.1; +0.9 vs the 3675.9 post-revert baseline. Flat; **0 time losses**. The speed stack is not proven by this ladder — the CI includes +6–9 Elo. No regression. [Run](https://github.com/dukky/rustduck/actions/runs/49587132403).
- **Clover 9.1 peer match (10+0.1, UHO, 792 games):** **−68.9 [−82.5, −55.5]**, W139 D359 L294 (40.2%), vs −93.4 on 12 Dec — about +24.5 Elo better, but still ~69 behind Clover. [Run](https://github.com/dukky/rustduck/actions/runs/49585725744).
- **Local gateway tests:** 1+0.01 self-play, 1,000 games: **+35.9 ±14.6** (old engine had 4 timeouts) — fast-TC/self-play inflated. 10+0.1 stopped at 100 games: **+7.0 ±36.1** — direction consistent with ~+10, too few to prove. Bot paused for the matches and restarted. Don't use small fast self-play as Elo evidence.
- **SPSA `spsa-post10`:** round 31 complete, [round 32 queued](https://github.com/dukky/rustduck/actions/runs/49647540016) out of 40. Subsequent rounds auto-dispatch. [Round 29 screen](docs/archive/plan-log-2026-12-15.md#spsa-round-29-checkpoint-screen) found 13 changed usable settings. LMR alone enlarged both bench trees by 17–18%; the full bundle was +7.02% nodes at depth 13 and −2.73% at depth 15. Recheck the final artifact before choosing a match candidate.
- **Queue:** `fix-preroot-repetition-v2` (999399b) is running [LTC wave 3](https://github.com/dukky/rustduck/actions/runs/49640508746). `fix-endgame-correctness` and `fix-qs-stalemate-fast-r2` are pending in that order. `nmp-allnode` was rejected at +0.41 Elo [−3.26, 4.08] after 8,424 games.
- **Compute note (no purchase):** OVH VPS-3 2026 is 8 vCPU / 24 GB / 200 GB for £9.01/mo ex VAT (8 vCPU/24 GB; ~€19.99 elsewhere); mini-cluster 4–28 nodes discussed as the Incipit-style option. Hetzner GPU GEX45 is €214/mo + €209 one-time setup; auction has no GPUs. Not acted on.

[Full 15 December log](docs/archive/plan-log-2026-12-15.md).

## 16 December 2026 — post-1.0 SPSA result

- **Finished:** `spsa-post10` completed all 40 rounds on 16 Dec (run `49801242912`; 20+0.2, 12 shards x 20 iterations x 8 pairs, 40 rounds; 153,600 games). **Do not queue the full 32-parameter final point.** Final values are essentially the starting defaults: the biggest move was `LmrTableDiv` 1925 -> 1970 (+2.6% of its range), with `ThreatEscapeBonus` 8085 -> 8047 and most parameters below 1% of range; none near a bound. The zero-start history terms also stayed tiny (`FutilityHistMul` 0 -> -0.073, `LmpHistMul16` 0 -> -0.008, `SeeQuietHistMul` 0 -> +0.106).
- **Why it moved nothing:** the config used `combine=mean` with `total_iterations=800`. In `scripts/spsa.py`, mean advances only one chain's worth of iterations per round, so 40 rounds x 20 iterations = 800 effective updates, not the 12 x 20 x 40 = 9,600 implied by the commit message. The older `tune/spsa-params.json` note already warned that mean moved one chain's worth; the useful 9,600-iteration run used `combine=sum`. With 32 parameters and 8 pairs/iteration this was too little signal. This was a configuration error, not evidence that the defaults are optimal; only runner time was lost.
- **Next SPSA:** use `combine=sum` and set `total_iterations = shards x iterations x rounds` (e.g. 12 x 20 x 40 = 9,600), or explicitly multiply rounds by shards if keeping mean. Cut to ~10-16 high-impact parameters or one of the `tune/spsa-coupling-*.json` groups; keep 20+0.2 for transfer and validate any candidate at LTC. Add a pre-dispatch guard in `scripts/spsa.py`/`spsa.yml` checking `total_iterations` against `combine`, shards, iterations and rounds.

## 16 December 2026 — evening (queue results and next work)

- **Queue results:** `fix-preroot-repetition-v2` reached the cap at **+3.27 [−0.17, 6.70]** (9,576 LTC games, inconclusive); `fix-endgame-correctness` H0 at −0.77 [−5.00, 3.46] (4,968); `fix-qs-stalemate-fast-r2` H0 at −4.30 [−10.03, 1.42] (2,664). The queue was then empty.
- **Queued:** `correctness-stack:ltc` = the repetition fix + `aspiration-mate-window` (15e9a4e) + quiescence contact checks with the pin filter (da8bfa8), the correctness batch both held items were waiting for. Bench 186272; 88 tests, perft and selftest 200 pass.
- **SPSA guard (9e42e85):** the SPSA workflow's first round now runs `spsa.py check`, which refuses a dispatch whose rounds do not finish the schedule, and refuses `combine=mean` with several shards unless the params file sets `"allow_mean": true`.
- **Width calibration, done 22:13: 1/30 screens architecture.** 2,000 games each at 200k nodes: H1536 s1 vs H1024 s1 **+32.9 ± 8.7** (full scale at equal nodes: +32); H1536 s1 vs s2 **−4.0 ± 8.0** (seed noise). Loss agrees: width gap 0.000295 (val-g19) / 0.000251 (T80 March) vs seed gap 0.000030 / 0.000020. So a 1/30 arm (~27 GPU-min) plus val-g19/T80 loss plus 2,000 fixed-node games screens architecture changes; recipe changes (lambda) still need full scale. Next net work: material-banded experts at 1/30. Data: `/mnt/e/rd-width-1215.TuBvl3` (`summary.log`, `valeval.txt`).
- **Multi-ProbCut screen (desktop, after the width games):** `mpc-trials` (a0276bd, bench identical) runs enabled trials cheapest first. Four arms vs the same binary with trials off, 2,000 games each at 200k nodes: dummy control, wide-shallow (margin 300, reduction 5, depth ≥ 8), accurate-deep (170, 2, ≥ 10), both. Pass ≥ +8 and above the control → set defaults and queue `ltc`; otherwise close. `/mnt/e/rd-mpc-1216/summary.log`.
- **Queued next:** `node-count-once-v2:nonreg` (bench 186266 -> 148168): quiescence no longer counts a position negamax handed over; fixed-depth PV, scores and best moves match main. Fixed-node budgets after it search ~20% more real positions.
- **Fresh validation set, done 21:34:** `val-g19` (1,051,838 positions, main 6c9db3d, seeds 2102 + 2103); `val-current.bin` now points at it (it had still pointed at the 13 Nov `valL1008`). Report it alongside `val-t80-mar.bin`, separately (rule and provenance in `docs/nnue-experiments.md`). `netloop.py` takes one val file; add the second when the next net job needs it.
- **Next SPSA, drafted, not dispatched:** `tune/spsa-latequiet.json`: 12 late-quiet and LMR parameters (FutilityMarginD1, LmpLimitD1-3, the three history multipliers, SeeQuietMargin, LmrTableDiv/Base, LmrHistMul1024, LmrChildEvalMargin), combine=sum, 4,800 iterations over 20 rounds, 20+0.2, Hash 16 (as post10). `spsa.py check` passes. Dispatch when the LTC lane can spare runners or on the owner's go. FutilityMarginD2 is dead (only `uci.rs` sets it): remove it in a later cleanup.
- **Material experts (`kb16m-e4`), started 22:37:** owner go 16 Dec. Trainer layout on `nnue-experts-ft` (2b1ba78 = the production trainer `trainer-ft-step` + the layout); engine layout on `nnue-experts` (77fdfc7, not active on main; bench and both eval hashes identical). With main's net tiled into all four bands the E4 engine searches the identical tree (bench 186266); laptop NPS about -2% (rough). GPU: two 1/30 arms (seeds 1, 2) from the same one-bucket init as the width arms. Then on the desktop CPU, after the Multi-ProbCut screen: an 8-round pinned NPS A/B, and e4 s1/s2 vs H1536 s1/s2, 2,000 games each at 200k nodes, both sides on the same engine commit. Pass = clearly above the seed noise (±8) and a time-equal estimate (node Elo minus NPS cost) that stays positive; then a full-scale experts net (~22 h GPU) needs its own go. `/mnt/e/rd-experts-1216/summary.log`.
- **Trainer on main:** the production trainer (`trainer-ft-step`: `--wdl-skip`, `--ft-clip`, `--ft-step`) was never merged; every net since 6 Dec was trained from that branch. Reviewed and queued as `speedup` on 16 Dec.
- **Desktop disk:** WSL root was at 17 GB; moved `~/agent-runs/cpu-head` and `labels` to `/mnt/e/agent-runs-archive` (symlinks left), now 24 GB free.

## Priorities through the next release

| Window | Work and decision |
|---|---|
| 16–18 Dec | Let the repetition, endgame and stalemate gates run in the queue. The next qualifying merge also triggers a ladder. `spsa-post10` finished on 16 Dec: see the 16 December note above; do not queue its full 32-parameter point. Drop unused `FutilityMarginD2` and check whether `LmpHistMul16` changes decisions before any future group tune. Put one candidate through the existing game gate. The fastest work in parallel is offline replay while the current games use CI. |
| 21–27 Dec | Keep the current H1536 net fixed for search. The tested late-quiet rules reached little work at a useful cutoff rate. Singular verification used 8.11% and 10.88% of nodes at the two replay budgets, but work before eventual refutations covered only 1.00% and 1.59%. Previous-refutation and child-TT hints reached at most 0.43% and 0.06% respectively. Leave both ordering hints and verdict reuse parked. Take a new measured search candidate through its existing gate, then use a same-build long-time-control Clover match to reassess the gap. Review CI time per decision and total concurrent shard use before scheduling another SPSA. [Search results](docs/archive/plan-log-2026-12-15.md#refutation-order-in-singular-verification), [testing proposal](docs/search-testing-throughput-2026-12-14.md). |
| In parallel | The 1/30-scale width run started at 21:24 UK on 15 Dec. H1024 seed 1 exported at 21:44 and passed a loaded-net UCI smoke test alongside the archived H1536 seed 1 reference. H1536 seed 2 is training. Both frozen engines use the same search sources. Verify the seed-repeat export and play paired fixed-node games against the shared reference when a test slot is available. Prepare a fresh held-out set before using validation loss for selection. A repeatable width signal above the same-recipe seed variation would justify using the proxy for architecture experiments. |
| Through 3700 and beyond | Measure each accepted search batch at the existing long controls and repeat the Clover benchmark on the same build when the batch is ready. Use a comparable 120+1 ladder to judge the 3700 release milestone and add comparable games if the first estimate still straddles it. Add stronger anchors before about 3720. The longer target is single-threaded CCRL Blitz top 10 (3751 on the current target list), with multi-thread strength after the single-thread programme slows. |

### Priorities from the NNUE and search feature review

| Priority | Follow-up |
|---|---|
| Current | Finish the queued checks, SPSA and width calibration. Continue measuring search work before changing pruning or extensions. Rustduck already implements the core search, the main clock controls, and the NNUE progression through sparse, permuted multilayer inference. |
| Small work alongside the current plan | Record the exact trainer and options for production and proxy nets. WDL-skip 4 is part of the shipped recipe, while that option and lambda scheduling live on the trainer recipe branch. Refresh the held-out set before making a new selection from validation loss. |
| After width calibration | Audit piece-count and WDL coverage from existing data first. If that identifies a gap, screen one matched UHO-seeded self-play or filtering arm against the current random-start data at equal sample and compute budgets. Treat random per-FEN skipping as a separate experiment from buffered shuffling and stream stride. |
| Conditional | Reopen dynamic WDL, stronger labels, relabeling or adversarial self-play with a specific data or teacher hypothesis. Prior lambda schedules had no clear gain and the 20k-node relabel pilot was costly. Profile the floating-point tail before an integer-head experiment. Consider dual activations, pawn-pawn features, or cheaper threat inputs only with a timed cost target and a controlled training comparison. King-plane merging and a data-format or OpenBench migration have low priority. |
| Parked search variants | The current engine has single singular extensions, multicut, negative extensions and one-move continuation history. The tested double-extension and follow-up-history variants lost, and qsearch delta pruning lost its game test. The history terms for futility, LMP and quiet SEE are available at zero by default and are covered by SPSA. Revisit these only with new evidence. |

### CPU-efficient options from the 16 Dec eval-only session

Full designs: [docs/research-2026-12-16-cpu-options.md](docs/research-2026-12-16-cpu-options.md). Baseline measured that day (main net H1536 i8x4, 1 thread, CCRL Blitz 1CPU anchors): raw 1-ply value only ~400 Elo (MLE 364, 95% CI 302-425), depth-1 + qsearch 2204 (2122-2282), full engine 3677 — search is worth ~+3300 Elo, so these options are CPU-cheap search or near-zero-cost net capacity. What I would actually try, in order:

1. **Material-banded input experts (MoE-NNUE)** — main bet, after the width calibration. Split the feature transformer's 768-input block into 4 expert tables by total piece count (`[band][kb][768][H]`), one band active per evaluation; Triumviratus's 8.0/8.1 (material input experts, +27.3 ± 8.3 and +10.3 ± 4.3 Elo) took their engine to 3796, #1 single-CPU. Expect +10-25 Elo for ≤2% NPS. Needs a trainer `--experts` mode (warm start from main, band masks) plus an engine band index and refresh-rate instrumentation; watch NPS, i8x4 RAM (~75 MB vs ~19 MB at H1536) and the 100 MB GitHub file limit (4-expert H1536 is ~154 MB as an i16 file → i8x4-on-disk or H1024 first). Gate as a new-shape net (`stc`). Follow-ons only after it lands: per-band corrections/margins, per-side routing, passed-pawns block.
2. **Multi-ProbCut** — one cheap search branch (Othello/shogi precedent): several (depth, margin) pairs and per-phase margins, fixed-node screen against a dummy control, then `stc`. Kill without a fixed-node hit.
3. **df-pn mate solver** — shogi-standard exact oracle; `go mate N` command + mate-suite benchmark first, root wiring only if it beats the current mate search; then STC/LTC.
4. **One-afternoon anti-PV tests** — MTD(f) driver over the existing TT, enhanced transposition cutoffs (ETC), PV-free internals; separate branches, keep only if ≥1% at STC.
5. **Tiny policy head + cousin engine** — research lane, not a strength bet yet: hard best-move labels from the engine at low nodes (pool records lack the move played), ~0.25M-param policy MLP; root-only prior in Rustduck (one STC branch, kill if no gain) and a searchless/policy-only baseline plus a batched Gumbel-MCTS cousin (16-lane AVX-512; must beat 2204 by +300-500 at ~5k sims/move or it is an exhibit).

Not trying now: dense 5-20 GB nets (memory bandwidth, training state, ~2300-2600 internal ceiling), full best-first/PNS search, learned gates beyond fixed material bands, retrieval/comparator/SAT/plan search, LUT nets for the main eval, bandit root.

Cross-game background (shogi NNUE and df-pn mate solvers, Go/KataGo low-visit MCTS tricks, Arimaa SHARP, Othello EDAX/MPC, checkers/Connect4/Gomoku solvers, Xiangqi Pikafish) and the extra small ideas it suggests (NNUE state-feature block, threat-space VCF/VCT tool, tablebase probe check): [docs/research-2026-12-16-cross-game-cpu.md](docs/research-2026-12-16-cross-game-cpu.md).

## Audit follow-up, 13–15 December

[Full findings, reproductions and validation](docs/audit-2026-12-13.md). Rank fixes and experiments together by expected benefit per compute and agent hour. Prefer demonstrated correctness and speed improvements on common paths over speculative tuning. Keep the shipped net fixed for this search cycle.

| When | Work |
|---|---|
| Next session, first | Read the audit's "Second review" section: proposed ordering, and an owner decision on sending search changes straight to LTC (or a wider STC margin). |
| [Search throughput proposal](docs/search-testing-throughput-2026-12-14.md) | **To review, not adopted.** Add a desktop discovery tier (multi-arm screens, reject-only), an effect-size gate (+5 before queue; small changes via SPSA/stack) and a total runner cap that includes SPSA. Keep the STC/LTC acceptance rules. Open questions for the owner are in the note. |
| Merged 14 Dec | `speed-lmp-skip-quiets` (6e3cb88) skips ordering remaining ordinary quiets once the fixed move-count limit applies. +2.30% NPS over 42 confirmation pairs at depth 13 and +2.51% over 16 pairs at depth 15. Both bench counts and both evaluation hashes match. No Elo estimate. |
| [Match build cross-check](docs/archive/speed-2026-12-14.md#match-build-cross-check) | Same LMP change, v3 independent confirmation +1.85% over 64 pairs (approximate 95% interval +0.55% to +3.17%). The v3 profile puts NNUE at 45–48% and move picker construction plus selection at about 7%. |
| [Exact speed sweep](docs/archive/exact-2026-12-14.md) | `speed-dec14-exact` (56ad70d) +2.95% on 48 alternating depth-13 pairs and +3.22% on 16 depth-15 pairs, x86-64-v3. Both bench and eval signatures and 192 fixed-node searches matched. Repeat +2.83%, forced AVX2 +1.85%. [Branch CI passed](https://github.com/dukky/rustduck/actions/runs/49379968079). [Speed queue request](https://github.com/dukky/rustduck/actions/runs/49393060225) merged at 21:13 UK as 5d8625b. |
| [NNUE layout](docs/archive/pair-layout-2026-12-14.md) | `speed-pair-layout` (1f13245) groups co-active pairs at load time. Warm depth 13 +2.30% [0.10, 4.55] across 8 blocks, fresh +1.53%, depth 15 +2.78%. Both signatures and all 254 fixed-node comparisons matched. Net file unchanged. [Speed queue](https://github.com/dukky/rustduck/actions/runs/49396030769) merged 1f13245 at 21:24 UK. |
| [Exact speed checks, 15 Dec](docs/archive/speed-2026-12-15.md) | The castling, eval-divisor and leaper trials did not confirm a standalone gain on packed main. The aligned-slider guard screened at +2.16%, then repeated at +1.41% at depth 13 and +2.10% at depth 15. Across 127 positions with reversed orders it was +0.66% [−0.82, +2.17] with identical traces. Hold off queue. Packed moves and NNUE broadcast passed the targeted review and dual-SIMD checks. |
| Quiet-history reads | `speed-skip-unused-quiet-history` (b992e7c) skips rereading move history when LMR and history pruning cannot use it. Matches all three bench counts, both eval hashes and default and nondefault search traces. Two native x86 screens during GPU training showed no repeatable speed gain. Hold off queue. [Timing and controls](docs/archive/plan-log-2026-12-15.md#skipping-unused-quiet-history-reads). |
| [Capture-only speed screen](docs/archive/speed-2026-12-14.md#capture-only-move-picker-and-uci-checks) | Closed. At depth 13, single capture −1.52%, reuse check state −0.76%, combined −2.87%, duplicate champion +0.37%. Six warmed blocks and 24 pairs per arm. |
| Closed after measurement | [165 pairs and methodology](docs/archive/speed-2026-12-14.md) against 589fba9 using `tools/speed-checks` (4fb081d). Depth-13 repeats, 24 pairs each, were below the 2% threshold. Handoff (7ed91b7) +0.20%, exchange cutoffs (e670a72) +0.26%, losing captures (8fda50b) +1.39%. Hold all three off queue. |
| UCI node totals | `fix-final-node-reporting` (a0e4710) reports completed and unfinished search work without adding a depth, and unwinds stopped searches without retries. Desktop x86-64-v3 hit 126/126 single-thread limits exactly; SMP reported its batched overshoot. Perft, selftest, all three benches and both eval hashes matched. [Merged](https://github.com/dukky/rustduck/actions/runs/49622887951) as dcacb31 at 19:11 UK on 15 Dec. Review `node-count-once` separately when no fixed-node tune is running. |
| Before the next speedup or replay | Queue maintainer to require HCE and NNUE hashes, counts and a successful process. Current parser reads only HCE. Independently verify both until fixed. |
| Before the next tune or test-policy change | Exclude unused FutilityMarginD2 and check LmpHistMul16 actually changes decisions. Five short search winners gave four inconclusive and one negative long check. Calibrate caps, account for verification cost, have the queue maintainer require complete shards and a minimum pair count before a verdict, pin ladder settings and check opening overlap. |
| CI results, 14–15 Dec | `lmp-deeper` +1.84 [0.30, 3.38] after 52,416 games, inconclusive at cap, no merge. `lmr-root-close` −4.28 over 6,336, H0. `lmr-root-pv` −0.80 [−3.45, 1.86] after 17,856 games, H0. `nmp-allnode` +0.41 [−3.26, 4.08] after 8,424 games, H0. |
| [Quiet scoring measured](docs/archive/quiet-work-2026-12-14.md#three-way-check-14-december) | 43.5% of scores never reach quiet selection. `search-defer-quiets` (5a648b6) repeated at −1.50% on v3 and +0.53% (uncertain) on M3. Splitting the move list alone cost 3.16% on v3. Park until the extra pass can be avoided. |
| Speed triage, 14 Dec | `speed-nnz16` (1329355) AVX-512 index compression matched both benches and hashes, 82 tests passed. −0.22% mean NPS over 16 alternating v3 depth-13 pairs under game load. Too noisy to resolve small effects, no case for more compute. |
| Horizon stalemate | `fix-qs-stalemate-fast-r2` (49d8226) reapplies the earlier fix to current `main`. A pawn or king move can prove that play continues before full move generation. Depth-one HCE now chooses `c7c8r` in the regression. All 87 release tests, perft 8/8, selftest 300, default and deeper bench counts and both eval hashes passed. Submitted to LTC at 60+0.6, [0, 5]. [Branch CI](https://github.com/dukky/rustduck/actions/runs/49648050438), [earlier timing study](docs/archive/speed-2026-12-14.md#cost-of-checking-horizon-stalemate). |
| Contact checks in quiescence | `research/qs-contact-checks` (da8bfa8) finds `Qg7#` in the audit fixture from both a cold table and a stored TT move. Allowing all SEE-negative contact checks grew the depth-13 and depth-15 trees by 19.13% and 20.70%. With the pin filter the changes are +0.013% and −1.15%. Perft, selftest, 87 release tests and both eval hashes passed. X86 timings showed no clear throughput effect. The 79-position replay changed two root moves, with mixed evidence at deeper budgets. Hold for a future correctness batch or a broader set of confirmed misses. [Timing and replay](docs/archive/plan-log-2026-12-15.md#contact-checks-in-quiescence). |
| [Clover follow-up, 15 Dec](docs/archive/clover-depth-gap-2026-12-15.md) | Shallow late quiets account for 27.94% of counted nodes with nested overlap removed. The eval-gap shadow rule covers 1.53% and misses 585 cutoffs. A sibling capture hint could save only 174 of 12.6M nodes in its trace. Close both rules without games. |
| Root diagnostics | [Matched trace and replays](docs/archive/root-signal-2026-12-14.md) on `research/root-signal` (36628ff). The 30 cp rule covers 18,449/39,173 reduced moves and 35/37 alpha raises. Full depth recovered two challenges in 1,760 replays, both from one position. The full game test rejected the change. No further margin sweep. |
| Rare search cases | `aspiration-mate-window` (15e9a4e) opens the failed side on a mate bound. The audit KQK example had 484 failed windows. Depth 7 now takes 10,361 vs 14,225 nodes with the same mate in three. This and the stop fix passed CI. Both standard benches and both eval hashes match. Hold for a correctness batch with a GitHub strength test. No general speed estimate. |
| Pre-root repetition | `fix-preroot-repetition-v2` (999399b) was rebased after the queue conflict and restored to LTC. Release tests, perft, selftest and both eval hashes passed. Direct and upcoming checks respect pre-root history and null boundaries. The KQK fixture scores mate −2 on occurrence two and draw on three. Default bench unchanged, bench 15 changed from 3,717,062 to 3,764,854. |
| Endgame correctness | `fix-endgame-correctness` (bd19410) restores legal two-knight mates, rechecks cached mates outside the fifty-move horizon, and handles unavailable Syzygy DTZ tables and the root probe limit. The mate regressions passed, along with 4,986 nonterminal Syzygy oracle positions within tolerance. Real files covered complete tables and missing, invalid, or misnamed DTZ, plus probe limit zero. [Branch CI passed](https://github.com/dukky/rustduck/actions/runs/49626344120). Desktop x86 matched main on perft, selftest, all three bench counts and both eval hashes. Across 16 alternating timing pairs the candidate was +1.35% NPS, and the duplicate baseline was +0.40% over 16 pairs. The control-adjusted estimate was +0.94% (approximate 95% interval −4.99% to +7.24% from four blocks). The short check cannot resolve a small cost. Regular LTC gate at 60+0.6, [0, 5], with tablebases disabled. The partial-file behaviour is covered by the targeted tests. |
| Before data or trainer use | Check held-out identities, atomic saves, resume and worker failure handling. Avoid shuffle --consume until write verification. Test CUDA fallback offsets and CPU tile isolation. Refresh embed fixtures and record the selected epoch. |
| UCI correctness | `fix-uci-search-constraints` (6591c75) honors searchmoves before book selection, preserves the TT for unrestricted analysis, and ends infinite search on quit or EOF. Both new tests passed on x86 and Apple Silicon. Standard bench and both eval signatures matched. [Merged](https://github.com/dukky/rustduck/actions/runs/49402415240) on 14 Dec as e5b91f0. |
| Local validation | `fix-local-validation` (b54601c) bounds bench reads, fails on EOF, and verifies perft, selftest and UCI output. Failure-injection tests and the full smoke command passed. Merged on 14 Dec as 0b454ed. Gauntlet colour, adjudication and runner concurrency remain separate. |

**Evidence correction.** H1536 scored +11.90 STC against `06b2e6f`. The +33.34 LTC result compared `ecd68ce` with `81d45b8` and also included g18, history coupling and stack 1. Use the isolated STC result for proxy calibration.

## Release: Rustduck 1.0 (Sunday 13 December 2026)

Owner decision 11 Dec: first public release this weekend, at whatever strength main reaches.

- [x] Rename to Rustduck (crate, binary, UCI id, repository `dukky/rustduck`, docs, scripts; 12 Dec).
- [x] Tuning options hidden in default builds (`--features tune` shows them).
- [x] Public-facing cleanup: README, this roadmap, dashboard (new URL https://rustduck-dash.dev.duk.im).
- [x] Last release-candidate tests decided: H1536 i8x4 net merged 12 Dec 21:14 (STC +6.5).
- [x] Code freeze: engine final at `c4d4828` (3c rejected 13 Dec 00:02); the 3a/3b LTC verifies still run and can only lead to a revert in 1.0.1.
- [x] Release-candidate ladder on CI (~1 h 05 min): queued at the front for tonight, right after the i8x4 STC, on main as it then stands (time management `TmBasePct` 107, Hash 256 default, i8x4 if it merges); its self-tested CCRL-scale number is the published one. Tuned stack 3c ran after it and was rejected (13 Dec 00:02: -2.64 [-6.02, +0.75], 10,944 games), so **3690 [3676, 3704] on `c4d4828` is the 1.0 number** (everything merged since is docs/CI only; bench 177847).
- [x] Merged as one squashed commit `7599a18` (13 Dec 00:15, speedup lane, bench identical): `release-docs` (up to date with main at 22:50 12 Dec: provenance 4r i8x4 net, 4s TM x1.07, 4t Hash 256; release notes and README say Hash 256 and the 3690 ladder; still to do at the cut: 3c's item if it merges, the RC placeholders, version 1.0.0) (provenance review refresh, `docs/release-notes-1.0.md`): add everything merged since 11 Dec to the provenance review (H1536, stacks 3a/3b, FtStore i10, 512-bit head L1, 32 MB eval cache, plus i8x4 if it merges), fill in the ladder number and the bench signature, label strength as self-tested CCRL-scale (not an official CCRL rating), `Cargo.toml` version 1.0.0.
- [x] Tagged `v1.0` on `7599a18` (13 Dec 00:16); release run 49044716055 builds the binaries and drafts the release for the owner to publish. Earlier: `release.yml` builds the binaries (second dry run on `2b4f3c9` with the i8x4 net, run 49035811824: all 7 builds pass UCI/perft/bench; first dry run 12 Dec 17:00, run 49001334013: all 7 builds pass UCI/perft/bench; a v4 build is only +0.5 to +2.5% over v3 on 6 AVX-512 runners (median ~+0.7%), so no v4 download).
- [x] Testers section in README + release notes (merged in `7599a18`; Hash default now 256): ratings measured single-threaded (Threads=1); Lazy SMP up to 32 threads (4T +80 vs 1T, self-play STC; 8T unmeasured); Hash up to 2048 MB (checked 12 Dec: 2048 MB allocates in 0.1-0.5 s, clears in ~0.1 s; Hash 256 vs 64 match on the desktop); x86-64-v3 for CPUs since 2013, v2 fallback (SIMD is picked at run time either way); Windows large pages not used yet.
- [x] Lichess bot redeployed 12 Dec 17:12: main ec6f51d + the Black book fix (bot-only branch `bot-deploy-1212`, never on main). Redeploy again on the 1.0 tag.
- [x] Published "Rustduck 1.0" (owner, 13 Dec).
- [ ] Lichess bot redeploy on `v1.0` (Black book fix rebased onto the tag; owner's go).
- [ ] talkchess/CCRL submission (owner; `docs/ccrl-submission.md`).
- Measured 12 Dec (desktop, self-play): Hash 256 vs 64 at 30+0.3 -13 +-17 (320 games): no difference, nothing breaks at large sizes. 8 threads vs 1 at 5+0.05 (40 games each, quick look): Rustduck +179 +-38, Clover 9.1 +127 +-40 (its CCRL 8CPU entry is +45 over 1CPU; engines near 3677 gain a median +42 on CCRL, IQR 36-52). Estimate for a CCRL 8CPU entry: about +45 to +65 (~3720-3740). Longer runs (2 h each at 10+0.1) to do when the desktop is free.
- Next release (owner 13 Dec: no quick 1.0.1; release again at the next major milestone, e.g. 3700). Candidates: Windows large pages (try VirtualAlloc MEM_LARGE_PAGES, fall back silently; Linux huge pages measured +4-6% NPS); full UCI search output (owner 13 Dec: listed as a 1.0 limitation): PV from a TT walk on a board copy after each depth, `nps`, `hashfull` from a 1000-entry sample, optionally `seldepth` (one max per node; bench-identical, merge as a speedup). **Tuned stacks 3a and 3b reverted on main 13 Dec (`e8b2170`, bench 186266):** 3a failed its LTC verify (13 Dec 04:15: -6.29 [-11.16, -1.43], 4,968 games); 3b ended at the cap at +0.11 [-3.37, +3.59] (9,576 games), which the cap rule reverts, then retest its two halves separately at LTC (the singular group, `SeMarginPerDepth16` 32 -> 40 and `SeTtDepthSlack` 3 -> 2, is the likely culprit: fewer singular extensions lost -18.5 at LTC in November). Expected ladder effect of the revert ~+2-3 (self-play transfers at 0.3-0.5x), below a ladder's resolution; 1.0's 3690 stays the honest number for what shipped.
- Open owner decisions: the Lichess bot's Dokku app name (`rustfish-bot`, server-side only; the Lichess account is already `rustduck`); when to drop the old dashboard URL alias.

**Morning of 13 Dec (owner):** (1) review and publish the draft release "Rustduck 1.0" (Releases page; 7 binaries + SHA256SUMS, all bench 177847; text = `docs/release-notes-1.0.md` + the build table); (2) decide the Lichess bot redeploy on `v1.0` (rebase the Black book fix from `bot-deploy-1212` onto the tag, push to Dokku `rustfish-bot`); (3) the talkchess/CCRL submission (`docs/ccrl-submission.md`). Desktop shut down 13 Dec 00:19; on restart check the E: drive in WSL (it dropped out on 12 Dec: Windows saw it, WSL got "No such device"). Queue: LTC verifies of 3a and 3b continue; a failed verify means a revert in 1.0.1.

## Earlier running notes (13 Dec evening)

**13 Dec afternoon (post-1.0):** tuned stacks 3a/3b reverted on main (`e8b2170`). **CI: post-1.0 SPSA** (`tune/spsa-post10.json`, run 49126680875: 32 search params from main's defaults at 20+0.2, 12 shards x 20 iterations x 8 pairs, 40 rounds, mean; ~2.8 days, expected Wed 16 Dec): retunes the 3a/3b margins at a time control that should transfer to LTC and covers search-order items 1 (history-aware futility/LMP/SEE, from off) and 5 (aspiration, NMP). Result is a candidate: round the values, STC [0, 3] then LTC verify. Plus a post-revert baseline ladder (queue). **Desktop:** proxy representativeness study (`~/agent-runs/proxystudy`, 1/100 and 1/30 of the production final stage, lambda 0.1 vs 0.5 known answer), then the bullet vs ours quality test; after that the desktop goes back to the owner (net training paused). Also on CI: Clover 9.1 rematch at 60+0.6 (peer-match run 49132428525, 600 games; plan item 7: does the -93 at 10+0.1 shrink with time?).

**Unattended queue handoff for Wed 16 Dec evening. On Wednesday, read CI first: the queue (`origin/queue-state`, `queue.json`) runs itself; on 14 Dec `qs-delta-eval` was rejected (−2.60 Elo over 10,944 games), `lmp-deeper` was inconclusive, `lmr-root-close` rejected and `lmr-root-pv` rejected on 15 Dec. `nmp-allnode` rejected at LTC. The rebased repetition fix and SPSA round 30 of 40 were active Tuesday evening. Desktop returned to the owner after the additional approved layout checks. Owner, 13 Dec: when no net is training, the desktop GPU may run short proxy jobs (about 20 min to 1 h each) without asking; the point of the proxy is a 20-60 min check instead of a ~22 h net. Clover 9.1 at 60+0.6 (run 49132428525): -90.0 (W74 L226 D300, 600 games) vs -93 at 10+0.1, so the gap does not shrink with time: weight post-1.0 search work to depth scaling as well as the shallow tree.**

**Handoff 13 Dec (weekly usage limit near; next session starts here, in this order, cheapest first):**
0. **Before anything else, read "Second review" at the end of `docs/audit-2026-12-13.md`** (proposed audit ordering; an owner decision on the search-testing lane). When rounding `spsa-post10`, ignore `FutilityMarginD2`: search never reads it.
1. **CI results to read (no agent work to produce):** baseline ladder (post-revert number for `docs/releases.json`-style comparisons), Clover 60+0.6 (if the gap shrinks well below -93, weight post-1.0 work to the shallow tree; if not, depth scaling too), SPSA `spsa-post10` (~Wed 16 Dec: `python3 scripts/spsa.py show` on the artifact, round, put the values in `SearchParams::default()` + `uci` lines, `Bench:` trailer, queue as `stcm`; then LTC verify by the queue).
2. **Proxy study verdict:** 1/100 FAILED the known answer (lambda 0.1 +12.5 +/- 22 vs -26.6 at full scale; val loss also ranked it wrong). 1/30 result ~18:15 13 Dec in `~/agent-runs/proxystudy/summary.log`. Pass = lambda 0.1 clearly loses: then 1/30 (~30 GPU-min per arm) is the recipe screen. Fail: one 1/10 try only if the owner frees the desktop, else write it up as closed ("take the L"). **1/30 result: lambda 0.1 vs 0.5 0.0 +/- 15.8 (560 games; the early -29.7 at 94 games was noise) vs -26.6 at full scale: 1/30 cannot see lambda.** Not closed: lambda is a training-length question (its harm needs data to show); architecture-class changes (width, threat inputs) and seed noise at 1/30 are untested. Next proxy step: at 1/30, H1536 vs H1024 (known +12 STC; stand-in for threat inputs) plus a same-recipe noise pair; if width shows and lambda doesn't, the rule is '1/30 screens architecture, not training recipes'. 1/10 lambda arms chained on the desktop 13 Dec evening. **Then, if a scale holds, next is a proxy calibration suite (owner goal: net questions answered in minutes to hours, an order of magnitude or two less compute):** replay 5-6 recipe pairs whose full-scale Elo we already know (lambda 0.1, WDL-skip, 12 vs 8 epochs, g17/g18-style data changes, i8x4 rounding) at 1/30 with 2 seeds per arm (seed noise at 1/30 still unmeasured), and require rank agreement with full scale plus effects >= 2x seed noise. Play the games on CI with fixed nodes (`ci.py sprt <net-branch> --nodes 200000`, hardware-independent), so the desktop GPU only trains (~27 min per arm). CPU training stays for small nets only (from-scratch small nets failed as proxies); measure H1536 CPU throughput before ruling it in or out.
3. **Bullet vs our trainer quality** (`~/agent-runs/bullet-bench/quality.txt`, ~19:00 13 Dec): decides whether a trainer switch is worth anything; no action if ours is level.
4. **Search items 2-4 (late-quiet pruning, root/PV reductions, qsearch delta in eval units):** cheapest path per agent-hour is one branch per idea with the new behaviour behind a default-off tunable (bench-identical), then queue `stcm` with the knob set; CI does the rest. Write all three in one short session and queue them back to back so the queue is never idle.
5. **Owner decisions:** merge `cpu-head-gemm` (CPU trainer head speedup, speedup lane); TCEC entry (ask in the TCEC Discord whether Lc0 T80 training data is acceptable, as for Stockfish; fallback a self-play-only net, cost to be measured), CEGT / Graham Banks / Ipman AI list requests; official ratings go in `docs/releases.json` (dashboard Releases card).
6. **Queue (14 Dec, see results above):** read the live queue before changing priorities. The root-PV reduction test rejected reducing moves 2–4 one ply less near the root. The all-node null-move test also rejected. The rebased repetition fix is now running.
7. **Desktop (13 Dec evening): done and handed back to the owner at 18:10.** IronRook 1.2.0 gauge (`~/agent-runs/ironrook/`): at 200k nodes we are -77.7 +/- 15.5 (600 games); at 10+0.1 we are +12.8 +/- 14.8 (600 games). The timed interval includes zero. Whole-engine games cannot isolate the net. [IronRook review](docs/ironrook-2026-12-14.md) — audit effective data diversity and prior exposure before considering a matched continuation study. No GPU job scheduled. Bullet quality test (same 250M positions, 4 epochs, val200k): ours 0.02661 float at e4 (best 0.02565 at e1), bullet 0.02691, so bullet is no better than our trainer; both overfit after epoch 1. The 1/10 lambda proxy arm was stopped unfinished at the owner's request, so the 1/10 scale is still open. Results are in `~/agent-runs/proxystudy/summary.log`.
8. **Releases:** 1.0 threads on talkchess and the CCRL forum (CCRL Public) have no replies yet; 35 downloads on day one (24 Windows). Official ratings go in `docs/releases.json` (dashboard). Venues: TCEC (ask about Lc0 T80 data first), ICGA (check it still runs), CEGT, Graham Banks, Ipman's AI-engines list.
9. **Contribution candidates (check before claiming anything):** proxy calibration method (if a scale holds), CUDA trainer vs bullet (13 Dec: 1.6-1.9x speed and 0.0266 vs 0.0269 val loss on the 1080 Ti, not yet a claim: Pascal has no tensor cores or fast fp16 and bullet targets modern GPUs, configs were not matched (factoriser, optimiser, schedule), one seed, loss not Elo. Needs: a modern GPU rerun, matched configs, 2 seeds, a fixed-node games check of both nets on CI. Free first step: ask bullet's community whether slow Pascal numbers are known; any contribution would be the specific finding as an issue/PR, not a switch), i8x4 FT storage (prior-art check), CPU trainer head speed-up, published negative results.

| Resource | Doing | Next |
|---|---|---|
| CI | `correctness-stack:ltc` queued; a main-vs-1.0 self SPRT running (dispatched 18:30). | Multi-ProbCut at LTC if its desktop screen passes; a properly configured SPSA (sum) on a small group after that. |
| Desktop GPU | Material-experts 1/30 arms (two seeds, from 22:37). | Experts games decide whether a full-scale experts net is worth ~22 h. |
| Desktop CPU | Multi-ProbCut screen (from 22:14, ~4-5 h), then experts NPS A/B and 2 x 2,000 experts games (~2 h). | Read `rd-mpc-1216` and `rd-experts-1216` summaries. |
| Laptop | Short bursts for builds, correctness checks and games (owner, 14 Dec). | Use x86 for speed work. |

## Results of 11-12 December (compact; details in the archive log)

- **Merged:** H1536 i8x4-grid net (QAT, STC +6.5 [2.1, 10.9], 6336 games; +9.6% NPS on Zen 5), time management base allocation x1.07 (`TmBasePct`, LTC +5.5 [1.4, 9.5], 6120 games), Hash default 64 -> 256 MB (CCRL's default; bench identical), g18 net (STC +6.0), search coupling history (+2.6 STC, LTC +1.2 inconclusive, kept), tuned stack 1 (+5.2), H1536 net (STC +11.9, individual LTC unmeasured), tuned stack 3a (+4.8), tuned stack 3b (+2.6), i8 FT storage path (non-regression), FtStore i10 (exact, Zen 5), 512-bit VNNI head L1 (exact, +3.9% Zen 5), eval cache 8 -> 32 MB (exact).
- **Ladders (self-tested CCRL-scale):** 11 Dec 3663 [3648, 3678] (first ladder with the time control scaled to CCRL's reference machine; new baseline); 12 Dec 3677 [3662, 3692] with H1536; 12 Dec evening 3690 [3676, 3704] on `c4d4828` (+ i8x4 net, TM x1.07, Hash 256): release-candidate number unless 3c merges.
- **Rejected or closed:** tuned stack 3c (STC -2.6, 13 Dec); tuned stack 2 (STC -3.7); g21 net (12 epochs; +2.6, not passed); g17 net (+0.5); i8x4-rounded g18 (-6.4: rounding costs at H1024); FT clip for i8 (costs ~1% val); `bot-time-fix` (low-clock caps cost strength; redesign later).
- **Research closed under pre-set kill criteria:** H512 distillation (no faster than H1024 in the engine); learned LMR safety rule (1.7% precision); learned time management (+2.8% vs a 10% bar); eval-uncertainty-scaled margins (error only weakly predictable, Spearman ~0.3); drift-position suite as a screen (does not predict SPRT results; kept as a diagnostic). Lesson repeated: fixed-node move-choice screens cannot resolve small search changes; games are the screen.
- **Diagnosis:** node map: the gap to Clover is a fixed ~2x node cost in the shallow tree (depth <= 8), not deep branching; Elo per node doubling is the same for both engines. Clover-loss analysis: 86% of decisive mistakes are positional, ~80% in the opening or early middlegame; ablations point at futility, LMP and LMR for late quiets. Rule of thumb: +10% NPS ~ +9 Elo against peers.
- **Data efficiency:** loss-based data selection A/B: selected arms are worse on validation (+1%); CI SPRTs deferred until after the release.

## Next: post-release search order

[14 Dec controlled screen](docs/archive/search-screen-2026-12-14.md). All four arms completed. Child eval +5.73, adaptive aspiration +3.47, late reduction −2.08, history −2.26 and control +4.86 Elo at fixed nodes. None cleared +8. Do not queue. Keep the [earlier pilot](docs/archive/search-pilot-2026-12-14.md) as a caution on small samples.

Screen each at 200k nodes (2000 games, with a dummy control arm where the measurement is fixed-node), pass >= +8,
then STC [0, 3] and an LTC verify.

1. History-aware futility and LMP for top-history quiets (`FutilityHistMul`, `LmpHistMul16`; stack 2 set them and failed, so screen fresh).
2. Late-quiet pruning at depth 1-3 and LMP up to depth 5-6 with growing limits.
3. Less reduction for moves 2-4 at PV nodes near the root, and for moves that scored close to best in the last iteration (the root under-searches the second-best quiet).
4. Qsearch delta pruning in eval units (the first `qs-futility` screen used SEE-table piece values, smaller than the net's scale).
5. Aspiration window sizing and shallower fail-high re-searches; null-move margin at expected all-nodes.
6. Count each node once (`node-count-once`, bench-only; merge as a non-regression when no fixed-node SPSA is running).
7. Speed: H1536 inference is ~47% of time; remaining exact x86 gains are small. Re-run Clover at 60+0.6 to see how the gap scales with time.

## Next: post-release process ML (12 Dec)

Classic ML aimed at the development loop, not the engine: spend fewer games per decision and pick better
experiments. Acceptance stays with the SPRT; none of these may accept or reject a change on its own. All are
stdlib Python or Rust (no dependencies). Order by expected Elo/hour:

0. **Factorial testing (several changes per match).** Not a guess but a real multiplier: put k independent
   changes behind UCI toggles; in every game a random half are on, all against `main`. Each change's effect is
   estimated from all N games at about the precision of an N-game A/B, so 4-8 changes cost about one test.
   Group changes that touch different parts of the search (or estimate pairwise interactions); the
   multi-hypothesis SPRT needs its error rates worked out. Steps: (a) simulate the design and stopping rule
   in stdlib Python (no runner time); (b) a calibration run on 3-4 changes that already have SPRT results
   (toggle them off on `main`) and check the estimates match; (c) pilot on the first 3-4 post-release search
   items. Winners still get their own LTC check. Kill: estimates in (b) outside the SPRT intervals, or the
   pilot needing more than ~2x one SPRT's games.
1. **SPRT variance reduction (regression adjustment, CUPED-style).** Use covariates the change cannot affect
   (per-opening-pair difficulty estimated from past matches, colour) to cut the variance left after pairing
   and pentanomial scoring. Replay offline on stored SPRT games first; no runner time. Kill: < 10% fewer
   games for the same error rates, or any replayed false-accept/reject rate above the current SPRT's.
2. **Per-change SPRT outcome model.** Logistic regression on cheap pre-queue features (change category,
   bench node delta, diff size, retry of a similar idea, fixed-depth EBF / first-move cut rate) to sharpen the
   per-mode base rates `queue.py rates` already uses, for queue ordering and bound choice only. Data: ~1,580
   SPRT runs plus `log.jsonl`. Kill: no gain in held-out log-loss over the per-mode shrunk base rate on the
   most recent ~20% of runs (the drift suite already failed as a screen, so expect this to be close).
3. **Gaussian-process tuner for 1-4 parameters.** For new margins or TM constants, where SPSA is wasteful.
   Kill: not reaching SPSA's result in fewer games on a replayed past tune.
4. **Readable decision trees on lost positions.** Fit shallow trees over position features on Clover-loss and
   ladder-loss positions (shallow choice != deep choice) to find feature regions where we lose; output is a
   hand-written search idea that goes through the normal screen and SPRT. Kill: two rounds of trees that only
   find regions already named by the Clover-loss analysis.

**Closed: ML models inside the engine.** Secondary small nets, trees, SVMs and linear classifiers for
ordering, pruning safety, uncertainty or TM have each lost to the main net plus hand-tuned rules
(policy-order v0, LMR safety 1.7% precision, uncertainty head, learned TM). Either the signal is weak or the
main net is cheap enough to beat any front-end filter. Reopen only with a new signal the main net cannot provide.

## Short, medium and long term

- **Short term (to 3700 self-tested CCRL-scale):** prioritize the audit follow-up and search work above. Each search merge should be checked at LTC, since STC self-play gains have transferred to the ladder at well under face value.
- **Medium term (owner, 11 Dec): one novel edge rather than data scale.** Programme: a selectivity overhaul aimed at the shallow-tree overhead (node map, Clover-loss positions as diagnostics). The eval-uncertainty core was tested and is small in its first form; revisit only with a new signal.
- **Nets:** recipe science before bigger nets (owner, 7 Dec). Bigger or longer runs on the current recipe have stopped paying except H1536 (which pays at long time controls). Candidates: loss-based data selection (CI SPRTs), i8x4 grid nets via QAT, better ordering of near-equal positions. Every finished net goes through the CI net gate or STC; validation loss has misranked nets three times.
- **CPU-trainable nets (owner, 12 Dec; to pick up after the release).** Measured 12 Dec on the desktop: our CUDA trainer is 1.6-1.9x bullet's speed on the 1080 Ti at our shape (`~/agent-runs/bullet-bench`); our CPU trainer at H1536 with the head does 32.6k pos/s (~24 days for a production run), at H512 with the head 121k, H512 plain ~2.2M. The CPU's limits: the AdamW write-back of the whole FT every batch (bound by the single-CCD fabric link, ~31 GB/s writes), FT row gathers once the FT outgrows the 32 MB L3 (~3M FT weights, e.g. kb8m x 512), and the head, which our CPU trainer runs at ~1-2% of peak (per-sample GEMVs). Speed model fitted to past runs: per 16384 batch ~7.8 us x H + 1.3 ns x FT weights, plus a spill penalty past L3. Two shapes:
  **Parked 13 Dec 00:07 (owner: more effort than wanted for now).** Speed comparison done (table in the 12 Dec trainer note above: ours vs bullet at H512/1024/1536, with and without factoriser and `--half`, all 1.6-1.9x). Not done: the validation-loss comparison (same 250M positions, 4 epochs, H1536 production shape, bullet's own example at our shape scored with our loss on 200k `val-current` positions, since bullet has no validation yet) and the CPU-net sweep + quality runs below. Ready to resume on the desktop: `~/agent-runs/bullet-bench/` (bullet built with `rd_bench`, `rd_bench_nf`, `rd_quality` examples; `qconv.sh` (bulletformat conversion, ~15 min), `qrun.sh` (both GPU runs, ~45 min), `cpunet.sh` (CPU sweep + 2 runs, ~1 h); `val200k.bin/.txt`), data `/mnt/d/bullet-quality/train.bin` (250,348,583 shuffled own self-play positions). Lessons: E: dropped out of WSL mid-run (Windows still saw it), so use D: or `/`; pipe with large reads (`dd bs=4M iflag=skip_bytes,count_bytes`), since 32-byte reads over drvfs ran at ~2k pos/s.
  1. **kb8m x H512 plain (no head):** trainable today at ~2.2M pos/s (1B positions in <10 min); gens 4-7 had this shape. Estimate (from short-recipe shape tests and gen deltas, not measured): 50-100 Elo below the current net on equal data, minus 30-50 back from engine NPS. Use: a second lane for cheap recipe experiments. First check: the 12 Dec CPU runs (`cpunet.txt`: speed sweep of kb8m-512, kb16m-256, kb16m-512, kb4m-1024, batch 65k, and 4-epoch val-loss runs vs the GPU H1536 run on the same 1B positions).
  2. **g18 shape (kb16m x H1024, pairwise, 32 -> 32 head) after a CPU head fix:** group each batch by output bucket and run one GEMM per bucket instead of per-sample GEMVs. At >= 20% of peak the head costs ~0.5 us/position and the FT becomes the limit: ~0.5M pos/s (0.35-0.4M at 10% of peak), ~1.5-2 days per full net vs hours on the GPU. g18 was main until 12 Dec (H1536 beat it by +12 STC), so this is a near-competitive net without the GPU. Trigger: the GPU becomes the bottleneck for nets, or a second net lane is wanted. First step: build the bucket-grouped CPU head and measure pos/s alone (no Elo needed for the speed claim).
     **Done 13 Dec (branch `cpu-head-gemm`, 10 commits, trainer only, bit-exact):** the head was bound by scalar chains, false sharing and L1 aliasing, not by GEMM size. Fixes: vector dLoss/dinput, dLoss/dacc lanes, L2 forward/backward and pairwise inputs (SIMD floor/div added); no per-lane divisions; head gradients in cache-line-owned slots (12 threads had made the backward 4x slower than 1); tile-major W1 and W1-gradient layouts (rows H floats apart aliased in L1); W1 gradient bucket-grouped with rows in registers; z1 two samples at a time; smaller automatic sub-batch for pairwise heads (H1536 192 -> 128). `head_batch_matches_reference` still matches bit for bit (H1 16 and 32; portable, AVX2, AVX-512, NEON); training loss identical to the last digit. Desktop, 12 threads, kb16m, `--half --factorise --head pairwise`, H1 32: **H512 105k -> 775k pos/s (7.4x), H1536 31k -> 169k (5.4x)**; no-head ceilings at the same flags 1.03M and 282k. A 1B-position H512 proxy arm takes ~22 min on the CPU; a production-length H1536 run ~4.5 days instead of ~24. What is left at H1536 is mostly memory (the fp16 FT, 37 MB, exceeds the 32 MB L3; the head's per-sample buffers add pressure): computing dLoss/dacc per tile instead of storing it would be the next step.
- **Long term:** CCRL Blitz top 10 (3751). Multi-thread strength (CCRL 4-CPU list) once single-thread work slows. Background in [`docs/long-term-plan.md`](docs/long-term-plan.md).

## Known problems

- **Self-play vs ladder:** STC self-play gains have shown at roughly 0.3-0.5x on the ladder. Weight LTC results over STC.
- **Anchors near the top:** the ladder's anchors reach 3773; add stronger anchors before the ladder passes ~3720.
- **Fixed-node tests count nodes twice** at the negamax-to-qsearch handover (~16% of counted nodes) until `node-count-once` merges; fixed-node budgets and peer comparisons are skewed by that much.
- **Time management** is tested at 60+0.6 and 10+0.1; CCRL also plays 40/15.
- **Lazy SMP** is merged (+80 at 4 threads vs 1, STC) but not tuned for strength at 4 threads.
- **Bot merges skip `ci.yml`**; the merge queue runs the same checks itself.
- **Desktop disk:** keep >= 20 GB free; finished experiment data goes to archive drives.

## Process

`main` only moves through an SPRT against the current `main` (merge queue, pentanomial LLR, pinned SHAs);
absolute strength comes from our CCRL anchor ladder logged by CI. Rules that came out of the log:

- Net experiments follow `docs/nnue-experiments.md`: one variable, every run logged including failures.
- No strategic pivot on a sample that cannot support it. One confounded run is a hypothesis, not a verdict.
- Every ladder anchor's score is sanity-checked against its neighbours.
- README.md's strength line is updated with every ladder, in the same commit as this file's Status row.
- Other engines are benchmarks and sources of broad ideas only; no code, formulas or constants are ported. Provenance: [`docs/provenance-review.md`](docs/provenance-review.md), [`CREDITS.md`](CREDITS.md).

## Process audit (planned items and their triggers)

Planned work that slipped in the past is kept here with a trigger, and re-checked at every milestone.

| Item | Origin | State | Trigger |
|---|---|---|---|
| More king buckets (16 mirrored) | 26 Nov | done (gen 13 shape) | - |
| Wider head L1 (32) | 26 Nov | done (gen 13 shape) | - |
| Threat inputs | 12 Nov | closed 4 Dec: the loss gain equals gen 8's at -22% NPS | reopen if int8 threat rows cut the cost |
| Clover per-node gauge | owner cadence 21 Nov | last 12 Dec: -45.9 at 200k nodes | after every net merge and every ~3 search merges |
| `history-bonus-linear` 224*d | 20 Nov | rejected 5 Dec (+0.2 at the cap) | - |
| Quiet SEE prune margin 20*d^2 | provenance audit 26 Nov | not run | with the post-release pruning work |
| `lmr-protect-linear-r2` LTC | 25 Nov | deferred (STC -2.2; needs re-plumbing into fractional LMR) | only if CI is idle |
| Endgame eval scaling (`Rule50Div`) | 27 Nov | merged at LTC +6.2 | add `Rule50Div` to a future SPSA group |
| Lazy SMP | 20 Nov | merged 27 Nov | 4-thread tuning when the 4-CPU list matters |
| More than 16 king buckets | 27 Nov | untested | a cheap reduced-scale arm if the data grows |
| CPU-trainable nets (kb8m x 512 plain; g18 shape with a bucket-GEMM CPU head) | 12 Dec | measured speed only (see Short, medium and long term) | GPU is the net bottleneck, or a second net lane is wanted |
| H1536 i8x4 (QAT) net | 12 Dec | STC running | release candidate |
| 512-bit head L1 and FtStore i10 | 12 Dec | merged | - |
| Loss-based data selection CI SPRTs | 12 Dec | deferred | after the release |
| Fresh validation set | 10 Dec | done 16 Dec (`val-g19`) | - |
| Bot time-management redesign | 10 Dec | not started | cap only genuine overspends; after the release |
