# Search audit, 17 December 2026

> **Note, 22 Dec 2026:** the test tables hold up. Since then: "ordering, quiescence and time use ruled out" is overstated (two
> time-management changes gained about +5.5 each); the singular-extension share was measured before the path budget merged;
> speed was later measured at ~1.36x for Clover on CI; `nmp-verify` was a broken test and `lmr-history-scale-r2` an uncentred one. See the [claims audit](claims-audit-2026-12-22.md).

Scope: every search change tested from mid-October to 17 December 2026, compared with the measured gap to
Clover 9.1, plus a new nodes-per-depth comparison against Stockfish 19. Rustduck is at 3689 (self-tested,
CCRL Blitz scale; not an official CCRL rating) on `26314bb`. Clover and Stockfish were used only as black
boxes: game results and their UCI `info` output. No other engine's code, formulas or constants were read.

## Summary

- ~25 search gainers merged 1-25 Nov, mostly repairs found by instrumentation (`pv-no-tt-cut`, `tt-failow-nomove`, `qsearch-fail-soft`).
- Since the 26 Nov LTC rule no single new mechanism is confirmed at LTC; only two stacks (+10.9, +4.4) and `tm-base-alloc` (+5.5).
- History-magnitude ideas lost 5-16 Elo on first tries while the tables sat near zero; none was retested after the scale changed.
- `lmp-deeper` (+1.84 [0.30, 3.38]) and `se-cheap-v1` (+3.88 [0.46, 7.30] LTC) capped above zero and were never stacked.
- Clover gauge at 200k nodes: -206 (20 Nov) to -46 (12 Dec), mostly in net weeks; ordering, quiescence and time use ruled out 17 Dec.
- New (single-count nodes): Rustduck/Stockfish 1.66x at depth 4, 2.59x at 12, 1.99x at 16; Rustduck/Clover 3.64x, 1.60x, 1.98x.
- Mean completed depth at 1M nodes: Rustduck 18.6, Stockfish 20.4, Clover 21.5.
- Stockfish drops the 31 miss moves at median depth 6 (3.5k nodes), Rustduck at depth 10 (43k): shallow-decision quality.
- Next: node-odds match vs Clover, experts net, LTC stack `lmp-deeper` + `se-cheap-v1`, SE cost remeasure, history-scale audit.

## Part 1: search changes tested, mid-October to 17 December

Sources: the merge-queue log (`origin/queue-state:log.jsonl`, from 1 Nov), `tests/sprt-log.jsonl` (hand
dispatches, October and later diagnostics), `plan.md`, the archived plan logs and the diagnosis notes.
Elo is self-play (pentanomial, 95% interval) from the test named; STC is 10+0.1, LTC 60+0.6, "fixed" is
200k fixed nodes. STC bounds were [0, 10] until early November, then [0, 5]; `stcm` is [0, 3] with a
20k-game cap; LTC is [0, 5]. "cap" means the test stopped at its game cap without a decision; the cap rule
rejects those. The late-October hand-dispatched batch (31 Oct, many results of -60 to -100) was later
marked invalid in the log because of a pipeline problem and is left out; its ideas were all retested in
the queue in early November.

### Pruning (RFP, futility, LMP, razoring, NMP, ProbCut, SEE pruning)

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| improving-rfp | RFP margin depends on improving | 1 Nov | STC | +17.2 [9.7, 24.8] | 4,256 | merged |
| see-quiets | SEE pruning of quiets | 2 Nov | STC | +9.2 [3.1, 15.3] | 6,688 | merged |
| see-pruning-r2 | SEE pruning of captures | 2 Nov | STC | +9.7 [1.9, 17.5] | 4,256 | merged |
| probcut-r3 | ProbCut | 3-4 Nov | STC | +5.0 cap, then +4.4 [1.0, 7.7] | 21,280 + 18,848 | merged on rerun |
| feat-futility-moves | move-loop futility | 15 Nov | STC | +8.8 [4.1, 13.6] | 6,336 | merged (the 3 Nov version lost -9.7) |
| prune-exempt-killers | only killers/counter exempt from LMP, futility, quiet SEE | 19 Nov | STC | +11.1 [4.2, 18.1] | 2,688 | merged |
| caphist-see-prune-r5 | capture history in capture SEE pruning | 22 Nov | STC | +4.6 [1.2, 8.1] | 10,944 | merged |
| simp-nmp-margin | NMP margin simplification | 7 Nov | nonreg | +8.2 [1.1, 15.4] | 3,584 | merged |
| lmp-improving | LMP limit depends on improving | 1 Nov | STC | +2.0 [-2.6, 6.7] | 11,552 | rejected |
| history-pruning / feat-history-prune | prune quiets by history | 2 / 13 Nov | STC | +0.4; -1.3 | 6,688; 6,880 | rejected twice |
| razoring / retest-razoring | razoring | 2 / 17 Nov | STC | +3.0 [-0.8, 6.9]; -5.8 | 16,416; 4,032 | rejected twice |
| nmp-tune | NMP reduction constants | 3 Nov | STC | +0.8 | 11,552 | rejected |
| rfp-blend | RFP margin blend | 3 Nov | STC | -1.5 | 6,688 | rejected |
| nmp-tt-guard-r2 | skip NMP on TT evidence | 3 Nov | STC | -0.6 | 4,256 | rejected |
| futility-moves-r3 | move-loop futility (first version) | 3 Nov | STC | -9.7 [-20.9, 1.4] | 1,824 | rejected, then redone and merged |
| nmp-verify | NMP verification search | 5 Nov | STC | -3.7 | 6,688 | rejected |
| simp2-razor-d1 / simp2-rfp-linear / simp2-rfp-improving-r2 | simplifications | 9-17 Nov | nonreg | -3.2; -6.6; -11.6 | 17,856; 7,872; 4,032 | rejected (the features pay) |
| feat-lmp-formula | LMP limit formula, all node types | 15 Nov | STC | -6.9 [-12.8, -1.0] | 4,032 | rejected |
| nmp-tt-store | store NMP results in TT | 21 Nov | STC | -4.2 | 4,032 | rejected |
| tree-pruning-stack | regret-screened margin tightening | 22 Nov | STC | -2.8 | 4,032 | rejected |
| qs-deficit-prune | prune by material deficit | 24 Nov | STC | -0.4 | 8,640 | rejected |
| spsa-dir-rfp-lmp | SPSA direction: RFP, LMP D3 | 5 Dec | LTC | -2.3 | 4,968 | rejected |
| search-depth-histprune | history-aware quiet pruning | 6-7 Dec | stcm | +2.0 cap, then +0.3 [-1.9, 2.4] | 20,160 + 27,072 | rejected |
| lmp-deeper | LMP to depth 5-6 with growing limits | 14 Dec | stcm | +1.8 [0.3, 3.4] cap | 52,416 | rejected (positive estimate) |
| nmp-allnode | NMP margin at expected all-nodes | 15 Dec | LTC | +0.4 [-3.3, 4.1] | 8,424 | rejected |
| mpc-wide5 / mpc-deep2 / mpc-both | Multi-ProbCut trial pairs | 17 Dec | fixed | +1.8; -4.0; -8.8 | 4,032; 1,728; 1,728 | closed (bar +8) |
| nmp-eval-reduction | NMP reduction from eval | 30 Oct | STC | -29.3 | 2,048 | rejected (HCE era) |

