# History-scale audit (17 Dec 2026)

Plan item 4 ("Next: search order"). Question: what do the quiet-history values look like in today's search, how
often does each history-gated rule change a decision, and on what scale would the history-magnitude ideas that
lost 5-16 Elo in November (history-scaled LMR, pawn history, multi-ply continuation history, history quiet pruning)
have to be rebuilt so they bite on 5-30% of decisions.

## Method

- Counting build of main 33ebdaa (scratch worktree, not committed): global counters only, plus three shadow tables
  that are updated exactly like the live quiet tables (same bonus, malus, gravity bound 16384 and halving decay) but
  never read by search: continuation history from our own previous move (ply 2) and from our move two turns back
  (ply 4), keyed like the live table ([side][that move's to][from][to]), and a pawn history
  ([side][1024 pawn-structure slots][moving piece kind][to]). Bench of the counting build: **148168** (unchanged).
- 200 node-map positions, `ucinewgame` + `go nodes 2000000` each (fresh tables per position, as bench), 1 thread,
  Hash 256. Node counts only, no timing. 400M nodes, ~525M quiet decision points.
- "Decision point" = every quiet move that reaches the prune checks in the main search move loop. "Cut" = the move
  produced the fail high at its node. Depth = remaining depth at the node.
- Live tables: main history `[side][threat-from][threat-to][from][to]`, continuation history ply 1 only
  (`[side][prev.to][from][to]`, no piece key), capture history `[side][mover][to][victim]`; all i16, gravity bound
  16384, bonus `min(160*d, 1132)`, malus = bonus on every other tried quiet, halved every 4 searches.
  `coupled` = main + cont1 (what LMR and the prune multipliers read; unit 16384).

## 1. The tables are no longer near zero

The 20 Nov note (95% of quiet history sums in [-4096, 4096]) is out of date. Today about half of all quiet
decision points have |coupled| >= 4096, and the main table is skewed negative (the malus hits every tried quiet at
each cut, so most quiets have been punished more often than rewarded).

| table | depth | p5 | p25 | p50 | p75 | p95 | exactly 0 | abs >= 4096 | abs >= 90% of bound |
|---|---|---|---|---|---|---|---|---|---|
| main | 1-2 | -9056 | -4560 | -1280 | 0 | 7360 | 10% | 37% | 0.7% |
| main | 3-5 | -9664 | -5776 | -2560 | -176 | 5840 | 7% | 44% | 0.7% |
| main | 6-8 | -10016 | -6464 | -3376 | -640 | 5136 | 4% | 50% | 0.7% |
| main | 9+ | -10192 | -6752 | -3808 | -960 | 5584 | 3% | 54% | 0.7% |
| cont1 | 1-2 | -2400 | -480 | 0 | 0 | 4656 | 44% | 7% | 0.3% |
| cont1 | 3-5 | -2448 | -480 | 0 | 0 | 3136 | 48% | 6% | 0.2% |
| cont1 | 6-8 | -2784 | -800 | 0 | 0 | 3120 | 42% | 6% | 0.2% |
| cont1 | 9+ | -3120 | -960 | 0 | 0 | 4096 | 35% | 8% | 0.3% |
| coupled | 1-2 | -9872 | -4960 | -1424 | 0 | 10080 | 9% | 41% | 3.3% |
| coupled | 3-5 | -10576 | -6272 | -2832 | -208 | 7616 | 6% | 48% | 2.8% |
| coupled | 6-8 | -11216 | -7088 | -3760 | -768 | 6960 | 4% | 55% | 2.9% |
| coupled | 9+ | -11600 | -7520 | -4304 | -1104 | 8080 | 2% | 60% | 3.5% |
| cont2 (shadow) | 3-5 | -3216 | -800 | 0 | 0 | 4592 | 38% | 8% | 0.1% |
| cont2 (shadow) | 9+ | -3824 | -1248 | -96 | 0 | 5968 | 26% | 12% | 0.2% |
| cont4 (shadow) | 3-5 | -3232 | -928 | 0 | 0 | 4784 | 34% | 9% | 0.1% |
| cont4 (shadow) | 9+ | -3792 | -1264 | 0 | 0 | 5904 | 27% | 12% | 0.1% |
| pawn (shadow) | 3-5 | -4032 | -480 | 0 | 0 | 3680 | 52% | 9% | 0.1% |
| pawn (shadow) | 9+ | -5904 | -1296 | 0 | 0 | 5776 | 36% | 16% | 0.2% |

- Values grow during a search: coupled p50 at depth 3-5 is -2096 in the first 1M nodes and -3840 in the second;
  abs >= 4096 goes from 39% to 57%. In games the tables carry over between moves (halved every 4 searches), so game
  values are likely at least as large as the second-half figures.
- The sparse tables (cont1, cont2, cont4, pawn; 262k or 786k entries vs 16k for main) are 35-52% exactly zero and
  have about a third of main's spread.
- Saturation is not a problem: under 1% of main entries are within 10% of the bound.

## 2. Magnitude predicts cutoffs

Cut rate of searched quiets by bucket (depth 3-5; share of moves in the bucket in brackets):

| table | < -8192 | -8192..-4097 | -2048..-513 | 0 | 513..2048 | 4097..8192 | > 8192 |
|---|---|---|---|---|---|---|---|
| main, all searched | 0.4% (7%) | 0.9% (21%) | 2.5% (16%) | 1.9% (4%) | 10.5% (6%) | 19.6% (7%) | 37.3% (7%) |
| main, LMR-eligible non-killer | 0.1% (9%) | 0.3% (28%) | 0.9% (19%) | 1.4% (5%) | 2.9% (4%) | 4.2% (2%) | 6.8% (0%) |
| cont1, all searched | 1.5% (0%) | 2.1% (2%) | 2.3% (19%) | 2.0% (34%) | 13.6% (7%) | 24.9% (5%) | 43.7% (4%) |

The relation is monotone over the whole range for main and coupled history, at every depth band (full tables in the
raw output). For the sparse tables the signal is in the positive side; their negative side is nearly flat.

Do the extra tables add information beyond main history? Cut rate of LMR-eligible non-killer quiets at depth 3-5,
rows = main-history bucket, columns = the other table's bucket:

| main \ other | other < -4096 | -4096..-1 | 0 | 1..4096 | > 4096 |
|---|---|---|---|---|---|
| **cont1**: main -4096..-1 | 0.73% | 0.79% | 0.55% | 2.27% | 3.59% |
| cont1: main 1..4096 | 1.13% | 1.98% | 2.64% | 4.97% | 5.75% |
| **cont2**: main -4096..-1 | 0.80% | 0.77% | 0.49% | 1.69% | 2.23% |
| cont2: main 1..4096 | 1.40% | 2.25% | 2.50% | 4.05% | 3.95% |
| **cont4**: main -4096..-1 | 0.84% | 0.77% | 0.56% | 1.55% | 1.86% |
| cont4: main 1..4096 | 1.38% | 2.37% | 3.11% | 3.73% | 3.08% |
| **pawn**: main -4096..-1 | 0.58% | 0.73% | 0.51% | 2.11% | 2.54% |
| pawn: main 1..4096 | 1.30% | 2.16% | 2.33% | 4.79% | 4.66% |

Within a main-history bucket, a positive pawn, cont2 or cont4 entry still multiplies the cut rate by 1.5-4x
(strongest for cont1 and pawn, weakest for cont4, which also stops rising above +4096). The pattern holds at depth
6-8 and 9+. Negative entries add little over an untouched (0) entry. This is marginal, single-build evidence; it
says the signal exists, not that a feature using it gains Elo.

## 3. How often each history-gated rule changes a decision today

| rule | default | reached (depth) | effect today |
|---|---|---|---|
| Quiet ordering: priority bucket for history > 0 | on | all | 29% / 20% / 17% / 18% of non-killer quiets (depth 1-2 / 3-5 / 6-8 / 9+) go to the priority bucket on history alone |
| LMR continuous term `LmrHistOffset1024 + coupled * LmrHistMul1024 / 16384` | on, 321 + 1080 | 3+ | term p5..p95 = -384..+432 (1/1024 ply) at depth 3-5. Rounded reduction differs from the h = 0 value on **1.3%** of decisions at depth 3-5, **7.3%** at 6-8, **18.5%** at 9+ (never by 2 plies) |
| Capture SEE prune shifted by capture history / 64 | on | 1-8 | capture history at this gate is skewed positive (p50 +6400, 8% near the bound). Of bad captures reaching the gate, 20% (depth 1-2), 13% (3-5), 6% (6-8) are kept only because of capture history; 0.4-2% are pruned only because of it |
| `FutilityHistMul` | 0 (off) | 1-8 | dormant |
| `LmpHistMul16` | 0 (off) | 1-3 | dormant |
| `SeeQuietHistMul` | 0 (off) | 1-8 | dormant |

Why the LMR term rarely bites at depth 3-5: the reduction is clamped to `depth - 2` (1, 2, 3 plies at depth 3, 4,
5), and most late quiets are already at the clamp, so only strongly positive history (less reduction) can change
anything. A uniform-rounding estimate that ignores the clamp predicts 27% instead of the measured 1.3%.

Counterfactual flip rates for the dormant prune multipliers (share of decisions at the gate that would change; most
changes are extra prunes because coupled history is mostly negative):

| rule (units) | depth | prune rate now | mul 32 | mul 64 | mul 128 | mul 256 |
|---|---|---|---|---|---|---|
| Futility (cp per 16384) | 1-2 | 69% | 1.2% | 2.6% | 5.0% | 8.9% |
| Futility | 3-5 | 60% | 0.9% | 1.8% | 4.0% | 9.1% |
| Futility | 6-8 | 31% | 0.7% | 1.6% | 3.7% | 9.0% |
| Quiet SEE (cp per 16384) | 1-2 | 37% | 0.2% | 1.5% | 4.6% | 11.0% |
| Quiet SEE | 3-5 | 26% | 0.3% | 0.4% | 0.7% | 2.2% |
| LMP (moves per 16 x 16384) | 1-2 | 4.1% | 0.3% | 2.2% | 10.5% | - |
| LMP | 3-5 | 1.7% | 0.2% | 1.3% | 3.3% | - |

For LMP, mul 16 changes nothing at all: one move of shift needs |coupled| >= 16384.

**Consequence for the running late-quiet SPSA** (`tune/spsa-latequiet.json`): FutilityHistMul and SeeQuietHistMul
have range +-32 and c_end 6.4, LmpHistMul16 +-19.2 and c_end 3.8. At those perturbation sizes the three parameters
change about 0.1-0.4% (futility, quiet SEE) and 0% (LMP) of decisions, so their gradients are noise and their final
values carry no information. LmrHistMul1024 (c_end 108, 10% of its value) changes roughly 0.3% (depth 3-5), 2% (6-8) and 4% (9+) of LMR decisions per perturbation.

## 4. Scales for the features to rebuild

All "bite" figures are share of decisions changed, from the measured distributions above (depth band in brackets).
Each feature should be off by default and bench-identical, with the constants below as UCI tunables.

| feature | suggested form | tunables and ranges | where it bites 5-30% |
|---|---|---|---|
| LMR history scale (beyond current) | split the slope by depth: shallow (depth <= 5) and deep (>= 6), keep the offset | `LmrHistMulShallow1024` 1024..8192 (start 1080), `LmrHistMulDeep1024` 512..2560 (start 1080), offset -1024..1024 | shallow: 4320-8192 gives 9-13% (clamp-limited); deep: 1080 gives 7% (6-8) and 18% (9+), 2160 gives 25% and 55% |
| LMR offset centring | raising a slope mostly adds reduction (coupled p50 is -2800 to -4300); co-tune the offset with the slope, or centre the term on a constant near the band median | offset range -1024..2048 | - |
| Pawn history | ordering: add `pawn * PawnHistOrderPct / 100` to the quiet score; LMR: add to the coupled sum with its own weight; positive part matters most | `PawnHistOrderPct` 25..150, `PawnHistLmrMul1024` 0..4096, update share `PawnHistPct` 50..200 of the bonus | as an LMR addend, 1080 moves ~8-12% and 4096 ~21-33% of decisions (before the clamp; expect less at depth 3-5) |
| Continuation history ply 2 / ply 4 | ordering terms with their own weights; LMR addend optional | `Cont2Pct` 25..100, `Cont4Pct` 0..75 (cont4 weaker and saturates), LMR weight 0..2048 | LMR addend 1080 moves ~8-11% (2) and ~9-11% (4); ordering: entries above +1024 on 12-15% (cont2) and 14-16% (cont4) of quiets |
| History quiet pruning | prune a non-killer quiet at depth <= D when coupled < -(Base + PerDepth * depth) | `HistPruneMaxDepth` 2..6, `HistPruneBase` 4096..16384, `HistPruneDepthMul` 0..2048 | threshold 8192 bites on 10% (depth 1-2) / 14% (3-5) / 18% (6-8); 4096 on 30-47%; 12288 on 2-3%. Searched quiets below -8192 cut 2.1% (1-2), 0.4% (3-5), 0.2% (6-8) of the time |
| Prune multipliers in a group SPSA | as today, but with SPSA-visible steps and an offset | `FutilityHistMul` -256..256 (c ~64), `SeeQuietHistMul` -256..256 (c ~64, effective only at depth 1-2), `LmpHistMul16` -128..128 (c ~32) | mul 64-256 gives 2-11% at the shallow depths that dominate |

Notes:
- The November losses were measured when the tables sat near zero, and the scale has changed since
  (`history-bonus-linear-r2`, `search-coupling-history`). Today the signal is strong, so those results say nothing
  about rebuilt versions.
- SPSA step sizes should be chosen so that one perturbation changes at least ~2-5% of the decisions the parameter
  controls; the tables above give the mapping.
- Caveats: fresh tables per position (games carry tables over, so expect larger values); one thread; 2M nodes per
  position (depth ~17-20); shadow tables are keyed like the live cont table (no piece key), and a piece-keyed
  variant may be sparser and sharper; cut rates are marginal correlations, not Elo.

Raw counters and the analysis script were kept in the session scratchpad only (instrumentation patch on a detached
worktree of 33ebdaa: `src/histstats.rs` plus hooks in `negamax`, `decay_history` and `clear_thread_tables`).
