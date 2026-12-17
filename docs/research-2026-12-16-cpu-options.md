# CPU-efficient options: what I would actually try (16 Dec 2026)

Owner brief (16 Dec 2026): after the eval-only session, design the options discussed and put
the ones I would actually try into the plan for the main agent to look into. This file is that
design; `plan.md` carries the short version and the order. All ideas below are from published
papers or other engines' public write-ups (behavioural descriptions only); no peer code,
formulas or constants are used, and any band edges or margins are ours to choose and measure.

## 0. Context measured on 16 Dec (why search stays first)

Measured with the current main net (H1536 i8x4-grid), 1 thread, CCRL Blitz 1CPU anchors
(`EvalOnly` build: depth 1, leaf = legal-move/mate check + raw static eval, no qsearch;
not committed — scratch only):

| condition | Elo | evidence |
|---|---|---|
| raw 1-ply value only (no qsearch) | **~400** | MLE 364 (95% CI 302-425) over 280 games; 408 incl. a doubtful Minnow row; 80.5% vs Pasteque 0.0.0 (350), 1.2% vs Monchester 1.0 (565), 0/40 vs Algae (743), Megalodon (935), Quokka (1277); 40/40 vs a random mover |
| depth-1 + qsearch (stock search at depth 1) | **2204** | MLE 2204 (CI 2122-2282), 150 games at 2+0.02 vs Zahak 1.0.0 (1938) 46.7%, Stash 17/19 (2297/2472) 36.7%, Stash 21 (2713) 15.0%, Stash 25 (2932) 6.7% |
| full engine | **3677** (15 Dec ladder; 3690 v1.0) | `tests/ladder-log.jsonl` |