### Reductions (LMR variants)

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| lmr-priority-quiets | less reduction for killers/counter | 1 Nov | STC | +13.2 [4.8, 21.6] | 3,584 | merged |
| feat-lmr-cutnode | more reduction at expected cut-nodes | 7 Nov | STC | +15.6 [6.4, 24.9] | 2,112 | merged |
| feat-lmr-improving | more reduction when not improving | 9 Nov | STC | +5.1 [1.2, 9.0] | 10,368 | merged |
| feat-lmr-quiet-check | quiet checks reduced one ply less | 9 Nov | STC | +12.9 [5.6, 20.3] | 2,880 | merged |
| feat-root-lmr | LMR at the root | 9 Nov | STC | +12.2 [4.9, 19.5] | 2,880 | merged |
| ext-child-eval-lmr-r2 | one ply less when child static eval > alpha - 25 | 25 Nov | STC, nonreg | +2.9 [0.4, 5.4] cap; nonreg +2.2 | 20,160; 6,336 | merged as non-regression |
| simp-lmr-goodhist / hist-lmr-drop-bad | simplifications | 7 / 22 Nov | nonreg | +1.0; -1.1 | 7,680; 13,248 | merged |
| lmr-pv-captures-r2 | LMR for captures at PV | 3 Nov | STC | +2.1 | 11,552 | rejected |
| lmr-history-scale-r2 (twice) | reduction scaled by history | 3 / 5 Nov | STC | -13.2 [-25.1, -1.2]; -14.0 [-21.0, -6.9] | 1,824; 4,256 | rejected |
| ttcapture-lmr / retest-ttcapture-lmr-r2 | more reduction when TT move is a capture | 3 / 17 Nov | STC | +3.3 [-0.5, 7.1]; -3.9 | 16,416; 4,032 | rejected twice |
| lmr-table-1.8 | LMR table divisor | 5 Nov | STC | -1.5 | 11,552 | rejected |
| feat-lmr-captures / feat-lmr-bad-captures | LMR for captures / bad captures | 9 / 17 Nov | STC | -3.3; -4.7 | 5,376; 4,032 | rejected |
| feat-lmr-deeper / feat-lmr-deeper-only | deeper/shallower re-search after LMR | 12 Nov | STC | -7.6; +0.5 | 4,032; 11,520 | rejected |
| feat-root-lmr-quiets | root LMR for quiets only | 17 Nov | STC | +0.1 | 10,944 | rejected |
| feat-corr-lmr | reduction from correction size | 18 Nov | STC | +0.0 | 10,944 | rejected |
| lmr-history-sign / lmr-index-1based / hist-lmr-both-pos | history sign, index fix, both histories positive | 21-22 Nov | STC | -0.1; -0.7; +0.8 | 9,600; 9,600; 13,248 | rejected |
| caphist-capture-lmr-r5 | capture history in capture LMR | 22 Nov | STC | -2.7 | 6,336 | rejected |
| lmr-protect-linear | linear protection term | 26 Nov | STC | -2.2 | 4,992 | rejected; LTC rerun deferred |
| tree-lmr-all-node | one more ply at expected all-nodes | 26 Nov | LTC | -6.4 [-13.8, 0.9] | 2,160 | rejected (+10.1 at fixed nodes) |
| spsa-dir-lmrbase | LMR table base 500 -> 600 | 4 Dec | LTC | +2.3 [-1.1, 5.8] cap | 9,576 | rejected (positive estimate) |
| search-behind-partial-r | use the result of an unfinished iteration (wording corrected 22 Dec) | 6 Dec | LTC | -3.3 | 2,664 | rejected (+12.9 at 50k nodes) |
| search-depth-caplmr | capture LMR by depth | 6 Dec | stcm | -4.1 | 4,032 | rejected |
| lmr-root-close / lmr-root-pv | less reduction for root moves close to best / PV moves 2-4 | 14-15 Dec | stcm | -4.3; -0.8 | 6,336; 17,856 | rejected |
| screen arms | extra late reduction; history protection | 14 Dec | fixed | -2.1; -2.3 (control +4.9) | 2,000 each | closed |

