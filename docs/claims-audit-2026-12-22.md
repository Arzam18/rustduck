# Claims audit, 22 December 2026

Which conclusions in our docs can today's work rely on? Load-bearing claims were ranked by how much depends on them, and the top ones
checked against the queue log, OpenBench, CI runs, match PGNs and rejected branches' code. Intervals are 95% and use game pairs.
No games were run. Verdicts: **holds**, **overstated**, **wrong**, **outdated**, **cannot tell**.

## The Clover 9.1 gap and speed

| Claim | Where | Verdict | Evidence | Corrected wording |
|---|---|---|---|---|
| Most of the timed gap is Clover's ~1.5x speed | plan.md (18 and 22 Dec), VPS doc | overstated | Time per move in the 22 Dec fixed-node CI matches: Rustduck/Clover 1.35 at 100k nodes, 1.37 at 500k, 1.36 at 2M (1.20-1.45 by CPU), before the speed merge. 1.51x was an AVX2 VPS on 18 Dec | Clover was ~1.36x faster on CI, perhaps ~1.29x after the merge (estimate). At 76 Elo per doubling that is ~28-34 of the 47.6. About 10-15 is unexplained, with similar uncertainty |
| One doubling of nodes is worth ~76 Elo | plan.md | overstated | Slope of 1x/1.4x/2x/4x matches at Clover's 100k nodes, one build | True near 100k nodes; not measured at the ~250k a move of 10+0.1 or beyond |
| +10% speed is ~+9 Elo (elsewhere 13) | plan.md, roadmap | cannot tell | Derived from node odds, never measured with a timed speed change. 76 per doubling gives 10 | About +7 to +10 at short time control; use one figure |
| Node counts differ by ~1.26x | tree-gap doc (26 Nov) | outdated | It was our own double count; `node-count-once` removed it on 17 Dec. Startpos depth 1: 42 nodes then, 23 now, Clover 25 | No correction is needed for matches since 17 Dec. Smaller differences are unmeasured |
| Fixed ~2x cost in the shallow tree; -46 at 200k nodes | AGENTS.md, plan.md | outdated | Counted nodes twice, older net. Now +10.9 [0.6, 21.2] at 100k, -10.1 at 500k, -9.4 at 2M | Level at 100k nodes, slightly behind deeper |
| Move ordering is not the gap | plan.md 17 Dec, search audit | overstated | Reweighting our own tables on 60 positions, judged by nodes to a fixed depth; Clover's ordering was never measured. The oracle shows 12.8% fewer nodes for perfect quiets, 27.5% for all moves | Reweighting the existing tables does not help. Better ordering information is untested in games beyond a few histories |
| Even free, perfect ordering is worth ~+10 Elo | policy-order v0, plan.md | overstated | Used an assumed 7-10 Elo per 10% speed and quiets only | ~15 Elo for perfect quiets, ~35 for all moves at 76 per doubling; both are upper bounds |
| Time use is not the gap | plan.md 17 Dec | overstated | Total clock use matched Clover's, which says nothing about where time goes. `tm-base-alloc` +5.5 [1.4, 9.5], opponent clock +5.5 [1.5, 9.5] | Total time used is similar; allocation still pays |
| Singular extensions are ~40% of the deep tree (x1.53 at depth 12) | plan.md, search audit | outdated | Measured before `se-path-budget-r2` merged (17 Dec 22:10; -12% nodes at depth 16) | Re-measure on main |
| Exact speed work is finished; no kernel win left on AVX2 | plan.md 18-19 Dec | wrong | `speed2-merge-box` (22 Dec): -6% cycles per node on AVX-512 and on AVX2, same tree | Single small patches were hard to measure; combined work paid |
| A bigger net is held back by memory | plan.md net backlog | cannot tell | Halving the rows touched saved 1.2% cycles (19 Dec, 19 MB net). The shipped experts net has 76 MB | Not shown. Measure on the shipped net before using it as a reason |

## Search ideas marked closed

| Claim | Where | Verdict | Evidence | Corrected wording |
|---|---|---|---|---|
| Null-move verification rejected | search audit | wrong test | `nmp-verify` searched the same position with the child's sign and window, so a sound cutoff was usually refused | Never tested |
| History-scaled LMR lost twice (-13, -14) | search audit | wrong test | `lmr-history-scale-r2`: divisor 768 with a median sum of -915, so the typical late quiet lost one more ply. A centred form merged on 11 Dec | An uncentred version lost; the idea is on main |
| Bigger reductions of late moves lose | plan.md 18 Dec | holds | -15.9 and -15.6, pooled -15.8 [-23.2, -8.3]; the diffs do what they say | Closed for blanket two-ply cuts, not for conditioned ones |
| Capture LMR closed | plan.md | holds | Four variants pooled -3.6 [-6.2, -0.9]. (`ttcapture-lmr`, sometimes counted here, is a different idea) | Closed |
| Singular verdict reuse closed | plan.md | holds | Two gaps pooled -4.7 [-9.2, -0.3] | Closed |
| Follow-up and eval-change history lost | plan.md, search audit | outdated | Nov version -10.3 on 1,824 games. Now +1.2 [-2.8, 5.1] alone and +2.5 [-1.5, 6.5] stacked (8,000 games each) | Undecided, probably small; candidates for a stack |
| `search-qs-caphist` stopped, negative | plan.md | overstated | -0.8 [-9.1, 7.5], 1,786 fixed-node games; never timed | No information |
| `hindsight-150` rejected | plan.md | overstated | -2.3 [-7.9, 3.2], one untuned setting, 16 MB hash | Not a clear gain at one setting |
| Eval uncertainty gained nothing in play | plan.md 22 Dec | overstated | Fixed-node: +0.7, -0.3, +0.1, and the cheap-feature arm finished at +3.0 [-3.5, 9.5]. Each is about +-6.5 | No gain above ~+7 per arm; +2 to +4 is not excluded. No timed test was run |
| Search constants sit at a flat optimum | plan.md 17-19 Dec | overstated | 1,200-iteration probes: standard error ~1.3 Elo between a parameter's two test values, so 80% power needs ~3.7 Elo. One earlier run did not move because of a configuration error | No single parameter has a large slope; small joint gains cannot be seen |
| Learned time management closed | plan.md | holds | The offline replay cannot see the value of clock time | Closed offline; the replacement is SPSA in games |
| Multi-ProbCut closed | plan.md | holds | +1.8, -4.0, -8.8 at fixed nodes | No case for more games |