Takeaway: search is worth roughly +3300 Elo over the raw value net. Nothing eval-only or
searchless is a strength route at this level; CPU budget belongs to search and to *cheap*
net capacity. Caution on the low-end numbers: CCRL's bottom rows are not pairwise-consistent
(Monchester 1.0 beats Pasteque 0.0.0 49-1 in CCRL's own games despite a 215-point list gap),
so ~400 is a ±100 band, not a point.

What the other games say about CPUs: NNUE was invented for shogi (Nasu 2018); top shogi is
NNUE + alpha-beta (YaneuraOu-search engines win WCSC/Denryu) + df-pn mate solvers; Othello's
top engine is alpha-beta + pattern eval + Multi-ProbCut; Arimaa's 2015 Challenge was won by
depth-limited alpha-beta + a designed evaluation (SHARP, Wu); top Go on CPU (pre-DL heavy
playouts/RAVE, now KataGo-style MCTS) is behind top alpha-beta at our budget. The live peer
is Triumviratus (CCRL Blitz single-CPU #2 behind Stockfish 19 on the 12 Dec list: 8.0 at 3787 ± 12; it was #1 at 3796 ± 18 on the 14 Nov list; 9.0 not yet listed): input-layer "expert"
buckets by material, one active at a time.

## A. Material-banded input experts (MoE-NNUE) — main bet

**Idea.** Add a material-band index to the feature transformer only: weight rows become
`[band][king_bucket][768][H]`, one band active per position. Hidden layers, pairwise head and
output buckets unchanged. This is the "experts on the input layer" idea from Triumviratus's
public write-ups (8.0 Consilium: 4 input experts by piece count, +27.3 ± 8.3 Elo vs 7.0 over
2,000 games at 15+0.15, of which ~+15 from the network with retuning; 8.1 Consilium Plebis:
8 experts per perspective chosen by the faced non-pawn material, +10.3 ± 4.3 at identical
search over 8,332 games at 30k nodes/move — the engine reached rank 1 single-CPU; their 9.0
adds 6 per-side experts, 32 layer stacks, ~204 MB). Their claim: one expert active, so the
evaluation costs "almost the same as one block".

**Why us.** Our net is feature-plain (768 piece-square inputs; threat inputs were tested and
closed on speed), the H1536 net is fixed for the current search cycle, and routing is the
remaining cheap capacity axis that costs no search changes. Width calibration in progress is
already building the H1024 proxy that makes these architecture arms cheap.

**Design.**

1. *Shape to prototype:* H1024 first (cheap, matches the width proxy), then H1536 if it pays.
   Four bands by **total piece count** (same band scheme as the published 8.0 description;
   choose our edges from our pool's piece-count histogram — roughly equal data mass, or at
   the natural gaps; do not copy their edges unmeasured).
2. *Trainer:* `--experts 3` / `4`: split the FT into 4 tables initialised identical from the
   current net (warm start; epoch 0 is exactly main). Each sample updates only its band's FT
   rows; the rest of the network is shared and trained as today. (Shared-base + per-band
   delta is the alternative if rare bands overfit; not needed for the first arm.)
3. *Engine:* feature row = `((band * KB + kb) * 768 + f)`; within a band nothing changes. On a
   band change the accumulator needs a refresh exactly like a king-bucket move — instrument
   the refresh rate first: a crossing happens only when a capture moves total piece count
   across a band edge, so it should be a small fraction of nodes. Prefetch/key unchanged.
4. *Storage:* runtime stores feature rows as i8x4 (main net is already the grid-rounded QAT
   net: STC +6.5 [2.1, 10.9], +9.6% NPS on Zen 5). Each expert is ~19 MB at H1536 i8 → 4
   experts ~75 MB RAM (vs ~19 MB now); i16 would be ~150 MB RAM. The FT already exceeds the
   desktop's 32 MB L3 at H1536; per-node working set stays one band if bands are stable, but
   band switches touch another block. Measure NPS at default and on an L3-poor runner.
5. *File size:* the committed `net/nnue.bin` is 38.6 MB (i16 file; QAT at load). Four experts
   at H1536 in the current i16 file would be ~154 MB — over GitHub's 100 MB file limit. Either
   add an i8x4-on-disk format (the QAT weights are multiples of 4, so one byte each → ~77 MB),
   or prototype at H1024 (3 experts i16 ~75 MB), or split the file. Decide before training.
6. *Gate:* net with a new shape → `stc` in the merge queue; also run the CI net gate (2016
   games) first as for any net. Success = STC/LTC positive, NPS within ~2%.
7. *Kill:* >2-3% NPS loss after storage choice, or no gate gain.

**Expected:** +10-25 Elo for ~2 weeks of trainer + engine work and a few 2-4 h GPU warm-start
arms on the desktop; no search risk (bench hash changes only with the net).

**Follow-ons, only after A lands:** per-band correction tables (our `CorrIdx` keyed by band)
and per-band search margins (the 8.0 write-up pairs those with its experts); per-side routing
by faced material (8.1: each perspective's band chosen by the material it faces); then a
passed-pawn input block — Triumviratus reports +6.96 Elo network-only for their `PassedPawns`
input block, and we have no passed-pawn features. Threat inputs stay closed.

## B. Multi-ProbCut — cheap search branch

Current engine has a single ProbCut attempt. Buro's Multi-ProbCut (1995/1997) uses several
(depth reduction, margin) pairs and per-phase margins; it is effective in Othello and Shogi,
with modest early chess results (Jiang 2003). Plan: make the pairs/margins tunables
(bench-identical), screen at fixed nodes against a dummy control arm, then queue one `stc`
branch. Expect 0 to +8 Elo, 1-3 days. Kill: no fixed-node hit beyond the control.

## C. df-pn mate solver — exact oracle (after A/B)

Shogi-standard: df-pn / df-pn+ mate search (USI `go mate`; e.g. KomoringHeights is a
YaneuraOu-based df-pn+ solver) over checking moves with proof/disproof numbers and a TT.
CPU-only, no nets. Step 1: standalone `go mate N` command + a mate suite benchmark against
the current search (no Elo risk). Step 2 only if it proves mates faster: at the root near
mate scores / check-heavy positions, prove before deep search. Expected small Elo but exact
terminal handling; kill if slower than the current alpha-beta on the suite.

## D. One-afternoon anti-PV kill tests (separate branches, only if cheap)

- **MTD(f) driver**: replace the aspiration loop with repeated null-window probes using TT
  bounds (Plaat, Schaeffer, Pijls, de Bruin 1995 — claimed a win over their best AB searcher;
  modern pruning + TT churn usually erases it). Fixed-node + STC; keep only if >1% better.
- **ETC** (enhanced transposition cutoffs, Schaeffer & Plaat 1997): probe all children in the
  TT before expanding; bench nodes/NPS first, STC only if promising.
- **PV-free internals**: maintain the PV only at the root; NPS-only micro-test.
- Not doing: bandit/sequential-halving root (expected slower than the ordered PVS root loop).

## E. Tiny policy head + cousin engine — research lane (not a strength bet yet)

- **Labels:** `docs/data-format.md` — pool records have no move played. Generate hard
  best-move labels with the engine at fixed low nodes (~2-5k) on sampled positions on the
  desktop CPU (~1-2 ms/pos → 100M positions ≈ 30-60 CPU-hours, overnight multi-core), or add
  the searched best move to datagen going forward. Action-value soft targets over all legal
  moves cost ~30-40× more; only for a small sample if behavioral cloning is weak.
- **Model:** policy MLP 768→256→(64 from + 64 to logits) ≈ 0.25M params int8 (tens of µs per
  pass; 40 root evals ~1 ms), or a factorised head on the FT.
- **Consumer 1 (Rustduck, root only):** policy prior for root ordering/aspiration — 40 evals
  per move, negligible time. Note policy-order v0 lost as a per-node MovePicker (4-7% NPS for
  2-6% nodes) and secondary in-engine ML is closed in plan.md; keep it root-only, one branch,
  kill at STC if no gain.
- **Consumer 2 (cousin):** policy-only (searchless) baseline, then Gumbel MCTS with
  16-leaf SIMD-batched AVX-512 inference (int8 lanes; LUT-net policy as the cheaper variant).
  Kill gate: must beat depth-1+qsearch (2204) by ≥+300-500 Elo at ~5k sims/move on 1 CPU,
  else exhibit only.
- **Hardware:** desktop 1080 Ti for training; this gateway has 2 cores and no AVX-512 VNNI
  (Skylake Xeon f/bw/cd/dq/vl) — smoke tests only.

## Not trying now (with the reason)

- **Dense 5-20 GB net (small-LLM size):** one dense pass reads 5-20 GB → 0.2-2 s on a
  desktop's memory bandwidth = one pass per move at best (searchless policy only; no 1-ply
  scan, no search); training state is 60-160 GB; scaling ceiling ~2300-2600 internal (DeepMind
  270M: 2299 internal tournament, 2895 Lichess blitz vs humans, 400 below SF16 at 50 ms/move
  = 2706; 9M 2007, 136M 2224). No.
- **Full best-first / SSS\* / proof-number as the main search:** loses to alpha-beta in
  practice (Plaat et al. 1995/2015); proof-number stays a tactical oracle (C).
- **Learned gates/routers beyond fixed material bands:** per-eval cost with no evidence yet;
  material bands get the capacity win at ~1× cost.
- **Retrieval / comparison networks / SAT / plan search / diffusion implicit search:** fine
  ideas, no CPU strength evidence; revisit only if a specific signal appears.
- **LUT nets for the main eval:** breaks incremental accumulators; only useful for tiny
  policy/leaf nets in the cousin (E).

## References (ideas only)

- Triumviratus 8.0/8.1/9.0 public README / NETWORKS.md / NOVELTIES.md (material input
  experts, per-expert corrections, CCRL results).
- Ruoss et al. 2024, *Grandmaster-Level Chess Without Search* (arXiv 2402.04494).
- Plaat, Schaeffer, Pijls, de Bruin 1995, *Best-First Fixed-Depth Game-Tree Search in
  Practice* (IJCAI-95; arXiv 1505.01603); Schaeffer & Plaat 1997, *New Advances in
  Alpha-Beta Searching* (ETC); Plaat et al. 1995, *MTD(f)*.
- Buro 1995/1997 (ProbCut / Multi-ProbCut); Jiang 2003, *First Experimental Results of
  ProbCut Applied to Chess*.
- Nagai 2002 (df-pn); Allis 1994 (proof-number & threat-space search); Wu 2015, *Designing
  a Winning Arimaa Program* (SHARP, alpha-beta + designed eval).
- Nasu 2018 (NNUE); KataGo methods (uncertainty-weighted playouts, Gumbel MCTS); Gumbel
  AlphaZero / MuZero (Danihelka et al. 2021).