### Extensions and IIR

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| singular-ext-r2 | singular extensions | 3 Nov | STC | +23.7 [12.0, 35.4] | 1,824 | merged |
| feat-se-negext-r2 | negative extensions | 7 Nov | STC | +8.9 [3.3, 14.4] | 5,376 | merged |
| se-verify-offset2 | singular verification depth offset | 7 Dec | stcm | +5.6 [1.8, 9.3]; LTC verify -0.5 [-3.9, 3.0] cap | 8,640; 9,576 | merged, kept |
| bug-iir-tt-depth | IIR uses TT depth | 22 Nov | STC | +6.5 [2.0, 11.1] | 6,336 | merged |
| extensions-r3 | check/other extensions | 3 Nov | STC | +0.8 | 4,256 | rejected |
| double-extension (twice) | double singular extension | 5 / 13 Nov | STC | -2.7; -3.6 | 6,688; 4,032 | rejected; flat at fixed nodes 6 Dec |
| iir-cutnode / iir-depth3 | IIR at cut-nodes / from depth 3 | 2 / 19 Nov | STC | +0.1; -6.9 [-12.6, -1.2] | 4,256; 4,032 | rejected |
| feat-ttpv | ttPv flag | 7 Nov | STC | -3.9 | 5,376 | rejected; flat at fixed nodes 6 Dec |
| feat-recapture-ext | recapture extension | 18 Nov | STC | -0.5 | 8,640 | rejected |
| bug-se-no-tt-refine / depth-negext-verify | SE details | 22 Nov | STC | -0.4; +0.9 | 8,640; 15,552 | rejected |
| tree-se-margin-4 | wider SE margin (fewer extensions) | 26 Nov | LTC | -18.5 [-25.8, -11.2] | 2,160 | rejected |
| se-cheap-v1 | cheaper singular verification | 4 Dec | LTC | +3.9 [0.5, 7.3] cap | 9,576 | rejected (positive estimate) |
| stack-se-cheap-lmrbase | se-cheap-v1 + LMR base | 6 Dec | LTC | -1.8 | 7,272 | rejected |

### Move ordering and history

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| history-gravity | history gravity update | 1 Nov | STC | +22.3 [10.5, 34.2] | 1,824 | merged |
| feat-threat-hist | threat-aware quiet history | 7-8 Nov | STC | +4.3 cap, then +4.7 [1.8, 7.7] | 6,720 + 17,856 | merged |
| combo-small-positives-r2 | hist-cont-order + order-captures-r2 + queen-promo-tactical | 25 Nov | STC | +15.1 [6.6, 23.6] | 1,728 | merged (each capped near +2 alone) |
| history-bonus-linear-r2 | linear history bonus 160*d | 22 Nov | STC | +5.9 [1.4, 10.4] | 6,336 | merged |
| search-coupling-history | continuous history in LMR; history terms for pruning (off) | 11 Dec | stcm | +2.6 [0.6, 4.7]; LTC verify +1.2 cap | 31,680; 9,576 | merged, kept |
| capture-history (twice), capture-history-r5 | capture history | 2-21 Nov | STC | +0.2; -2.4; +1.6 cap | 6,688; 9,120; 20,160 | rejected three times |
| followup-history-r3 | follow-up (2-ply) history | 3 Nov | STC | -10.3 [-21.7, 1.1] | 1,824 | rejected |
| cont-hist-r2 | continuation history variant | 5 Nov | STC | -16.4 [-27.0, -5.8] | 1,824 | rejected |
| feat-conthist-rekey | re-keyed continuation history | 12 Nov | STC | -0.2 | 10,944 | rejected |
| feat-caphist-see-r2 | capture history with SEE | 16 Nov | STC | +1.6 cap | 20,160 | rejected |
| feat-cont2-ply(-r2) | two-ply continuation history | 16-17 Nov | STC | -5.3; -6.0 | 4,032 each | rejected twice |
| search-countermove-history | counter-move history | 16 Nov | STC | -3.5 | 4,032 | rejected |
| order-quiet-check / order-captures-r2 | quiet checks early / capture order | 17 Nov | STC | -6.3; +2.1 cap | 4,032; 20,160 | rejected (second later stacked) |
| feat-pawn-history | pawn-structure history | 17 Nov | STC | -9.9 [-18.5, -1.3] | 1,728 | rejected, never retried |
| quiet-cont-neg / killer-reset-per-parent | history details | 20-21 Nov | STC | -1.1; -0.4 | 7,296; 16,512 | rejected |
| root-bad-captures-last / root-order-nodes | root ordering | 21-22 Nov | STC | +0.6; +0.6 | 10,944 each | rejected |
| history-bonus-224-r2 | history bonus 224*d | 5 Dec | LTC | +0.2 cap | 9,576 | rejected |
| ordering reweights (no games) | cont x0.5/x2, main x0.5, killer bonus, two-ply table | 17 Dec | nodes | first-move cut within 0.7 points, +4-10% nodes | 60 positions | closed |

### Quiescence

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| simp2-qs-delta | remove delta pruning | 8 Nov | nonreg | +9.8 [2.3, 17.3] | 2,880 | merged |
| simp2-qs-failsoft / qsearch-fail-soft | fail-soft qsearch; fix alpha stored on fail-low | 13 / 20 Nov | nonreg, STC | +3.5; +14.9 [8.1, 21.7] | 4,032; 2,688 | merged |
| qsearch-see | SEE filter in qsearch | 2 Nov | STC | -2.9 | 4,256 | rejected |
| feat-qs-evasion-prune | prune qsearch evasions | 12 Nov | STC | -3.5 | 4,032 | rejected |
| qs-delta-eval | delta pruning in eval units | 13 Dec | stcm | -2.6 [-6.0, 0.7] | 10,944 | rejected |
| fix-qs-stalemate-fast-r2 | horizon stalemate check | 16 Dec | LTC | -4.3 [-10.0, 1.4] | 2,664 | rejected |
| correctness-stack | pre-root repetition + aspiration mate window + qsearch contact checks | 17 Dec | LTC | +1.2 [-2.3, 4.6] cap | 9,576 | rejected |