## Nets and data

| Claim | Where | Verdict | Evidence | Corrected wording |
|---|---|---|---|---|
| 609M more own positions add nothing, so more data of the same kind is flat | plan.md 19 Dec | wrong inference | The arm streamed one pass over 21.8B positions: the new data was 2.8% of the samples. -4.5 +-8.3 was the only likely outcome | The test could not see an effect |
| Fresh datagen adds nothing | long-term plan | cannot tell | One run, -4.8 +-11.3, which also differs from its best control | Unproven. Value per day is still low if 3x unique T80 gives only +5.3 +-3.9 |
| H1536 gains nothing at 10+0.1; bigger nets do not pay | nnue-experiments, plan log | wrong | Zero twice (27 Nov, 6 Dec), then +11.9 [6.1, 17.7] on the next recipe; merged | A timed zero on one recipe does not close a shape |
| More king buckets add nothing | plan.md 17 Dec | overstated | +3.1 and -3.7 (+-8) at 1/30 scale, where each bucket sees little data | Untested at a useful scale |
| 1/30 screens architecture, 1/10 screens recipes | plan.md | holds, thin | 1/30 rests on one width pair. 1/10 ranked four known answers but overstates data and length effects ~3x | Direction only, never size |
| Longer training of this recipe is finished | plan.md 21 Dec | overstated | +12.1 [3.9, 20.3] then -4.0 [-10.2, 2.2] | The second continuation did not pay; the length question is open |
| En-prise target, weight sharing closed | plan.md 22 Dec | holds as parked | One seed, one setting, by a rule fixed in advance | Parked at the tested setting |
| Threat inputs cost 1.3% speed | plan.md 21 Dec (two tables) | wrong | 2.3-6.3% in games | Use the in-game figure |
| Threat net did not transfer to timed play | plan.md | holds | Fixed nodes +7.3 [3.6, 11.0] pooled; CI -0.4 [-4.2, 3.3] | This net is not worth merging |

## Testing and conversion factors

| Claim | Where | Verdict | Evidence | Corrected wording |
|---|---|---|---|---|
| Self-play gains reach the ladder at 0.3-0.5x (or 0.55x) | plan.md | cannot tell exactly | Paired v1.0 to main: +16.4 [4.8, 27.2] for ~+40 merged | Clearly below 1; about 0.1-0.7 |
| Fixed-node gains shrink in timed play | plan.md | holds | -6.9 +-3.0 over 16 pairs, about half of it selection | Do not nominate on fixed nodes |
| OpenBench runs at 70-80% of CI | plan.md 21 Dec | wrong | ~2,400 vs ~6,400 games an hour | About a third |
| `cut-fail-1024` is a known loss (trial control 2) | OpenBench trial | overstated | -11.3 [-20.0, -2.6] at 60+0.6, 1,512 games; never run at 10+0.1 | A miss on this control is not proof against OpenBench |
| Hash size explains the threat result | plan.md 21 Dec | wrong | Same sign question at 16 and 256 MB: +7.2 [-0.9, 15.4] and -3.9 [-11.6, 3.7] | Hash did not restore the gain |
| `correctness-1221` costs Elo | plan.md | holds | -4.4 [-8.1, -0.7], 8,118 games; which fix is unknown | The bundle costs Elo |
| "86% of mistakes are positional" | plan.md | outdated | 417 positions, 12 Dec engine and net. The same study found both engines miss 45% of them at 200k nodes | Describes the 12 Dec engine; not a split between eval and search |

## `scripts/tried.py`

It can mislead in three ways (not changed here; code needs a review). It never shows OpenBench results. It prints no interval. When a branch
has two results with the same mode and outcome it shows only the last: `search-depth-histprune` appears as +0.3, hiding the +2.0 before it.

## Plan corrections still to make

`plan.md` was left alone because others are editing it. The rows above that name it need its text changed, most urgently the speed
share of the gap, "no exact speed work left", the 609M data conclusion, the 1.3% threat cost and the 40% singular share.

## Not checked

Older November kills beyond the diffs named here; trainer code; raw training logs, except the data-mix script; the Clover odds and 60+0.6
matches (still playing); ladder fitting. The speed ratio includes any overshoot of the node limit by either engine.