### Transposition table

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| tt-failow-nomove | fail-low nodes store no TT move | 19 Nov | STC | +16.7 [7.9, 25.6] | 1,728 | merged |
| pv-no-tt-cut | no TT cutoffs at PV nodes | 20 Nov | STC | +24.8 [13.9, 35.7] | 1,152 | merged |
| tt-age-weight-10 / ep-hash-capturable | replacement weight; en-passant hashing | 7 Dec / 20 Nov | nonreg | +1.7; +1.0 | 4,032; 7,296 | merged |
| tt-cutoff-guards | TT cutoff conditions | 3 Nov | STC | +2.0 | 13,984 | rejected |
| speed-tt-first | TT move before generation | 25 Nov | STC | +0.6 | 15,552 | rejected |
| tt-own-constants | own TT constants (provenance) | 6 Dec | nonreg | -3.8 [-6.7, -1.0] | 15,552 | rejected (H0 on a non-regression) |

### Time management

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| tm-soft-hard / tm-budget | soft/hard limits; budget | 29-30 Oct | STC, LTC | +49.9; +40.2 | 2,048; 720 | merged (HCE era) |
| tm-ccrl-r2 / tm-full-inc | CCRL clock handling; full increment | 7 / 21 Nov | nonreg, LTC | +1.1; +2.9 | 7,680; 3,600 | merged |
| tm-base-alloc | base allocation x1.07 | 12 Dec | LTC | +5.5 [1.4, 9.5] | 6,120 | merged |
| tm-budget (Nov) / tm-inc-reserve | budget variant; increment reserve | 2 / 21 Nov | LTC | -24.7; -10.2 | 720; 2,736 | rejected |
| tm-ccrl / tm-horizon-by-move | | 6 / 21 Nov | LTC | +5.9 cap; -2.7 cap | 5,184; 7,056 | rejected |
| tm-first-search-bonus | | 12 Dec | LTC | -1.7 | 4,968 | rejected |

### Correction history

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| feat-corrhist-v2 | multi-table correction history | 13 Nov | STC | +12.8 [6.9, 18.6] | 4,032 | merged |
| correction-history-r2 (twice) | single-table version | 2 / 7 Nov | STC | +4.1 [0.7, 7.4] H0 at [0, 10]; +0.1 | 21,280; 13,824 | rejected |

### Parameter tuning (SPSA) and tuned stacks

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| spsa-r14-interim / spsa-r14b-interim | 19-parameter SPSA, interim | 21 / 26 Nov | STC | +21.7 [10.8, 32.7]; +5.7 [2.1, 9.3] | 1,152; 9,600 | merged |
| spsa-r28-interim / spsa-r40-final | same run, later points | 21 / 28 Nov | STC, LTC | -0.1; -0.6 | 8,640; 5,616 | rejected |
| spsa-2b-long / spsa-2b3-stack | stage 2b; 2a+2b+3 stacked | 5-6 Dec | LTC | +3.3 cap; +4.4 [0.9, 7.9] | 9,512; 9,576 | stack merged |
| spsa1-long | stage 1 | 6 Dec | LTC | -1.6 | 4,968 | rejected |
| tuned-stack-1 | LMR + correction tuned | 11 Dec | stcm | +5.2 [1.4, 8.9]; verify +0.7 cap | 8,640; 9,576 | merged, kept |
| tuned-stack-2 | margins | 11 Dec | stcm | -3.7 | 8,640 | rejected |
| tuned-stack-3a / 3b | SE group + margins II | 12 Dec | stcm | +4.8; +2.6; LTC verify -6.3 / +0.1 | 10,944; 31,552 | merged then reverted 13 Dec |
| tuned-stack-3c | | 13 Dec | stcm | -2.6 | 10,944 | rejected |
| spsa-post10 | 32 parameters | 13-16 Dec | SPSA | values did not move (mean combine, 800 effective iterations) | 153,600 | no candidate |
| spsa-latequiet | 12 late-quiet/LMR parameters, sum combine | 17 Dec | SPSA | running | | |

### Other (repetition, endgame, stacks, eval-side search terms)

| Branch | Idea | Date | Test | Elo [95% CI] | Games | Verdict |
|---|---|---|---|---|---|---|
| feat-cuckoo | upcoming repetition detection | 12 Nov | STC | +5.5 [1.1, 9.9] | 7,872 | merged |
| small-fixes-stack / small-fixes-stack-3 | bug-fix stacks | 25-26 Nov | STC, LTC | +9.4 [4.3, 14.5]; +10.9 [3.8, 18.1] | 4,992; 2,160 | merged |
| eval-scale-rule50 | eval scaled by the 50-move counter | 28 Nov | LTC | +6.2 [2.6, 9.8] | 8,424 | merged |
| correctness merges | insufficient material, mate clamp, repetition floor, fifty-move mate, root fail-low, node-count-once | Nov-Dec | nonreg | -1.0 to +4.6 | | merged |
| feat-improving-ply4 (+ smoothed retest) | improving from ply 4 | 12 / 18 Nov | STC | -1.1; +0.9 | 6,336; 15,552 | rejected |
| kpk-bitbase (twice), endgame-scale-r3, feat-50move-eval-damp, eval-drawish-pawns | endgame knowledge | Nov | STC | +2.0, -0.5; +4.0 [0.9, 7.2] H0 at [0, 10]; +0.1; -9.3 | | rejected |
| rep-null-guard, queen-promo-tactical | | 20 Nov | STC | -4.8; +1.8 cap | 2,688; 18,816 | rejected (second later stacked) |
| fix-preroot-repetition-v2, fix-endgame-correctness | correctness | 16 Dec | LTC | +3.3 [-0.2, 6.7] cap; -0.8 | 9,576; 4,968 | rejected |
| shadow rules (no games) | eval-gap late-quiet rule, sibling capture hint, refutation hints, singular verdict reuse, root 30 cp rule | 14-15 Dec | trace | reach 0.001-1.6% of nodes | | closed |

### Patterns

**Where the merged Elo came from (face-value self-play Elo of merged search changes, excluding reverted
stacks and non-regressions):**

| Area | Merged gainers | Sum of point estimates | Window |
|---|---:|---:|---|
| Pruning | 7 | +65 | 1-22 Nov |
| Reductions (LMR) | 5 (+1 nonreg) | +59 | 1-9 Nov (+25 Nov) |
| Ordering/history | 5 | +51 | 1 Nov - 11 Dec |
| TT | 2 | +42 | 19-20 Nov |
| Extensions + IIR | 4 | +45 | 3 Nov - 7 Dec |
| SPSA / tuned stacks | 4 | +37 | 21 Nov - 11 Dec |
| Quiescence | 1 (+2 nonreg) | +15 (+13) | 8-20 Nov |
| Correction history | 1 | +13 | 13 Nov |
| Bug-fix stacks, repetition | 3 | +26 | 12-26 Nov |
| Time management (from November) | 2 | +8 | 21 Nov, 12 Dec |

These sums overstate real strength: several merges stopped early on 1,152-1,824 games (singular +23.7,
gravity +22.3, pv-no-tt-cut +24.8, SPSA r14 +21.7, combo +15.1), and STC self-play has transferred to the
120+1 ladder at roughly 0.3-0.5x. The ordering of areas is still informative.

1. **The window of large search gains closed around 26 November.** From 1 to 25 November about 25 search gainers
   merged. Since the LTC rule (26 November) the merges are two stacks
   (`small-fixes-stack-3` +10.9 LTC, `spsa-2b3-stack` +4.4 LTC), `tm-base-alloc` +5.5 LTC and three
   `stcm` merges whose LTC verifies all ended at the cap near zero (`se-verify-offset2` -0.5,
   `search-coupling-history` +1.2, `tuned-stack-1` +0.7); stacks 3a and 3b were reverted. No new single
   search mechanism has been confirmed at LTC since 26 November. About 25 tests in December (LTC, `stcm` and
   fixed-node screens) were rejected or capped.
2. **Bug fixes and structural repairs paid more than new mechanisms.** The biggest November search wins
   were repairs found by instrumentation: `pv-no-tt-cut` +24.8, `tt-failow-nomove` +16.7,
   `qsearch-fail-soft` +14.9, `prune-exempt-killers` +11.1, the two fix stacks +9.4 and +10.9 LTC,
   `bug-iir-tt-depth` +6.5. Each came from the diagnosis notes measuring something specific (TT move
   quality, which moves the pruning touched).
3. **Areas that failed repeatedly.** History variants beyond the basic tables (follow-up, two-ply
   continuation three times, counter-move history, pawn history, capture history three times, history-scaled
   LMR twice); LMR for captures (four variants); root-reduction tweaks (four variants in November and
   December); NMP tweaks (six variants); razoring (twice); every attempt to make late-quiet pruning or
   reduction more aggressive (`feat-lmp-formula`, `tree-pruning-stack`, `tree-lmr-all-node`,
   `lmp-deeper`, the extra-reduction screen, Multi-ProbCut).
4. **Large losses that suggest an implementation or scaling problem rather than a bad idea:**
   `lmr-history-scale-r2` (-13.2 and -14.0), `cont-hist-r2` (-16.4 on 1,824 games), `followup-history-r3`
   (-10.3 on 1,824), `feat-pawn-history` (-9.9 on 1,728), `feat-cont2-ply` (-5.3, -6.0) and `iir-depth3`
   (-6.9, after a stats build predicted -11% nodes). History-scaled reduction, continuation history
   beyond one ply and pawn-structure history are broad, widely used ideas; a loss of 10-16 Elo on the first
   try points at the integration. The 20 November round 6 note found the likely common cause: "history
   tables barely leave zero (95% of quiet history sums in [-4096, 4096])", so any term that scales with
   history magnitude reads mostly noise. `history-bonus-linear-r2` (+5.9) and `search-coupling-history`
   (+2.6) changed the scale later, but none of the losing history-magnitude ideas were retested
   afterwards. `futility-moves` is the precedent: -9.7 on its first version, +8.8 merged after a rewrite.
5. **Retired on small samples.** `feat-pawn-history` (1,728 games), `cont-hist-r2` and
   `followup-history-r3` (1,824), `futility-moves-r3` (1,824, later redone), `tree-lmr-all-node` and
   `tree-se-margin-4` (2,160 LTC), `search-behind-partial-r` (2,664 LTC), `fix-qs-stalemate-fast-r2`
   (2,664 LTC). The SE margin result is large enough to stand; the others are not.
6. **Capped with positive point estimates** (each cost 9,500-52,000 games): `lmp-deeper` +1.84 [0.30,
   3.38] (52,416 games, interval above zero), `se-cheap-v1` +3.88 [0.46, 7.30] LTC (above zero),
   `spsa-dir-lmrbase` +2.32 LTC, `fix-preroot-repetition-v2` +3.27 LTC, `search-depth-histprune` +1.96
   (then +0.26), and in November `correction-history-r2` +4.05 [0.66, 7.44] and `endgame-scale-r3`
   +4.02 [0.88, 7.16] (both H0 under the old [0, 10] bounds with intervals above zero), `razoring` +3.0,
   `ttcapture-lmr` +3.3. Stacking capped positives worked twice (`combo-small-positives-r2` +15.1,
   `spsa-2b3-stack` +4.4 LTC) and failed once (`stack-se-cheap-lmrbase` -1.8). `lmp-deeper` has not been
   stacked with anything.
7. **Fixed-node and short-sample wins that did not survive real clocks:** `tree-lmr-all-node` (+10.1
   fixed, -6.4 LTC), `search-behind-partial-r` (+12.9 at 50k nodes, -3.3 LTC), the 14 December pilot
   (root-close favoured on 128 games, -4.3 in CI). Changes that save nodes by reducing more look better at
   fixed nodes than at fixed time with the same tree; the screens should be calibrated against that bias.
8. **SPSA.** The useful runs used `combine=sum` (19-parameter run: +21.7 then +5.7 interim; stage 2-3 stack
   +4.4 LTC). Later points from the same run (r28, r40) gave nothing, and tuned stacks 2, 3a, 3b and 3c
   failed or were reverted, partly because 3a/3b were tuned on the stack-2 build that itself failed.
   `spsa-post10` was mis-configured. Net: SPSA has paid about +10 at LTC since 21 November, concentrated
   in the first run on each parameter group.

### Directions written down but never tested, or dropped without a decision

| Direction | Where | State |
|---|---|---|
| X3: PV stability and best-move changes per iteration vs Clover's `info` output | search diagnosis, round 3 (19 Nov) | listed as "next", never measured |
| Aspiration window 20; check extension skipped for SEE-losing checks; depth-scaled all-node reduction | tree-gap follow-ups (26 Nov) | not tested (aspiration sizing reached only as the 14 Dec adaptive arm, +3.5 fixed) |
| A stricter or depth-budgeted singular extension | 6 Dec | not built; SE is x1.53 of the depth-12 tree (26 Nov) and the largest single tree term |
| Quiet SEE prune margin 20*d^2 | provenance audit 26 Nov | not run |
| `lmr-protect-linear-r2` at LTC | 25 Nov | deferred |
| Retests of history-magnitude ideas after the history scale changed | implied by round 6 (20 Nov) | never retested |
| Pawn-structure history | 17 Nov, one test | never retried |
| Factorial testing (several toggled changes per match) | process ML item 0 (12 Dec) | not started |
| CUPED-style SPRT variance reduction | process ML item 1 | not started |
| MTD(f), enhanced transposition cutoffs, df-pn mate solver | CPU options (16 Dec) | not started |
| Clover per-node gauge after every net merge or ~3 search merges | process audit | last 12 Dec; not rerun after `node-count-once` changed node units |
| Same-build long-TC Clover match | plan, 21-27 Dec | scheduled |
| 4-thread SMP tuning | process audit | waiting on the 4-CPU list |

## Part 2: the tested ideas against the measured Clover gap

### What has been measured

| Measurement | Result | Source |
|---|---|---|
| Games, 200k reported nodes | -205.8 (20 Nov), -191.4 (21 Nov), -135.9 (27 Nov), -115.0 (4 Dec), -45.9 (12 Dec) | plan log; Status table |
| Games, 10+0.1 | -93.4 (12 Dec), -68.9 [-82.5, -55.5] (15 Dec) | Status table |
| Games, 60+0.6 | -90.0 (13 Dec): the gap does not shrink with time | plan, 13 Dec |
| Fixed depth (20 Nov, older net) | +91 at depth 1, -51 at depth 14 | handoff |
| Nodes per labelled depth | 2.00x at 12, 2.43x at 16 reported; 1.61x at 12 with handoffs removed (15 Dec) | Clover depth-gap doc |
| Tree terms at depth 12 (26 Nov) | double counting x1.26, singular extensions x1.53 (x1.75 at 16), rest x1.27 | tree-gap diagnosis |
| Elo per node doubling | the same for both engines (12 Dec node map) | plan |
| Decisive mistakes | 86% positional, ~80% in the opening or early middlegame; slow squeezes, eval about a pawn more optimistic than Clover's before the loss | plan; search diagnosis round 3 |
| Ordering (17 Dec) | first-move cut 80/86/90% by depth band; no reweighting moves it | plan |
| Quiescence (17 Dec) | ~19% of the depth-13 tree beyond the horizon, chains deeper than two plies ~5% | plan |
| Time use (17 Dec) | 14.98 s vs 15.27 s per game; mean reported depth 17.2 vs 21.8 | plan |

### Which tested ideas aimed at the measured gaps

- **The shallow tree (depth 1-8, 2-5x Clover's nodes).** Aimed at directly by the late-quiet work:
  `feat-lmp-formula`, `tree-pruning-stack`, `lmp-deeper`, the 14 Dec screen (extra late reduction, history
  protection), the eval-gap and sibling-capture shadow rules, Multi-ProbCut and now the late-quiet SPSA. All
  but `lmp-deeper` (+1.84, capped) lost or were closed. The 19 Nov E5 measurement explains part of this:
  late plain quiets at depth 4-6 were already reduced to near-zero cost, so pruning them saved no nodes.
  The 15 Dec trace located 28% of counted nodes under rank-5+ quiets at depth 1-3, but no tested signal
  separates the safe ones.
- **Singular extensions (x1.53 of the depth-12 tree).** Tested by narrowing the trigger (`tree-se-margin-4`
  -18.5 LTC, tuned stack 3a's SE group, reverted) and by cheaper verification (`se-cheap-v1` +3.88 LTC,
  capped; `se-verify-offset2` merged, LTC verify -0.5). Cutting the trigger costs strength; making the
  verification cheaper is the only branch with a positive result.
- **Deep growth (the gap widens from depth 12 to 16, and 60+0.6 is no better than 10+0.1).** Tested only by
  `tree-lmr-all-node` (-6.4 LTC on 2,160 games) and the LMR table/base SPSA directions. The depth-scaled
  all-node reduction proposed on 26 Nov was never built.
- **Positional mistakes (86%).** Not a search target as such. The net work aimed here (g15 to H1536 i8x4,
  `eval-scale-rule50`) coincides with most of the per-node gain: from 4 to 12 Dec the 200k-node gauge moved
  +69 while the width step alone is worth about +32 at fixed nodes (16 Dec calibration).
- **Aimed elsewhere.** Root reductions (four variants), NMP variants (six), capture LMR (four), TT details,
  time management, repetition and endgame correctness. These were reasonable cleanups, but none addressed
  a measured component of the Clover gap, and together they used much of December's LTC capacity.

### What the evidence says the gap is

Both. The timed gap (about -69 at 10+0.1) splits roughly into an NPS deficit (about 20-25% slower per
visited position on 26 Nov, worth about -20) and a per-node deficit (-46 at 200k reported nodes, which is
about -30 once the 20% double counting is removed). The per-node deficit has two parts that the existing
measurements cannot separate: tree shape (1.6-2.0x Clover's single-count nodes per labelled depth) and the
value of each labelled depth (eval plus selectivity choices). Three facts favour eval as the larger lever
per unit of work: the gauge moved fastest in net weeks; 86% of decisive mistakes are positional; and
Stockfish rejects the miss moves at depth 6 where Rustduck needs depth 10 (Part 3). Tree shape is still
real: Rustduck is behind at every matched budget, by 1.84 / 1.56 / 1.82 plies against Stockfish and
1.26 / 1.88 / 2.87 against Clover at 50k / 200k / 1M nodes (the gap to Clover widens with the budget).

### Not yet measured

1. **Node odds:** at what node ratio does Rustduck equal Clover at fixed nodes? Comparing that with the
   1.6-2.0x nodes-per-depth ratio is the cleanest split between tree size and per-depth quality.
2. The Clover gauge in single-count node units (not rerun since `node-count-once`).
3. Current NPS against Clover on the same machine (last figure is from 26 Nov).
4. Singular extension share of the tree on current main (last measured 26 Nov, before SE tuning and
   `se-verify-offset2`).
5. Score and best-move stability per iteration against Clover (X3, never done; Part 3 gives a first look
   against Stockfish).
6. Distribution of history values on current main and whether history magnitude predicts cutoffs.

## Part 3: nodes per labelled depth against Stockfish 19

### Method

Same runner (`scripts/diag/clover_depth_gap.py` at 9ce97f5), same positions and order as the 15 Dec Clover
comparison: 48 UHO openings, 48 node-map middlegames (5995ea3) and the 31 Clover misses (127 positions;
input SHA-256 values match the Clover doc). Rustduck is current main `fd3f3fd` (release build, Apple M3,
NEON); Stockfish 19 is the Homebrew binary. Both: Threads 1, Hash 64, no book, no tablebases, `ucinewgame`
before each position, 1.2M nodes, engine order alternating. Only node counts are used; no timing.

Node units: since `node-count-once` (26314bb) Rustduck counts each position once at the negamax to
quiescence handover; the 15 Dec Clover run used the double-counting build. To put Clover on the same footing
the same 127 positions were also run on the parent commit `e70527e` (double counting). That build reproduces
the Clover doc exactly (mean completed depth 10.40 / 13.63 / 18.09 at 50k / 200k / 1M, growth 1.686 and
1.514), and its iterations match the current build on move and score at all 2,363 depths. The paired
old/new ratio is 1.42x at depth 4, 1.31x at 8, 1.25x at 12 and 1.23x at 16. Clover's column below is
the doc's ratio divided by that factor (exact for geometric means on the same matched positions).

### Matched depth ratios (geometric mean of paired node ratios, single-count Rustduck nodes)

| Labelled depth | Rustduck/Stockfish (n) | Rustduck/Clover (from 15 Dec) | Clover/Stockfish (derived) | Rustduck/Stockfish: openings | middlegames | misses |
|---:|---:|---:|---:|---:|---:|---:|
| 4 | 1.66x (127) | 3.64x | 0.46x | 1.61x | 1.61x | 1.86x |
| 6 | 1.64x (127) | - | - | 1.71x | 1.55x | 1.69x |
| 8 | 1.94x (127) | 1.75x | 1.11x | 1.94x | 2.16x | 1.64x |
| 10 | 2.35x (127) | 1.55x | 1.51x | 2.66x | 2.51x | 1.76x |
| 12 | 2.59x (127) | 1.60x | 1.62x | 3.05x | 2.78x | 1.80x |
| 14 | 2.32x (127) | 1.78x | 1.30x | 2.84x | 2.31x | 1.70x |
| 16 | 1.99x (126) | 1.98x | 1.01x | 2.33x | 2.08x | 1.46x |
| 18 | 1.59x (97) | - | - | 1.92x | 1.39x | 1.42x |
| 20 | 1.27x (44) | - | - | 1.48x | 1.11x | 1.20x |

Depths 18 and 20 include only positions where both engines finished them inside 1.2M nodes, which drops
Rustduck's slowest positions; read them as biased low.

### Per-ply growth (geometric mean over positions that completed both depths)

| Interval | Rustduck | Stockfish 19 | Clover 9.1 (15 Dec doc) |
|---|---:|---:|---:|
| 4 -> 8 | 1.687 | 1.624 | - |
| 8 -> 12 | 1.704 | 1.586 | 1.742 |
| 12 -> 16 | 1.520 | 1.626 | 1.437 |
| 16 -> 20 (n = 44) | 1.333 | 1.420 | - |

### Mean completed depth at a node budget

| Node budget | Rustduck (single count) | Rustduck (double count, 15 Dec build) | Stockfish 19 | Clover 9.1 (own count) |
|---:|---:|---:|---:|---:|
| 50,000 | 10.92 | 10.40 | 12.76 | 12.18 |
| 200,000 | 14.20 | 13.63 | 15.76 | 16.08 |
| 1,000,000 | 18.61 | 18.09 | 20.43 | 21.48 |

### Agreement and decisions

- Same final move at 1.2M nodes: Rustduck and Stockfish 89/127 (openings 38/48, middlegames 32/48, misses
  19/31). Rustduck and Clover were 91/127 on 15 Dec. Agreement measures similarity, not correctness.
- The 31 Clover misses: current Rustduck plays the game move (`am`) in 2/31 at 1.2M nodes, Stockfish 0/31.
  Stockfish never chose `am` at any depth in 11/31 and abandoned it for good at a median depth 6 (3,463
  nodes); Rustduck never chose it in 8/31 and abandoned it at a median depth 10 (42,960 nodes), about 12x
  the nodes.
- On the 89 agreed positions, Rustduck settled on the final move after fewer nodes than Stockfish
  (geometric mean ratio 0.63; middlegames 1.02, misses 0.93). So the miss result is specific to those
  positions, not a general lag.
- Iteration stability, depths 8-16: Rustduck changed its best move 1.15 times per position, Stockfish 1.54;
  mean absolute score change per iteration 18.5 cp vs 11.7 cp. Score scales differ between engines, so
  only the direction is suggestive (Rustduck's scores swing more, its moves less).

### Reading

- **Depth labels are not comparable across engines.** Clover's depth 4 costs 0.46x Stockfish's nodes and
  its depth 16 about the same; Stockfish grows fastest from 12 to 16 (1.63 per ply) and Clover slowest
  (1.44). Neither profile is a target; Stockfish is far stronger, so its shape shows what a very selective
  search with a much larger net looks like.
- **Against both references, Rustduck needs about 2x the nodes at labelled depth 16 and is 1.3-2.9 plies
  shallower at every budget (1.8-2.9 at 1M nodes).** Against Stockfish the deficit builds between depth 6 and 12 (1.64x to 2.59x)
  and narrows after; Rustduck's growth past 12 (1.52) is not worse than Stockfish's. Against Clover the
  deficit is largest at shallow labels and widens again past 12. The part both comparisons share is the
  middle of the tree, depth 8-12, where Rustduck's growth (1.70) is above Stockfish's (1.59).
- **The miss positions point at shallow quality.** Stockfish's shallow searches reject the losing moves an
  order of magnitude sooner. That comes from both its net and its shallow selectivity; this measurement
  cannot separate them. Openings show the largest node ratio against Stockfish (3.05x at 12), consistent
  with 2.5x in piece-heavy positions against Clover on 26 Nov.
- Compute used: about 25 minutes for the Stockfish run and 8 minutes for the double-count control, single
  engine search at a time.

## Recommended search directions (ranked by expected value per unit of CI and agent time)

| # | Direction | Evidence | Cheap test | Expected value |
|---|---|---|---|---|
| 1 | **Node-odds match vs Clover** (measurement): Rustduck at 1x, 1.6x and 2.5x Clover's fixed nodes | Part 2 cannot split tree shape from per-depth quality; Elo per doubling is equal for both engines | three fixed-node CI peer matches, ~800 games each, single-count build | no direct Elo; decides whether the next month goes to tree shape or the net. If parity needs much more than the 1.6-2.0x depth ratio, per-depth quality dominates |
| 2 | **Shallow decision quality through the net** (experts net, already in progress) and the miss suite as a diagnostic | gauge -206 to -46 mostly in net weeks; 86% positional; Stockfish rejects miss moves at depth 6 vs 10 | add "nodes to abandon `am`" on the 31 misses to the screen for each candidate net (minutes on one core) | the plan's +10-25 for experts; the largest available lever |
| 3 | **One LTC stack of capped positives after the SPSA**: `lmp-deeper` + `se-cheap-v1` rebased on main (plus the SPSA point only if it passes alone) | both intervals above zero (+1.84 [0.30, 3.38] over 52k; +3.88 [0.46, 7.30] LTC); stacking capped positives paid twice | one LTC, ~10k games; check bench and that LMP limits do not collide with the SPSA values | +2-5 |
| 4 | **Singular extension cost, keeping the trigger**: depth-budgeted or cheaper verification | SE was x1.53 of the depth-12 tree; fewer extensions lost -18.5; cheaper verification was the only positive SE branch | first remeasure SE share of nodes by depth on main with a counting build (laptop or desktop, node counts only), then one variant to LTC | +2-5 |
| 5 | **History scale audit, then clean retests** of history-scaled LMR and pawn-structure history | tables sat near zero (20 Nov); four history-magnitude ideas lost 5-16 on first tries; `futility-moves` shows a rewrite can turn -9.7 into +8.8 | dump history value distributions and the cut rate by history bucket on the node-map set (counting build, minutes); retest only if magnitude predicts cutoffs | +0-6 |
| 6 | **Middle-tree growth (depth 8-12)**: where all-nodes at depth 6+ search 22 moves | the only interval where Rustduck grows faster than Stockfish; 17 Dec counts | trace subtree size by node type and move rank at depth 6-12 on the node-map set before writing any rule; depth-scaled all-node reduction is the untested candidate (`tree-lmr-all-node` was flat-depth) | +0-4 |
| 7 | **Process: calibrate screens on node-saving changes** | `tree-lmr-all-node` (+10 fixed, -6.4 LTC) and `search-behind-partial-r` (+12.9 at 50k, -3.3 LTC): fixed-node or very short screens favour reductions | require LTC for reduction increases; consider factorial testing for groups of small toggles | saves CI time rather than adding Elo |

Not recommended now: more root-reduction, NMP or capture-LMR variants (repeated failures, not aimed at a
measured gap), ordering reweights (17 Dec), quiescence pruning (19% of the tree, repeatedly negative), and
copying any reference engine's depth profile.
